use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub id: String,
    pub document_id: String,
    pub user_id: String,
    pub role: String,
    pub created_at: String,
    pub username: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddPermissionForm {
    pub user_id: String,
    pub role: String,
}
