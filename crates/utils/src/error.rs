use actix_web::{
    HttpResponse,
    error,
    http::{StatusCode, header::ContentType},
};
use diesel::result::DatabaseErrorKind;

#[derive(thiserror::Error, Debug)]
pub enum AuthError {
    #[error("auth method disabled: {0}")]
    AuthMethodDisabled(String),
    #[error("invalid authentication configuration: {0}")]
    InvalidAuthConfig(String),
    #[error("authentication provider unavailable: {0}")]
    AuthProviderUnavailable(String),
    #[error("csrf check failed")]
    CsrfCheckFailed,
    #[error("login failed: {0}")]
    LoginFailed(String),
    #[error("password hashing failed: {0}")]
    PasswordHashing(String),
    #[error("invalid setup token")]
    InvalidSetupToken,
    #[error("invalid credentials")]
    InvalidCredentials,
    #[error("no user linked to OIDC subject {0}")]
    OidcSubjectNotLinked(String),
    #[error("operation requires admin privileges")]
    AdminRequired,
    #[error("account registration is closed")]
    RegistrationClosed,
    #[error("recent sign-in required")]
    RecentSignInRequired,
}

#[derive(thiserror::Error, Debug)]
pub enum HttpClientError {
    #[error("unauthorized")]
    Unauthorized,
    #[error("http error: {0}")]
    ClientError(#[from] reqwest::Error),
    #[error("middleware error: {0}")]
    MiddlewareError(#[from] reqwest_middleware::Error),
    #[error("response body exceeds {0} bytes")]
    ResponseTooLarge(usize),
    #[error("private address blocked")]
    PrivateAddressBlocked,
    #[error("invalid URL")]
    InvalidUrl,
}

#[derive(thiserror::Error, Debug)]
pub enum HttpServerError {
    #[error("bind error: {0}")]
    BindError(#[from] std::io::Error),
    #[error("run error: {0}")]
    RunError(std::io::Error),
}

#[derive(thiserror::Error, Debug)]
pub enum DatabaseError {
    #[error("pool error: {0}")]
    PoolError(deadpool::managed::PoolError<diesel_async::pooled_connection::PoolError>),
    #[error("pool builder error: {0}")]
    PoolBuildError(deadpool::managed::BuildError),
    #[error("connection error: {0}")]
    ConnectionError(diesel::result::ConnectionError),
    #[error("migration error: {0}")]
    MigrationError(Box<dyn std::error::Error + Send + Sync + 'static>),
    #[error("query failed: {0}")]
    QueryFailed(diesel::result::Error),
    #[error("unique violation: {0}")]
    UniqueViolation(diesel::result::Error),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("not found")]
    NotFound,
    #[error("connection timeout")]
    Timeout,
}

#[derive(thiserror::Error, Debug)]
pub enum WyrmError {
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error("api restricted in demo mode")]
    DemoRestricted,
    #[error(transparent)]
    HttpServer(#[from] HttpServerError),
    #[error(transparent)]
    HttpClient(#[from] HttpClientError),
    #[error("rss parse feed error: {0}")]
    ParseFeedError(#[from] feed_rs::parser::ParseFeedError),
    #[error("xml serialize error: {0}")]
    XmlSerializeError(quick_xml::se::SeError),
    #[error("xml deserialize error: {0}")]
    XmlDeserializeError(quick_xml::de::DeError),
    #[error("rss worker error: {0}")]
    WorkerError(String),
    #[error("lock poisoned: {0}")]
    LockPoisoned(String),
    #[error("invalid webhook template: {0}")]
    WebhookTemplate(String),
    #[error("folder name cannot be empty")]
    EmptyFolderName,
    #[error("feed discovery failed: {0}")]
    FeedDiscovery(String),
    #[error("invalid config: {0}")]
    StartupConfigError(#[from] config::ConfigError),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("too many requests: {0}")]
    TooManyRequests(String),
}

impl From<reqwest::Error> for WyrmError {
    fn from(e: reqwest::Error) -> Self {
        if matches!(
            e.status(),
            Some(reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN)
        ) {
            return WyrmError::HttpClient(HttpClientError::Unauthorized);
        }

        WyrmError::HttpClient(HttpClientError::ClientError(e))
    }
}

impl From<reqwest_middleware::Error> for WyrmError {
    fn from(e: reqwest_middleware::Error) -> Self {
        WyrmError::HttpClient(HttpClientError::MiddlewareError(e))
    }
}

impl From<deadpool::managed::PoolError<diesel_async::pooled_connection::PoolError>> for WyrmError {
    fn from(e: deadpool::managed::PoolError<diesel_async::pooled_connection::PoolError>) -> Self {
        WyrmError::Database(DatabaseError::PoolError(e))
    }
}

impl From<diesel::result::ConnectionError> for WyrmError {
    fn from(e: diesel::result::ConnectionError) -> Self {
        WyrmError::Database(DatabaseError::ConnectionError(e))
    }
}
impl<T> From<std::sync::PoisonError<T>> for WyrmError {
    fn from(e: std::sync::PoisonError<T>) -> Self {
        WyrmError::LockPoisoned(e.to_string())
    }
}

impl From<diesel::result::Error> for WyrmError {
    fn from(e: diesel::result::Error) -> Self {
        match e {
            diesel::result::Error::NotFound => WyrmError::Database(DatabaseError::NotFound),
            diesel::result::Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _) => {
                WyrmError::Database(DatabaseError::UniqueViolation(e))
            }
            _ => WyrmError::Database(DatabaseError::QueryFailed(e)),
        }
    }
}

impl WyrmError {
    /// Status and client-facing message. Unlisted errors become a generic 500,
    /// so internal diesel or pool detail never reaches the response body.
    fn response_parts(&self) -> (StatusCode, &str) {
        match self {
            // HTTP client
            Self::HttpClient(HttpClientError::PrivateAddressBlocked) => {
                (StatusCode::BAD_REQUEST, "private address blocked")
            }
            Self::HttpClient(HttpClientError::InvalidUrl) => {
                (StatusCode::BAD_REQUEST, "invalid URL")
            }

            // Database
            Self::Database(DatabaseError::NotFound) => (StatusCode::NOT_FOUND, "not found"),
            Self::Database(DatabaseError::Conflict(msg)) => (StatusCode::CONFLICT, msg.as_str()),
            Self::Database(DatabaseError::UniqueViolation(_)) => (StatusCode::CONFLICT, "conflict"),

            // Auth
            Self::Auth(AuthError::RegistrationClosed) => {
                (StatusCode::FORBIDDEN, "account registration is closed")
            }
            Self::Auth(AuthError::AdminRequired) => {
                (StatusCode::FORBIDDEN, "operation requires admin privileges")
            }
            Self::Auth(AuthError::InvalidAuthConfig(_)) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "authentication is misconfigured on the server, see the server logs",
            ),
            Self::Auth(AuthError::InvalidSetupToken) => {
                (StatusCode::FORBIDDEN, "invalid setup token")
            }
            Self::Auth(AuthError::InvalidCredentials) => {
                (StatusCode::UNAUTHORIZED, "invalid username or password")
            }
            Self::Auth(AuthError::AuthMethodDisabled(_)) => (StatusCode::NOT_FOUND, "not found"),
            Self::Auth(AuthError::CsrfCheckFailed) => (StatusCode::FORBIDDEN, "csrf check failed"),
            Self::Auth(AuthError::LoginFailed(_)) => (StatusCode::UNAUTHORIZED, "login failed"),
            Self::Auth(AuthError::OidcSubjectNotLinked(_)) => (
                StatusCode::UNAUTHORIZED,
                "no account is linked to this identity",
            ),
            Self::Auth(AuthError::AuthProviderUnavailable(_)) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "authentication provider unavailable",
            ),
            Self::Auth(AuthError::RecentSignInRequired) => {
                (StatusCode::FORBIDDEN, "sign in again to make this change")
            }

            // Requests
            Self::DemoRestricted => (StatusCode::FORBIDDEN, "api restricted in demo mode"),
            Self::XmlDeserializeError(_) => (StatusCode::BAD_REQUEST, "invalid request body"),
            Self::WebhookTemplate(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
            Self::EmptyFolderName => (StatusCode::BAD_REQUEST, "folder name cannot be empty"),
            Self::FeedDiscovery(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
            Self::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
            Self::TooManyRequests(msg) => (StatusCode::TOO_MANY_REQUESTS, msg.as_str()),

            _ => (StatusCode::INTERNAL_SERVER_ERROR, "internal server error"),
        }
    }

    /// Fixed name the frontend can match on. Unlike the message, it never gets reworded.
    /// This is useful when returning a 403 to the frontend due to the instance running
    /// in demo mode, where 403's can also be returned for other reasons.
    fn code(&self) -> Option<&'static str> {
        match self {
            Self::DemoRestricted => Some("demo_restricted"),
            Self::Auth(AuthError::RecentSignInRequired) => Some("recent_sign_in_required"),
            _ => None,
        }
    }

    /// Short curated message saved as a feed's `last_error`. Never includes the URL.
    pub fn fetch_error_message(&self) -> String {
        match self {
            Self::HttpClient(HttpClientError::Unauthorized) => "Access denied".into(),
            Self::HttpClient(HttpClientError::ClientError(err)) => err
                .status()
                .map(|status| format!("HTTP {}", status.as_u16()))
                .unwrap_or_else(|| "Connection failed".into()),
            Self::HttpClient(HttpClientError::ResponseTooLarge(_)) => "Feed too large".into(),
            Self::HttpClient(HttpClientError::PrivateAddressBlocked) => {
                "Private address blocked".into()
            }
            Self::HttpClient(HttpClientError::InvalidUrl) => "Invalid URL".into(),
            Self::ParseFeedError(_) => "Invalid feed".into(),
            Self::Database(_) => "Database error".into(),
            _ => "Fetch failed".into(),
        }
    }
}

impl error::ResponseError for WyrmError {
    fn error_response(&self) -> HttpResponse {
        let (status, message) = self.response_parts();
        // Server faults log the full error, expected client errors only at debug
        if status.is_server_error() {
            tracing::error!("{self}");
        } else {
            tracing::debug!("{self}");
        }
        let mut body = serde_json::json!({ "error": message });
        if let Some(code) = self.code() {
            body["code"] = code.into();
        }
        HttpResponse::build(status)
            .insert_header(ContentType::json())
            .body(body.to_string())
    }

    fn status_code(&self) -> StatusCode {
        self.response_parts().0
    }
}
