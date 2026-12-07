use crate::{
    auth,
    handlers::{
        favicons,
        feeds,
        feeds_groups,
        groups,
        items,
        mark::{self, FeverMark, FeverMarkAs},
        saved_item_ids,
        unread_item_ids,
    },
    response::{self, FeverResponse},
};
use actix_web::web::{Data, Form, Json, Query};
use api_utils::context::WyrmContext;
use database::views::fever;
use serde::Deserialize;
use wyrm_utils::{error::AuthError, result::WyrmResult};

#[derive(Deserialize)]
pub struct FeverQuery {
    // Don't carry values. Equivalent to endpoints
    pub(crate) groups: Option<String>,
    pub(crate) feeds: Option<String>,
    pub(crate) favicons: Option<String>,
    pub(crate) items: Option<String>,
    pub(crate) links: Option<String>,
    pub(crate) unread_item_ids: Option<String>,
    pub(crate) saved_item_ids: Option<String>,
    // Carry values, and come with `items`
    pub(crate) since_id: Option<i32>,
    pub(crate) max_id: Option<i32>,
    pub(crate) with_ids: Option<String>,
}

#[derive(Deserialize)]
pub struct FeverForm {
    api_key: Option<String>,
    pub(crate) mark: Option<FeverMark>,
    #[serde(rename = "as")]
    pub(crate) mark_as: Option<FeverMarkAs>,
    pub(crate) id: Option<i32>,
    pub(crate) before: Option<i64>,
}

pub async fn handle(
    query: Query<FeverQuery>,
    form: Option<Form<FeverForm>>,
    ctx: Data<WyrmContext>,
) -> WyrmResult<Json<FeverResponse>> {
    if !ctx.local_instance.read()?.fever_enabled {
        return Err(AuthError::AuthMethodDisabled("fever".into()).into());
    }

    let Some(api_key) = form.as_ref().and_then(|form| form.api_key.as_deref()) else {
        return Ok(response::unauthenticated());
    };

    let Some(local_user) = auth::authenticate(&ctx, api_key).await? else {
        return Ok(response::unauthenticated());
    };

    // Writes before the reads, so they already reflect the change.
    if let Some(form) = &form {
        mark::handle(&ctx, local_user.id, form).await?;
    }

    let last_fetched_at = fever::last_refreshed_on_time(&ctx.db_pool, local_user.id).await?;

    let mut response = FeverResponse {
        api_version: 3,
        auth: 1,
        last_refreshed_on_time: Some(last_fetched_at.map_or(0, |time| time.timestamp())),
        ..Default::default()
    };

    if query.groups.is_some() {
        groups::handle(&ctx, local_user.id, &mut response).await?;
    }

    if query.groups.is_some() || query.feeds.is_some() {
        feeds_groups::handle(&ctx, local_user.id, &mut response).await?;
    }

    if query.feeds.is_some() {
        feeds::handle(&ctx, local_user.id, &mut response).await?;
    }

    if query.favicons.is_some() {
        favicons::handle(&ctx, local_user.id, &mut response).await?;
    }

    if query.unread_item_ids.is_some() {
        unread_item_ids::handle(&ctx, local_user.id, &mut response).await?;
    }

    if query.saved_item_ids.is_some() {
        saved_item_ids::handle(&ctx, local_user.id, &mut response).await?;
    }

    if query.items.is_some() {
        items::handle(&ctx, local_user.id, &query, &mut response).await?;
    }

    if query.links.is_some() {
        response.links = Some(Vec::new());
    }

    Ok(Json(response))
}
