use actix_web::{HttpRequest, HttpResponse, http::header, web::Data};
use api_utils::context::WyrmContext;
use database::models::session::AuthMethod;
use serde::Serialize;
use wyrm_auth::Auth;
use wyrm_utils::result::WyrmResult;

#[derive(Serialize, ts_rs::TS)]
#[ts(export)]
pub struct AuthStatusResponse {
    pub methods: Vec<AuthMethod>,
    pub signed_in: bool,
}

pub async fn status(
    req: HttpRequest,
    ctx: Data<WyrmContext>,
    auth: Data<Auth>,
) -> WyrmResult<HttpResponse> {
    let allow_password_login = ctx.local_instance.read()?.allow_password_login;
    let signed_in = auth
        .is_signed_in(&ctx.db_pool, &req, allow_password_login)
        .await?;

    Ok(HttpResponse::Ok()
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .json(AuthStatusResponse {
            methods: auth.methods(allow_password_login),
            signed_in,
        }))
}
