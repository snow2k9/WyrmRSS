use crate::{objects::favicon::FeverFavicon, response::FeverResponse};
use api_utils::context::WyrmContext;
use database::{newtypes::UserId, views::fever};
use wyrm_utils::result::WyrmResult;

pub async fn handle(
    ctx: &WyrmContext,
    user_id: UserId,
    response: &mut FeverResponse,
) -> WyrmResult<()> {
    let favicons = fever::favicons(&ctx.db_pool, user_id).await?;
    response.favicons = Some(favicons.into_iter().map(FeverFavicon::from).collect());
    Ok(())
}
