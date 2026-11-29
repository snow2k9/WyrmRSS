use database::{
    DatabasePool,
    models::{host_credential::HostCredential, instance::LocalInstance},
    newtypes::UserId,
};
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc::Sender;
use wyrm_rss::{
    http::{client::HttpClient, config::HttpConfig},
    url::UrlResolver,
    worker::WorkerCommand,
};
use wyrm_utils::result::WyrmResult;

#[derive(Clone)]
pub struct WyrmContext {
    /// Async database connection pool.
    pub db_pool: DatabasePool,
    /// Instance settings, shared with the RSS worker so admin updates apply without a restart.
    pub local_instance: Arc<RwLock<LocalInstance>>,
    /// Channel to send commands to the background RSS worker.
    pub worker_tx: Sender<WorkerCommand>,
    /// Whether or not this server is running in demo mode.
    /// Demo mode means certain APIs are restricted.
    /// Used for https://demo.wyrmrss.com
    pub run_as_demo: bool,
}

impl WyrmContext {
    /// Builds an HTTP client from the instance settings and the user's
    /// host credentials, for feed discovery and icon fetches.
    pub async fn http(&self, user_id: UserId) -> WyrmResult<HttpClient> {
        let user_creds = HostCredential::get_all_for_user(&self.db_pool, user_id).await?;
        let http = HttpClient::new(&HttpConfig::from(&*self.local_instance.read()?))?;

        Ok(http.with_credentials(user_creds))
    }

    /// Builds a feed URL resolver from the instance settings.
    pub fn url_resolver(&self) -> WyrmResult<UrlResolver> {
        Ok(UrlResolver::from(&*self.local_instance.read()?))
    }

    /// Deny request if server is running in demo mode.
    pub fn deny_in_demo(&self) -> WyrmResult<()> {
        if self.run_as_demo {
            return Err(wyrm_utils::error::WyrmError::DemoRestricted);
        }
        Ok(())
    }
}
