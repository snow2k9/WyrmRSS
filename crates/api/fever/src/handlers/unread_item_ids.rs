use crate::{response::FeverResponse, utils::join_ids};
use api_utils::context::WyrmContext;
use database::{newtypes::UserId, views::fever};
use wyrm_utils::result::WyrmResult;

pub async fn handle(
    ctx: &WyrmContext,
    user_id: UserId,
    response: &mut FeverResponse,
) -> WyrmResult<()> {
    let ids = fever::unread_item_ids(&ctx.db_pool, user_id).await?;
    response.unread_item_ids = Some(join_ids(&ids));
    Ok(())
}
