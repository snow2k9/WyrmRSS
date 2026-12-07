use base64::{Engine, engine::general_purpose::STANDARD};
use database::{models::feed_icon::FeedIcon, newtypes::FeedId};
use serde::Serialize;

#[derive(Serialize)]
pub struct FeverFavicon {
    pub id: FeedId,
    pub data: String,
}

impl From<FeedIcon> for FeverFavicon {
    fn from(icon: FeedIcon) -> Self {
        let encoded = STANDARD.encode(icon.data.unwrap_or_default());
        let content_type = icon.content_type.as_deref().unwrap_or("image/x-icon");

        Self {
            id: icon.feed_id,
            data: format!("{content_type};base64,{encoded}"),
        }
    }
}
