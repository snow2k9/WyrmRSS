use super::private_addresses;
use database::models::instance::LocalInstance;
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

impl From<&LocalInstance> for HttpConfig {
    fn from(i: &LocalInstance) -> Self {
        HttpConfig {
            timeout: i.http_timeout_secs as u64,
            connect_timeout: i.http_connect_timeout_secs as u64,
            retries: i.http_retries as u32,
            user_agent: i.http_user_agent.clone(),
            allow_private_addresses: i.allow_private_addresses,
            trusted_origins: private_addresses::trusted_origins(i),
        }
    }
}
