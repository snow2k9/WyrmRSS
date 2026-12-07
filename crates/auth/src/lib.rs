//! Authentication: password and OIDC sign-in, sessions and CSRF checks, the
//! desktop key, the setup token, and the middleware for protected routes.
pub mod authenticated_user;
mod desktop_key;
pub mod fever;
#[cfg(feature = "oidc")]
mod http;
pub mod middleware;
#[cfg(feature = "oidc")]
pub mod oidc;
pub mod password;
pub mod session;
pub mod username;

#[cfg(feature = "oidc")]
use crate::oidc::Oidc;
use crate::{authenticated_user::SignIn, session::SessionManager};
use actix_web::HttpRequest;
use database::{DatabasePool, models::session::AuthMethod};
use sha2::{Digest, Sha256};
use wyrm_utils::{config::WyrmStartupConfig, result::WyrmResult};

pub struct Auth {
    desktop_key: Option<String>,
    #[cfg(feature = "oidc")]
    oidc: Option<Oidc>,
    sessions: SessionManager,
    setup_token: Option<String>,
}

impl Auth {
    pub fn new(config: &WyrmStartupConfig) -> WyrmResult<Self> {
        let sessions = SessionManager::from_public_url(&config.public_url()?);

        Ok(Self {
            desktop_key: config.desktop_key.clone(),
            #[cfg(feature = "oidc")]
            oidc: Oidc::new(config)?,
            sessions,
            setup_token: None,
        })
    }

    pub fn methods(&self, allow_password_login: bool) -> Vec<AuthMethod> {
        let mut methods = Vec::new();
        if self.oidc_enabled() {
            methods.push(AuthMethod::Oidc);
        }
        if self.password_enabled(allow_password_login) {
            methods.push(AuthMethod::Password);
        }
        methods
    }

    /// Password login is only turned off while OIDC is configured.
    fn password_enabled(&self, allow_password_login: bool) -> bool {
        allow_password_login || !self.oidc_enabled()
    }

    /// False for a password session while password login is off.
    pub fn session_allowed(&self, sign_in: Option<&SignIn>, allow_password_login: bool) -> bool {
        self.password_enabled(allow_password_login)
            || sign_in.is_none_or(|sign_in| sign_in.auth_method != AuthMethod::Password)
    }

    /// True when OIDC is compiled in and configured.
    fn oidc_enabled(&self) -> bool {
        #[cfg(feature = "oidc")]
        let enabled = self.oidc.is_some();
        #[cfg(not(feature = "oidc"))]
        let enabled = false;
        enabled
    }

    /// The OIDC method, or `AuthMethodDisabled` (404) when it isn't configured.
    #[cfg(feature = "oidc")]
    pub fn oidc(&self) -> WyrmResult<&Oidc> {
        self.oidc
            .as_ref()
            .ok_or_else(|| wyrm_utils::error::AuthError::AuthMethodDisabled("oidc".into()).into())
    }

    pub fn sessions(&self) -> &SessionManager {
        &self.sessions
    }

    pub fn setup_token(&self) -> Option<&str> {
        self.setup_token.as_deref()
    }

    /// Generates a one-time setup token.
    pub fn with_setup_token(self) -> Self {
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).expect("OS random source unavailable");
        let token = hex::encode(bytes);

        Self {
            setup_token: Some(token),
            ..self
        }
    }

    /// True if `provided` is this instance's setup token.
    pub fn setup_token_matches(&self, provided: &str) -> bool {
        self.setup_token
            .as_deref()
            .is_some_and(|token| Sha256::digest(provided.trim()) == Sha256::digest(token))
    }

    /// True when the request carries the desktop app's key.
    pub fn desktop_key_valid(&self, req: &HttpRequest) -> bool {
        desktop_key::valid(req, self)
    }

    /// True when the request carries the desktop key or an active session.
    /// For public routes, which the auth middleware doesn't run on.
    pub async fn is_signed_in(
        &self,
        pool: &DatabasePool,
        req: &HttpRequest,
        allow_password_login: bool,
    ) -> WyrmResult<bool> {
        if self.desktop_key_valid(req) {
            return Ok(true);
        }
        let authenticated = self.sessions.authenticate(pool, req).await?;
        Ok(authenticated.is_some_and(|authenticated| {
            self.session_allowed(authenticated.user.sign_in.as_ref(), allow_password_login)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_public_url_is_an_error() {
        assert!(Auth::new(&WyrmStartupConfig::default()).is_err());
    }

    #[cfg(feature = "oidc")]
    fn oidc_config() -> WyrmStartupConfig {
        WyrmStartupConfig {
            public_url: "https://rss.example.com".into(),
            oidc_issuer_url: Some("https://sso.example.com/realms/wyrm".into()),
            oidc_client_id: Some("wyrm".into()),
            ..Default::default()
        }
    }

    #[cfg(feature = "oidc")]
    #[test]
    fn oidc_is_listed_with_password() {
        use database::models::session::AuthMethod;

        let auth = Auth::new(&oidc_config()).expect("valid config");
        assert!(matches!(
            auth.methods(true).as_slice(),
            [AuthMethod::Oidc, AuthMethod::Password]
        ));
        assert!(auth.oidc().is_ok());
    }

    #[cfg(feature = "oidc")]
    #[test]
    fn password_is_hidden_when_turned_off_with_oidc() {
        let auth = Auth::new(&oidc_config()).expect("valid config");
        assert!(matches!(auth.methods(false).as_slice(), [AuthMethod::Oidc]));
    }

    #[test]
    fn password_stays_on_without_oidc() {
        let config = WyrmStartupConfig {
            public_url: "https://rss.example.com".into(),
            ..Default::default()
        };
        let auth = Auth::new(&config).expect("valid config");
        assert!(matches!(
            auth.methods(false).as_slice(),
            [AuthMethod::Password]
        ));
    }

    fn sign_in_with(auth_method: AuthMethod) -> SignIn {
        SignIn {
            auth_method,
            signed_in_at: chrono::Utc::now(),
        }
    }

    #[cfg(feature = "oidc")]
    #[test]
    fn password_session_is_blocked_when_turned_off_with_oidc() {
        let auth = Auth::new(&oidc_config()).expect("valid config");
        let password = sign_in_with(AuthMethod::Password);
        let oidc = sign_in_with(AuthMethod::Oidc);

        assert!(!auth.session_allowed(Some(&password), false));
        assert!(auth.session_allowed(Some(&oidc), false));
        // The desktop key has no session.
        assert!(auth.session_allowed(None, false));
    }

    #[cfg(feature = "oidc")]
    #[test]
    fn password_session_is_allowed_while_password_login_is_on() {
        let auth = Auth::new(&oidc_config()).expect("valid config");
        let password = sign_in_with(AuthMethod::Password);

        assert!(auth.session_allowed(Some(&password), true));
    }

    #[test]
    fn password_session_is_allowed_without_oidc() {
        let config = WyrmStartupConfig {
            public_url: "https://rss.example.com".into(),
            ..Default::default()
        };
        let auth = Auth::new(&config).expect("valid config");
        let password = sign_in_with(AuthMethod::Password);

        assert!(auth.session_allowed(Some(&password), false));
    }
}
