use api_utils::context::WyrmContext;
use database::models::local_user::LocalUser;
use wyrm_auth::fever;
use wyrm_utils::result::WyrmResult;

/// The user the api_key belongs to, or None if it matches no one.
pub async fn authenticate(ctx: &WyrmContext, api_key: &str) -> WyrmResult<Option<LocalUser>> {
    let hash = fever::api_key_hash(api_key);
    LocalUser::get_by_fever_api_key_hash(&ctx.db_pool, &hash).await
}
