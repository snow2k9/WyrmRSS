use crate::{objects::feeds_group::FeverFeedsGroup, response::FeverResponse};
use api_utils::context::WyrmContext;
use database::{
    newtypes::{FeedId, FolderId, UserId},
    views::fever,
};
use std::collections::HashMap;
use wyrm_utils::result::WyrmResult;

pub async fn handle(
    ctx: &WyrmContext,
    user_id: UserId,
    response: &mut FeverResponse,
) -> WyrmResult<()> {
    let feeds = fever::feeds(&ctx.db_pool, user_id).await?;

    let mut feed_ids_by_folder: HashMap<FolderId, Vec<FeedId>> = HashMap::new();
    for feed in &feeds {
        if let Some(folder_id) = feed.folder_id {
            feed_ids_by_folder
                .entry(folder_id)
                .or_default()
                .push(feed.id);
        }
    }

    response.feeds_groups = Some(
        feed_ids_by_folder
            .into_iter()
            .map(|(folder_id, feed_ids)| FeverFeedsGroup::new(folder_id, feed_ids))
            .collect(),
    );

    Ok(())
}
