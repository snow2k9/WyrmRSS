use database::{
    models::post::Post,
    newtypes::{FeedId, PostId},
};
use serde::Serialize;

#[derive(Serialize)]
pub struct FeverItem {
    pub id: PostId,
    pub feed_id: FeedId,
    pub title: String,
    pub author: String,
    pub html: String,
    pub url: String,
    pub is_saved: i32,
    pub is_read: i32,
    pub created_on_time: i64,
}

impl From<Post> for FeverItem {
    fn from(post: Post) -> Self {
        Self {
            id: post.id,
            feed_id: post.feed_id,
            title: post.title.unwrap_or_default(),
            author: post.authors.unwrap_or_default(),
            html: post.content.or(post.description).unwrap_or_default(),
            url: post.url.unwrap_or_default(),
            is_saved: i32::from(post.bookmarked),
            is_read: i32::from(post.is_read),
            created_on_time: post.published_at.timestamp(),
        }
    }
}
