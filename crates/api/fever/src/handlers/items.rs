use crate::{
    handler::FeverQuery,
    objects::item::FeverItem,
    response::FeverResponse,
    utils::split_ids,
};
use api_utils::context::WyrmContext;
use database::{
    newtypes::{PostId, UserId},
    views::fever::{self, FeverItemsFilter},
};
use wyrm_utils::result::WyrmResult;

pub async fn handle(
    ctx: &WyrmContext,
    user_id: UserId,
    query: &FeverQuery,
    response: &mut FeverResponse,
) -> WyrmResult<()> {
    let posts = fever::items(&ctx.db_pool, user_id, items_filter(query)).await?;

    response.items = Some(posts.into_iter().map(FeverItem::from).collect());
    response.total_items = Some(fever::total_items(&ctx.db_pool, user_id).await?);
    Ok(())
}

/// Picks the first of since_id, max_id or with_ids that is set, else starts at the oldest post.
fn items_filter(query: &FeverQuery) -> FeverItemsFilter {
    if let Some(since_id) = query.since_id {
        FeverItemsFilter::SinceId(PostId(since_id))
    } else if let Some(max_id) = query.max_id {
        FeverItemsFilter::MaxId((max_id > 0).then_some(PostId(max_id)))
    } else if let Some(with_ids) = &query.with_ids {
        FeverItemsFilter::WithIds(split_ids(with_ids))
    } else {
        FeverItemsFilter::SinceId(PostId(0))
    }
}
