use crate::utils::join_ids;
use database::newtypes::{FeedId, FolderId};
use serde::Serialize;

#[derive(Serialize)]
pub struct FeverFeedsGroup {
    pub group_id: FolderId,
    pub feed_ids: String,
}

impl FeverFeedsGroup {
    pub fn new(folder_id: FolderId, feed_ids: Vec<FeedId>) -> Self {
        Self {
            group_id: folder_id,
            feed_ids: join_ids(&feed_ids),
        }
    }
}
