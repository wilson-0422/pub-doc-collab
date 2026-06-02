use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub id: String,
    pub document_id: String,
    pub content: String,
    pub version_number: i32,
    pub created_by: String,
    pub change_summary: String,
    pub created_at: String,
    pub username: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveVersionForm {
    pub change_summary: String,
}
