use super::{
    config::HttpConfig,
    host_credentials::{custom_header, host_key},
    logging::LoggingMiddleware,
    private_addresses::{self, BlockedAddressIsFatal, send_error},
    validators::HttpValidators,
};
use bytes::{Bytes, BytesMut};
use database::models::host_credential::{HostCredential, HostCredentialKind};
use reqwest::{Response, StatusCode, Url, header};
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use reqwest_retry::{RetryTransientMiddleware, policies::ExponentialBackoff};
use reqwest_ssrf_guard::Acl;
use std::{collections::HashMap, sync::Arc, time::Duration};
use tracing::{debug, warn};
use url::Origin;
use wyrm_utils::{error::HttpClientError, result::WyrmResult};

/// Hard cap on fetched bodies: full-content feeds run a few MB; anything
/// larger is not a feed (or a page advertising one). Applied to bytes after
/// transparent gzip decompression, so oversized *and* highly-compressed
/// responses both bail instead of exhausting memory.
const MAX_RESPONSE_BYTES: usize = 10 * 1024 * 1024;

/// A successful (2xx) response, read in full.
pub struct Fetched {
    /// Response body, capped at `MAX_RESPONSE_BYTES`.
    pub body: Bytes,
    /// `Content-Type` header, lowercased, without parameters like `; charset=`.
    pub content_type: Option<String>,
    /// `ETag` and `Last-Modified` headers, saved by feed polling for the next request.
    pub validators: HttpValidators,
}

#[derive(Clone)]
pub struct HttpClient {
    /// Blocks private addresses unless the admin allows them.
    inner: ClientWithMiddleware,
    /// No private address checks, only for requests to `trusted_origins`.
    inner_trusted: ClientWithMiddleware,
    /// Origins (scheme, host and port) whose GETs go through `inner_trusted`.
    trusted_origins: Arc<Vec<Origin>>,
    /// One user's credentials by `host:port`, empty on the base client.
    host_credentials: Arc<HashMap<String, HostCredential>>,
}

impl HttpClient {
    pub fn new(config: &HttpConfig) -> WyrmResult<HttpClient> {
        let user_agent = config.user_agent.as_deref().unwrap_or(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ));

        let timeout = Duration::from_secs(config.timeout);
        let connect_timeout = Duration::from_secs(config.connect_timeout);

        let builder = || {
            let builder = reqwest::Client::builder()
                .timeout(timeout)
                .connect_timeout(connect_timeout)
                .user_agent(user_agent)
                .gzip(true);
            if config.allow_private_addresses {
                builder
            } else {
                // A proxy resolves hostnames itself, which would skip the ACL resolver
                builder.no_proxy()
            }
        };

        let acl = private_addresses::acl(config.allow_private_addresses);
        let inner = acl.configure(builder()).build()?;
        let inner = with_middleware(inner, Some(acl), config.retries);

        let inner_trusted = if config.allow_private_addresses || config.trusted_origins.is_empty() {
            inner.clone()
        } else {
            with_middleware(builder().build()?, None, config.retries)
        };

