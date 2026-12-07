use crate::objects::{
    favicon::FeverFavicon,
    feed::FeverFeed,
    feeds_group::FeverFeedsGroup,
    group::FeverGroup,
    item::FeverItem,
};
use actix_web::web::Json;
use serde::Serialize;

/// The JSON body of every Fever response. `api_version` and `auth` are always set, the
/// other fields only after sign-in and for the keys the client asked for.
#[derive(Serialize, Default)]
pub struct FeverResponse {
    pub api_version: i32,
    pub auth: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_refreshed_on_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<FeverGroup>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feeds_groups: Option<Vec<FeverFeedsGroup>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feeds: Option<Vec<FeverFeed>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favicons: Option<Vec<FeverFavicon>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread_item_ids: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_item_ids: Option<String>,
    /// Always empty, Wyrm has no hot links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<()>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<FeverItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

pub(crate) fn unauthenticated() -> Json<FeverResponse> {
    Json(FeverResponse {
        api_version: 3,
        auth: 0,
        ..Default::default()
    })
}
