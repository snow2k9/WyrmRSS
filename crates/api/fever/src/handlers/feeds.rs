use crate::{objects::feed::FeverFeed, response::FeverResponse};
use api_utils::context::WyrmContext;
use database::{newtypes::UserId, views::fever};
use wyrm_utils::result::WyrmResult;

pub async fn handle(
    ctx: &WyrmContext,
    user_id: UserId,
    response: &mut FeverResponse,
) -> WyrmResult<()> {
    let feeds = fever::feeds(&ctx.db_pool, user_id).await?;
    response.feeds = Some(feeds.into_iter().map(FeverFeed::from).collect());
    Ok(())
}
