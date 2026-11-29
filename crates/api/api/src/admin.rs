use actix_web::web::{Data, Json};
use api_utils::{context::WyrmContext, responses::account::AccountResponse};
use database::models::local_user::LocalUser;
use wyrm_auth::authenticated_user::AuthenticatedUser;
use wyrm_utils::result::WyrmResult;

pub async fn list_users(
    user: AuthenticatedUser,
    ctx: Data<WyrmContext>,
) -> WyrmResult<Json<Vec<AccountResponse>>> {
    user.require_admin()?;
    let local_users = LocalUser::list(&ctx.db_pool).await?;
    Ok(Json(
        local_users.into_iter().map(AccountResponse::from).collect(),
    ))
}
