use rusqlite::Connection;
use uuid::Uuid;
use chrono::Utc;
use crate::models::permission::{Permission, AddPermissionForm};

pub fn get_by_document(conn: &Connection, document_id: &str) -> Vec<Permission> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.document_id, p.user_id, p.role, p.created_at, u.username \
         FROM permissions p LEFT JOIN users u ON p.user_id = u.id \
         WHERE p.document_id = ?1 ORDER BY p.created_at ASC"
    ).unwrap();
    let rows = stmt.query_map([document_id], |row| Ok(Permission {
        id: row.get(0)?,
        document_id: row.get(1)?,
        user_id: row.get(2)?,
        role: row.get(3)?,
        created_at: row.get(4)?,
        username: row.get(5)?,
    })).unwrap();
    rows.filter_map(|r| r.ok()).collect()
}

pub fn add(conn: &Connection, document_id: &str, form: &AddPermissionForm) -> Result<Permission, String> {
    let existing = conn.query_row(
        "SELECT COUNT(*) FROM permissions WHERE document_id = ?1 AND user_id = ?2",
        rusqlite::params![document_id, form.user_id],
        |row| row.get::<_, i64>(0),
    ).unwrap_or(0);

    if existing > 0 {
        return Err("该用户已有权限".to_string());
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO permissions (id, document_id, user_id, role, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![id, document_id, form.user_id, form.role, now],
    ).map_err(|e| e.to_string())?;
    Ok(Permission {
        id,
        document_id: document_id.to_string(),
        user_id: form.user_id.clone(),
        role: form.role.clone(),
        created_at: now,
        username: None,
    })
}

pub fn remove(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM permissions WHERE id = ?1", [id]).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn find_by_id(conn: &Connection, id: &str) -> Option<Permission> {
    conn.query_row(
        "SELECT p.id, p.document_id, p.user_id, p.role, p.created_at, u.username \
         FROM permissions p LEFT JOIN users u ON p.user_id = u.id WHERE p.id = ?1",
        [id],
        |row| Ok(Permission {
            id: row.get(0)?,
            document_id: row.get(1)?,
            user_id: row.get(2)?,
            role: row.get(3)?,
            created_at: row.get(4)?,
            username: row.get(5)?,
        }),
    ).ok()
}

pub fn check_permission(conn: &Connection, document_id: &str, user_id: &str, required_role: &str) -> bool {
    let doc_owner: Option<String> = conn.query_row(
        "SELECT owner_id FROM documents WHERE id = ?1",
        [document_id],
        |row| row.get(0),
    ).ok();

    if doc_owner.as_ref().map(|o| o == user_id).unwrap_or(false) {
        return true;
    }

    let user_role: Option<String> = conn.query_row(
        "SELECT role FROM permissions WHERE document_id = ?1 AND user_id = ?2",
        rusqlite::params![document_id, user_id],
        |row| row.get(0),
    ).ok();

    match user_role.as_deref() {
        Some("owner") => true,
        Some("editor") => required_role != "owner",
        Some("viewer") => required_role == "viewer",
        _ => false,
    }
}
