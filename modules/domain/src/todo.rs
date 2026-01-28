use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Todo {
    pub id: i32,
    pub name: String,
    pub done: bool,
    pub tag_ids: Vec<i32>,
}
