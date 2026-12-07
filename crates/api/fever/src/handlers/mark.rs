use crate::handler::FeverForm;
use api_utils::context::WyrmContext;
use chrono::{DateTime, Utc};
use database::{
    newtypes::{FeedId, FolderId, PostId, UserId},
    views::fever,
};
use serde::Deserialize;
use wyrm_utils::result::WyrmResult;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FeverMarkAs {
    Read,
    Unread,
    Saved,
    Unsaved,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FeverMark {
    Item,
    Feed,
    Group,
}

pub async fn handle(ctx: &WyrmContext, user_id: UserId, form: &FeverForm) -> WyrmResult<()> {
    let (Some(mark), Some(mark_as), Some(id)) = (&form.mark, &form.mark_as, form.id) else {
        return Ok(());
    };

    let pool = &ctx.db_pool;

    match mark {
        FeverMark::Item => match mark_as {
            FeverMarkAs::Read => fever::set_item_read(pool, user_id, PostId(id), true).await,
            FeverMarkAs::Unread => fever::set_item_read(pool, user_id, PostId(id), false).await,
            FeverMarkAs::Saved => fever::set_item_saved(pool, user_id, PostId(id), true).await,
            FeverMarkAs::Unsaved => fever::set_item_saved(pool, user_id, PostId(id), false).await,
        },

        FeverMark::Feed => {
            let Some(before) = read_before(mark_as, form.before) else {
                return Ok(());
            };
            fever::mark_feed_read(pool, user_id, FeedId(id), before).await
        }
        FeverMark::Group => {
            let Some(before) = read_before(mark_as, form.before) else {
                return Ok(());
            };
            let folder_id = (id > 0).then_some(FolderId(id));
            fever::mark_group_read(pool, user_id, folder_id, before).await
        }
    }
}

/// Feeds and groups can only be marked read, and only with a `before` cutoff
/// so that items the client hasn't seen yet are not marked read too.
fn read_before(mark_as: &FeverMarkAs, before: Option<i64>) -> Option<DateTime<Utc>> {
    if !matches!(mark_as, FeverMarkAs::Read) {
        return None;
    }
    DateTime::from_timestamp(before?, 0)
}
