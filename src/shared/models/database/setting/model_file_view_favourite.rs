use dioxus::fullstack::serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct RecordFileViewFavourite {
    pub id: i64,
    pub user_id: i64,
    pub index: i64,
    pub path: String,
}
