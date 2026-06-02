use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub document_id: String,
    pub user_id: String,
    pub content: String,
    pub position: i32,
    pub resolved: bool,
    pub created_at: String,
    pub username: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentForm {
    pub content: String,
    pub position: Option<i32>,
}
