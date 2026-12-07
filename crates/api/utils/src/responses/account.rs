use chrono::{DateTime, Utc};
use database::{models::local_user::LocalUser, newtypes::UserId};
use serde::Serialize;

/// A user account, the signed-in user's own or one in the admin user list.
#[derive(Serialize, ts_rs::TS)]
#[ts(export)]
pub struct AccountResponse {
    pub id: UserId,
    /// Lowercase, can't be changed.
    pub username: String,
    /// Whether the user can sign in with a password.
    pub has_password: bool,
    /// Whether the user has a Fever password set.
    pub has_fever_password: bool,
    /// Whether an OIDC identity is linked to the account.
    pub oidc_linked: bool,
    /// Whether the user can change instance settings.
    pub is_admin: bool,
    /// When the user last refreshed their feeds manually.
    pub last_manual_poll_at: Option<DateTime<Utc>>,
    /// When the user account was created.
    pub created_at: DateTime<Utc>,
}

impl From<LocalUser> for AccountResponse {
    fn from(user: LocalUser) -> Self {
        AccountResponse {
            id: user.id,
            username: user.username,
            has_password: user.password_hash.is_some(),
            has_fever_password: user.fever_api_key_hash.is_some(),
            oidc_linked: user.oidc_subject.is_some(),
            is_admin: user.is_admin,
            last_manual_poll_at: user.last_manual_poll_at,
            created_at: user.created_at,
        }
    }
}
