use super::private_addresses;
use database::utils::runtime_settings::RuntimeSettings;
use url::Origin;

#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Response timeout
    pub timeout: u64,
    //// Conn timeout
    pub connect_timeout: u64,
    /// Max retries
    pub retries: u32,
    /// User Agent header
    pub user_agent: Option<String>,
    /// Whether private addresses are allowed
    pub allow_private_addresses: bool,
    /// Origins reachable even when private addresses are blocked
    pub trusted_origins: Vec<Origin>,
}

impl From<&RuntimeSettings> for HttpConfig {
    fn from(s: &RuntimeSettings) -> Self {
        HttpConfig {
            timeout: s.http_timeout_secs as u64,
            connect_timeout: s.http_connect_timeout_secs as u64,
            retries: s.http_retries as u32,
            user_agent: s.http_user_agent.clone(),
            allow_private_addresses: s.allow_private_addresses,
            trusted_origins: private_addresses::trusted_origins(s),
        }
    }
}
