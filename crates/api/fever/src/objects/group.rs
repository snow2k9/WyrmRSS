use database::{models::folder::Folder, newtypes::FolderId};
use serde::Serialize;

#[derive(Serialize)]
pub struct FeverGroup {
    pub id: FolderId,
    pub title: String,
}

impl From<Folder> for FeverGroup {
    fn from(folder: Folder) -> Self {
        Self {
            id: folder.id,
            title: folder.name,
        }
    }
}
