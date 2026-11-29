use database::models::feed::Feed;

#[derive(Default)]
pub struct HttpValidators {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

impl From<&Feed> for HttpValidators {
    fn from(feed: &Feed) -> Self {
        Self {
            etag: feed.etag.clone(),
            last_modified: feed.last_modified.clone(),
        }
    }
}