        Ok(HttpClient {
            inner,
            inner_trusted,
            trusted_origins: Arc::new(config.trusted_origins.clone()),
            host_credentials: Arc::default(),
        })
    }

    /// The trusted client for URLs on a trusted origin, otherwise the blocking one.
    fn client_for(&self, url: &Url) -> &ClientWithMiddleware {
        if self.trusted_origins.contains(&url.origin()) {
            &self.inner_trusted
        } else {
            &self.inner
        }
    }

    /// Copy of this client that sends only the given credentials,
    /// sharing its connection pool.
    pub fn with_credentials(&self, creds: Vec<HostCredential>) -> Self {
        let host_credentials: HashMap<String, HostCredential> = creds
            .into_iter()
            .map(|credential| (credential.host.clone(), credential))
            .collect();

        Self {
            inner: self.inner.clone(),
            inner_trusted: self.inner_trusted.clone(),
            trusted_origins: self.trusted_origins.clone(),
            host_credentials: Arc::new(host_credentials),
        }
    }

    /// Unconditional fetch, used by feed discovery and icon resolution
    /// (site pages and icon images).
    pub async fn fetch(&self, url: &str) -> WyrmResult<Fetched> {
        let response = self.send(url, None).await?;
        Self::read_response(response).await
    }

    /// Feed polling fetch: sends `validators` as conditional headers and
    /// returns `None` when the server answers 304 Not Modified.
    pub async fn fetch_conditional(
        &self,
        url: &str,
        validators: &HttpValidators,
    ) -> WyrmResult<Option<Fetched>> {
        let response = self.send(url, Some(validators)).await?;

        if response.status() == StatusCode::NOT_MODIFIED {
            return Ok(None);
        }

        Ok(Some(Self::read_response(response).await?))
    }

    /// Sends a GET with any credential saved for the URL's `host:port` and any conditional headers.
    /// Error statuses (4xx/5xx) become errors; a 304 is returned as a response.
    async fn send(&self, url: &str, validators: Option<&HttpValidators>) -> WyrmResult<Response> {
        let url = Url::parse(url).map_err(|_| HttpClientError::InvalidUrl)?;
        let mut request = self.client_for(&url).get(url.clone());

        if let Some(validators) = validators {
            if let Some(etag) = &validators.etag {
                request = request.header(header::IF_NONE_MATCH, etag);
            }
            if let Some(last_modified) = &validators.last_modified {
                request = request.header(header::IF_MODIFIED_SINCE, last_modified);
            }
        }

        let credential = host_key(&url).and_then(|host| self.host_credentials.get(&host));

        if let Some(credential) = credential {
            debug!(
                "sending {:?} credential for {}",
                credential.kind, credential.host
            );
            request = match credential.kind {
                HostCredentialKind::BasicAuth => {
                    request.basic_auth(&credential.name, Some(&credential.secret))
                }
                HostCredentialKind::CustomHeader => {
                    let (name, value) = custom_header(&credential.name, &credential.secret)?;
                    request.header(name, value)
                }
            }
        }

        let response = request.send().await.map_err(send_error)?;

        // The status error alone can't tell a missing credential from a wrong one.
        let status = response.status();
        if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) {
            let final_url = response.url();
            let redirect_note = if &url == final_url {
                String::new()
            } else {
                format!(" (redirected to {final_url})")
            };
            warn!(
                "{status} fetching {url}{redirect_note}; credential sent: {}",
                credential.is_some()
            );
        }

        Ok(response.error_for_status()?)
    }

    /// Reads the headers `Fetched` carries and the whole body, failing once the
    /// body exceeds `MAX_RESPONSE_BYTES`.
    async fn read_response(mut response: Response) -> WyrmResult<Fetched> {
        let read_header = |name| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(String::from)
        };

        let content_type = read_header(header::CONTENT_TYPE).map(|v| {
            v.split(';')
                .next()
                .unwrap_or(&v)
                .trim()
                .to_ascii_lowercase()
        });

        let validators = HttpValidators {
            etag: read_header(header::ETAG),
            last_modified: read_header(header::LAST_MODIFIED),
        };

        if response
            .content_length()
            .is_some_and(|len| len as usize > MAX_RESPONSE_BYTES)
        {
            return Err(HttpClientError::ResponseTooLarge(MAX_RESPONSE_BYTES).into());
        }

        let mut body = BytesMut::new();

        while let Some(chunk) = response.chunk().await? {
            if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(HttpClientError::ResponseTooLarge(MAX_RESPONSE_BYTES).into());
            }
            body.extend_from_slice(&chunk);
        }

        Ok(Fetched {
            body: body.freeze(),
            content_type,
            validators,
        })
    }

    /// Webhook delivery.
    pub async fn post_json(&self, url: &str, body: &serde_json::Value) -> WyrmResult<()> {
        let url = Url::parse(url).map_err(|_| HttpClientError::InvalidUrl)?;

        let client = self.client_for(&url);

        client
            .post(url)
            .header(header::CONTENT_TYPE, "application/json")
            .body(body.to_string())
            .send()
            .await
            .map_err(send_error)?
            .error_for_status()?;
        Ok(())
    }
}

/// Adds logging, the ACL check for literal IP hosts (reqwest skips the resolver for those) and
/// retries.
fn with_middleware(
    client: reqwest::Client,
    acl: Option<Acl>,
    retries: u32,
) -> ClientWithMiddleware {
    let retry_policy = ExponentialBackoff::builder().build_with_max_retries(retries);
    let mut builder = ClientBuilder::new(client).with(LoggingMiddleware);
    if let Some(acl) = acl {
        builder = builder.with(acl);
    }
    builder
        .with(RetryTransientMiddleware::new_with_policy_and_strategy(
            retry_policy,
            BlockedAddressIsFatal,
        ))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::test_servers::{spawn_api_key_echo_server, spawn_etag_server};
    use database::newtypes::{HostCredentialId, UserId};

    #[tokio::test]
    async fn fetch_conditional_returns_etag_then_none_on_not_modified() {
        let url = spawn_etag_server().await;
        let config = HttpConfig {
            timeout: 5,
            connect_timeout: 5,
            retries: 0,
            user_agent: None,
            allow_private_addresses: true,
            trusted_origins: vec![],
        };
        let client = HttpClient::new(&config).unwrap();

        let fetched = client
            .fetch_conditional(&url, &HttpValidators::default())
            .await
            .unwrap()
            .expect("no validators sent, so the server answers 200");
        assert_eq!(&fetched.body[..], b"body");
        assert_eq!(fetched.validators.etag.as_deref(), Some("\"v1\""));

        let revalidated = client
            .fetch_conditional(&url, &fetched.validators)
            .await
            .unwrap();
        assert!(revalidated.is_none());
    }

    fn api_key_credential(user_id: i32, host: String, secret: &str) -> HostCredential {
        HostCredential {
            id: HostCredentialId(user_id),
            user_id: UserId(user_id),
            host,
            kind: HostCredentialKind::CustomHeader,
            name: "x-api-key".into(),
            secret: secret.into(),
            created_at: chrono::Utc::now(),
        }
    }

    #[tokio::test]
    async fn with_credentials_sends_only_that_users_credential() {
        let url = spawn_api_key_echo_server().await;
        let host = host_key(&Url::parse(&url).unwrap()).unwrap();
        let config = HttpConfig {
            timeout: 5,
            connect_timeout: 5,
            retries: 0,
            user_agent: None,
            allow_private_addresses: true,
            trusted_origins: vec![],
        };
        let base = HttpClient::new(&config).unwrap();

        // Both users have a credential for the same host.
        let alice = base.with_credentials(vec![api_key_credential(1, host.clone(), "alice")]);
        let bob = base.with_credentials(vec![api_key_credential(2, host, "bob")]);

        assert_eq!(&alice.fetch(&url).await.unwrap().body[..], b"alice");
        assert_eq!(&bob.fetch(&url).await.unwrap().body[..], b"bob");
        assert_eq!(&base.fetch(&url).await.unwrap().body[..], b"none");
    }
}
