use database::{models::feed::Feed, newtypes::FeedId};
use serde::Serialize;

#[derive(Serialize)]
pub struct FeverFeed {
    pub id: FeedId,
    pub favicon_id: FeedId,
    pub title: String,
    pub url: String,
    pub site_url: String,
    pub is_spark: i32,
    pub last_updated_on_time: i64,
}

impl From<Feed> for FeverFeed {
    fn from(feed: Feed) -> Self {
        Self {
            id: feed.id,
            favicon_id: feed.id,
            title: feed.title,
            site_url: feed.url.clone(),
            url: feed.url,
            is_spark: 0,
            last_updated_on_time: feed.last_fetched_at.map_or(0, |time| time.timestamp()),
        }
    }
}
