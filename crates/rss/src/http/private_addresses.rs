use database::models::instance::LocalInstance;
use reqwest::{Response, Url};
use reqwest_middleware::Result;
use reqwest_retry::{
    Retryable,
    RetryableStrategy,
    default_on_request_failure,
    default_on_request_success,
};
use reqwest_ssrf_guard::{Acl, AclError};
use std::{error::Error, io};
use url::Origin;
use wyrm_utils::error::{HttpClientError, WyrmError};

/// Origins (scheme, host and port) reachable even when private addresses are blocked.
pub(crate) fn trusted_origins(local_instance: &LocalInstance) -> Vec<Origin> {
    // The admin may run a private RSSHub instance.
    // Other trusted origins in the future go here.
    local_instance
        .rsshub_instance
        .as_deref()
        .and_then(|instance| Url::parse(instance).ok())
        .map(|url| url.origin())
        .into_iter()
        .collect()
}

/// Denies private addresses, or allows everything if the admin allows them.
pub(crate) fn acl(allow_private_addresses: bool) -> Acl {
    if allow_private_addresses {
        Acl::new()
    } else {
        Acl::new().deny_local_network()
    }
}

/// reqwest-retry's default strategy, except requests to blocked addresses aren't retried.
pub(super) struct BlockedAddressIsFatal;

impl RetryableStrategy for BlockedAddressIsFatal {
    fn handle(&self, result: &Result<Response>) -> Option<Retryable> {
        match result {
            Ok(response) => default_on_request_success(response),
            Err(error) if is_blocked_address(error) => Some(Retryable::Fatal),
            Err(error) => default_on_request_failure(error),
        }
    }
}

/// Looks for the `AclError` from the middleware, a redirect or the resolver (inside an
/// `io::Error`).
fn is_blocked_address(error: &reqwest_middleware::Error) -> bool {
    let wrapped: &(dyn Error + 'static) = match error {
        reqwest_middleware::Error::Middleware(inner) => inner.as_ref(),
        reqwest_middleware::Error::Reqwest(inner) => inner,
    };
    std::iter::successors(Some(wrapped), |&error| error.source()).any(|error| {
        error.is::<AclError>()
            || error
                .downcast_ref::<io::Error>()
                .and_then(io::Error::get_ref)
                .is_some_and(|inner| inner.is::<AclError>())
    })
}

pub(super) fn send_error(error: reqwest_middleware::Error) -> WyrmError {
    if is_blocked_address(&error) {
        HttpClientError::PrivateAddressBlocked.into()
    } else {
        error.into()
    }
}

#[cfg(test)]
mod tests {
    use crate::http::{client::HttpClient, config::HttpConfig, test_servers::spawn_etag_server};
    use reqwest::Url;
    use wyrm_utils::error::{HttpClientError, WyrmError};

    fn is_blocked<T>(result: &Result<T, WyrmError>) -> bool {
        matches!(
            result,
            Err(WyrmError::HttpClient(
                HttpClientError::PrivateAddressBlocked
            ))
        )
    }

    #[tokio::test]
    async fn blocks_private_addresses_unless_allowed() {
        let ip_url = spawn_etag_server().await;
        let hostname_url = ip_url.replace("127.0.0.1", "localhost");
        // Retries are set so a retried blocked request would show up as a slow test
        let mut config = HttpConfig {
            timeout: 5,
            connect_timeout: 5,
            retries: 3,
            user_agent: None,
            allow_private_addresses: false,
            trusted_origins: vec![],
        };

        // The middleware rejects the IP, the resolver rejects what localhost resolves to
        let blocking = HttpClient::new(&config).unwrap();
        for url in [&ip_url, &hostname_url] {
            assert!(is_blocked(&blocking.fetch(url).await));
        }

        config.allow_private_addresses = true;
        let allowing = HttpClient::new(&config).unwrap();
        assert!(allowing.fetch(&ip_url).await.is_ok());
    }

    #[tokio::test]
    async fn only_the_exact_trusted_origin_is_reachable() {
        let trusted_url = spawn_etag_server().await.replace("127.0.0.1", "localhost");
        let other_port_url = spawn_etag_server().await.replace("127.0.0.1", "localhost");
        let other_name_url = trusted_url.replace("localhost", "127.0.0.1");
        let config = HttpConfig {
            timeout: 5,
            connect_timeout: 5,
            retries: 0,
            user_agent: None,
            allow_private_addresses: false,
            trusted_origins: vec![Url::parse(&trusted_url).unwrap().origin()],
        };
        let client = HttpClient::new(&config).unwrap();

        assert!(client.fetch(&trusted_url).await.is_ok());
        assert!(is_blocked(&client.fetch(&other_port_url).await));
        assert!(is_blocked(&client.fetch(&other_name_url).await));
        // Webhooks follow the same rules
        let body = serde_json::json!({});
        assert!(!is_blocked(&client.post_json(&trusted_url, &body).await));
        assert!(is_blocked(&client.post_json(&other_port_url, &body).await));
    }
}
