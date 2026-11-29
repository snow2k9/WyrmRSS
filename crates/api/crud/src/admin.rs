use actix_web::{
    HttpResponse,
    web::{Data, Json, Path},
};
use api_utils::{context::WyrmContext, responses::account::AccountResponse};
use database::{models::local_user::LocalUser, newtypes::UserId};
use serde::Deserialize;
use wyrm_auth::authenticated_user::AuthenticatedUser;
use wyrm_utils::{error::WyrmError, result::WyrmResult};

#[derive(Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct UpdateUser {
    is_admin: bool,
}

pub async fn update_user(
    user: AuthenticatedUser,
    path: Path<UserId>,
    Json(data): Json<UpdateUser>,
    ctx: Data<WyrmContext>,
) -> WyrmResult<Json<AccountResponse>> {
    ctx.deny_in_demo()?;
    user.require_admin()?;
    let local_user = LocalUser::set_admin(&ctx.db_pool, path.into_inner(), data.is_admin).await?;
    Ok(Json(AccountResponse::from(local_user)))
}

pub async fn delete_user(
    user: AuthenticatedUser,
    path: Path<UserId>,
    ctx: Data<WyrmContext>,
) -> WyrmResult<HttpResponse> {
    ctx.deny_in_demo()?;
    user.require_admin()?;
    let id = path.into_inner();
    if id == user.id {
        return Err(WyrmError::InvalidInput(
            "use the Account section to delete your own account".into(),
        ));
    }
    LocalUser::delete(&ctx.db_pool, id).await?;
    Ok(HttpResponse::NoContent().finish())
}
