//! Fever API keys. A client sends `api_key = md5("username:password")` on every
//! request, and only its SHA-256 is stored.
use crate::session::token_hash;
use md5::{Digest, Md5};

/// The api_key a Fever client computes from the username and Fever password.
pub fn api_key(username: &str, password: &str) -> String {
    hex::encode(Md5::digest(format!("{username}:{password}")))
}

/// What is stored in `local_users.fever_api_key_hash` and looked up per request.
/// Clients may send the md5 in uppercase, so it is lowercased first.
pub fn api_key_hash(api_key: &str) -> String {
    token_hash(&api_key.trim().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_key_matches_md5_of_username_and_password() {
        // md5("kevin:freshrss")
        assert_eq!(
            api_key("kevin", "freshrss"),
            "4a6911fb47a87a77f4de285f4fac856d"
        );
    }

    #[test]
    fn api_key_hash_ignores_case() {
        let key = api_key("kevin", "freshrss");

        assert_eq!(api_key_hash(&key), api_key_hash(&key.to_uppercase()));
    }
}
