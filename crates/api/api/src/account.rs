use actix_web::web::{Data, Json};
use api_utils::{context::WyrmContext, responses::account::AccountResponse};
use database::models::local_user::LocalUser;
use wyrm_auth::authenticated_user::AuthenticatedUser;
use wyrm_utils::result::WyrmResult;

pub async fn get(
    user: AuthenticatedUser,
    ctx: Data<WyrmContext>,
) -> WyrmResult<Json<AccountResponse>> {
    let local_user = LocalUser::get(&ctx.db_pool, user.id).await?;
    Ok(Json(local_user.into()))
}
