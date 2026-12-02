use actix_web::{
    Error,
    FromRequest,
    HttpMessage,
    HttpRequest,
    dev::Payload,
    error::ErrorUnauthorized,
};
use chrono::{DateTime, TimeDelta, Utc};
use database::{
    models::{
        local_user::LocalUser,
        session::{AuthMethod, Session},
    },
    newtypes::UserId,
};
use std::future::{Ready, ready};
use wyrm_utils::{error::AuthError, result::WyrmResult};

/// How and when the current session signed in.
#[derive(Clone)]
pub struct SignIn {
    pub auth_method: AuthMethod,
    pub signed_in_at: DateTime<Utc>,
}

impl From<&Session> for SignIn {
    fn from(session: &Session) -> Self {
        Self {
            auth_method: session.auth_method,
            signed_in_at: session.created_at,
        }
    }
}

/// The signed-in user. This is what API handlers get from middleware.
#[derive(Clone)]
pub struct AuthenticatedUser {
    pub id: UserId,
    pub username: String,
    pub is_admin: bool,
    /// None when signed in with the desktop app's key.
    pub sign_in: Option<SignIn>,
}

impl AuthenticatedUser {
    pub fn new(user: LocalUser, sign_in: Option<SignIn>) -> Self {
        Self {
            id: user.id,
            username: user.username,
            is_admin: user.is_admin,
            sign_in,
        }
    }
}

impl FromRequest for AuthenticatedUser {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    /// Reads the user the auth middleware put into the request.
    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let result = req
            .extensions()
            .get::<AuthenticatedUser>()
            .cloned()
            .ok_or_else(|| ErrorUnauthorized("Authentication required"));

        ready(result)
    }
}

/// How long a sign-in counts as recent for sensitive changes.
const RECENT_SIGN_IN: TimeDelta = TimeDelta::minutes(10);

impl AuthenticatedUser {
    /// Errors with a 403 unless the user is an admin.
    pub fn require_admin(&self) -> WyrmResult<()> {
        if !self.is_admin {
            return Err(AuthError::AdminRequired.into());
        }
        Ok(())
    }

    /// Errors with a 403 unless this session signed in with `method` within [`RECENT_SIGN_IN`].
    pub fn require_recent_sign_in(&self, method: AuthMethod) -> WyrmResult<()> {
        let is_recent = self.sign_in.as_ref().is_some_and(|sign_in| {
            sign_in.auth_method == method && Utc::now() - sign_in.signed_in_at <= RECENT_SIGN_IN
        });
        if !is_recent {
            return Err(AuthError::RecentSignInRequired.into());
        }
        Ok(())
    }
}
