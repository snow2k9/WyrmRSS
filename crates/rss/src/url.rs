//! URL handling: the form to store and the URL to fetch, per runtime settings.
use crate::{http::private_addresses, rsshub};
use database::utils::runtime_settings::RuntimeSettings;
use reqwest::Url;
use url::Origin;
use wyrm_utils::{
    error::{HttpClientError, WyrmError},
    result::WyrmResult,
};

#[derive(Debug, Clone, Default)]
pub struct UrlResolver {
    rsshub_instance: Option<String>,
    allow_private_addresses: bool,
    trusted_origins: Vec<Origin>,
}

impl From<&RuntimeSettings> for UrlResolver {
    fn from(s: &RuntimeSettings) -> Self {
        UrlResolver {
            rsshub_instance: s.rsshub_instance.clone(),
            allow_private_addresses: s.allow_private_addresses,
            trusted_origins: private_addresses::trusted_origins(s),
        }
    }
}

impl UrlResolver {
    /// The URL to request: rsshub:// resolves against the configured instance;
    /// plain URLs are fetched as is.
    pub fn resolve(&self, url: &str) -> WyrmResult<String> {
        if rsshub::is_rsshub_url(url) {
            rsshub::resolve_url(url, self.rsshub_instance.as_deref())
        } else {
            Ok(url.trim().to_string())
        }
    }

    /// The URL to store: canonical rsshub:// form (also for URLs on the instance),
    /// or a normalized HTTP(S) URL. Literal private IP hosts are rejected unless allowed
    /// or trusted, hostnames are checked at request time, after DNS resolution.
    pub fn normalize(&self, url: &str) -> WyrmResult<String> {
        if rsshub::is_rsshub_url(url) {
            return rsshub::normalize_url(url);
        }

        let parsed =
            Url::parse(url.trim()).map_err(|_| WyrmError::InvalidInput("Invalid URL".into()))?;

        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(WyrmError::InvalidInput("URL must be HTTP(S)".into()));
        }

        if !self.trusted_origins.contains(&parsed.origin()) {
            private_addresses::acl(self.allow_private_addresses)
                .validate_url(&parsed)
                .map_err(|_| HttpClientError::PrivateAddressBlocked)?;
        }

        let url: String = parsed.into();

        if let Some(instance) = &self.rsshub_instance
            && let Some(rsshub_url) = rsshub::from_instance_url(&url, instance)
        {
            Ok(rsshub_url)
        } else {
            Ok(url)
        }
    }

    /// Whether the feed can be fetched with the current settings.
    pub fn is_pollable(&self, url: &str) -> bool {
        if rsshub::is_rsshub_url(url) {
            self.rsshub_instance.is_some()
        } else {
            true
        }
    }

    /// URLs that must serve a feed directly, so HTML discovery is skipped.
    pub fn skips_discovery(&self, url: &str) -> bool {
        rsshub::is_rsshub_url(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_instance(instance: Option<&str>) -> UrlResolver {
        UrlResolver {
            rsshub_instance: instance.map(String::from),
            ..Default::default()
        }
    }

    #[test]
    fn blocks_private_ip_hosts_unless_allowed_or_trusted() {
        let private = "http://192.168.1.10/feed.xml";
        assert!(matches!(
            with_instance(None).normalize(private),
            Err(WyrmError::HttpClient(
                HttpClientError::PrivateAddressBlocked
            ))
        ));

        let allowing = UrlResolver {
            allow_private_addresses: true,
            ..Default::default()
        };
        assert!(allowing.normalize(private).is_ok());

        let trusted = UrlResolver {
            trusted_origins: vec![Url::parse("http://192.168.1.10").unwrap().origin()],
            ..Default::default()
        };
        assert!(trusted.normalize(private).is_ok());
        assert!(trusted.normalize("http://192.168.1.10:8080/").is_err());
    }

    #[test]
    fn resolves_rsshub_and_passes_plain_urls_through() {
        let enabled = with_instance(Some("https://example.com/rsshub"));
        assert_eq!(
            enabled.resolve("rsshub://github/issue/a/b").unwrap(),
            "https://example.com/rsshub/github/issue/a/b"
        );
        let plain = "https://example.com/feed.xml?a=%2F#latest";
        assert_eq!(with_instance(None).resolve(plain).unwrap(), plain);
        assert!(
            with_instance(None)
                .resolve("rsshub://github/issue/a/b")
                .is_err()
        );
    }

    #[test]
    fn normalizes_rsshub_and_plain_urls() {
        let resolver = with_instance(None);
        assert_eq!(
            resolver.normalize(" RSSHUB:///GitHub/x ").unwrap(),
            "rsshub://GitHub/x"
        );
        assert_eq!(
            resolver
                .normalize(" HTTPS://Example.COM:443/Feed.xml?Q=1 ")
                .unwrap(),
            "https://example.com/Feed.xml?Q=1"
        );
        for invalid in [
            "example.com/feed",
            "ftp://example.com/feed",
            "file:///etc/passwd",
        ] {
            assert!(resolver.normalize(invalid).is_err());
        }
    }

    #[test]
    fn stores_urls_on_the_instance_as_rsshub_routes() {
        let enabled = with_instance(Some("https://example.com/rsshub"));
        assert_eq!(
            enabled
                .normalize("HTTPS://Example.com/rsshub/github/issue/a/b")
                .unwrap(),
            "rsshub://github/issue/a/b"
        );
        for plain in [
            "https://example.com/rsshub/",
            "https://other.com/rsshub/github/issue/a/b",
            "https://example.com/rsshubx/feed",
        ] {
            assert!(enabled.normalize(plain).unwrap().starts_with("https://"));
        }
        assert_eq!(
            with_instance(None)
                .normalize("https://example.com/rsshub/github/issue/a/b")
                .unwrap(),
            "https://example.com/rsshub/github/issue/a/b"
        );
    }

    #[test]
    fn rsshub_feeds_are_pollable_only_with_an_instance() {
        let enabled = with_instance(Some("https://example.com/rsshub"));
        let disabled = with_instance(None);
        assert!(enabled.is_pollable("rsshub://github/issue/a/b"));
        assert!(!disabled.is_pollable("rsshub://github/issue/a/b"));
        assert!(disabled.is_pollable("https://example.com/feed.xml"));
    }
}
