use rusqlite::Connection;
use uuid::Uuid;
use chrono::Utc;
use crate::models::comment::{Comment, CreateCommentForm};

pub fn get_by_document(conn: &Connection, document_id: &str) -> Vec<Comment> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.document_id, c.user_id, c.content, c.position, c.resolved, c.created_at, u.username \
         FROM comments c LEFT JOIN users u ON c.user_id = u.id \
         WHERE c.document_id = ?1 ORDER BY c.position ASC, c.created_at ASC"
    ).unwrap();
    let rows = stmt.query_map([document_id], |row| Ok(Comment {
        id: row.get(0)?,
        document_id: row.get(1)?,
        user_id: row.get(2)?,
        content: row.get(3)?,
        position: row.get(4)?,
        resolved: row.get::<_, i32>(5)? != 0,
        created_at: row.get(6)?,
        username: row.get(7)?,
    })).unwrap();
    rows.filter_map(|r| r.ok()).collect()
}

pub fn create(conn: &Connection, document_id: &str, user_id: &str, form: &CreateCommentForm) -> Result<Comment, String> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let position = form.position.unwrap_or(0);
    conn.execute(
        "INSERT INTO comments (id, document_id, user_id, content, position, resolved, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
        rusqlite::params![id, document_id, user_id, form.content, position, now],
    ).map_err(|e| e.to_string())?;
    Ok(Comment {
        id,
        document_id: document_id.to_string(),
        user_id: user_id.to_string(),
        content: form.content.clone(),
        position,
        resolved: false,
        created_at: now,
        username: None,
    })
}

pub fn resolve(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("UPDATE comments SET resolved = 1 WHERE id = ?1", [id]).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn find_by_id(conn: &Connection, id: &str) -> Option<Comment> {
    conn.query_row(
        "SELECT c.id, c.document_id, c.user_id, c.content, c.position, c.resolved, c.created_at, u.username \
         FROM comments c LEFT JOIN users u ON c.user_id = u.id WHERE c.id = ?1",
        [id],
        |row| Ok(Comment {
            id: row.get(0)?,
            document_id: row.get(1)?,
            user_id: row.get(2)?,
            content: row.get(3)?,
            position: row.get(4)?,
            resolved: row.get::<_, i32>(5)? != 0,
            created_at: row.get(6)?,
            username: row.get(7)?,
        }),
    ).ok()
}

pub fn count_by_document(conn: &Connection, document_id: &str) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM comments WHERE document_id = ?1",
        [document_id],
        |row| row.get(0),
    ).unwrap_or(0)
}

pub fn count_unresolved(conn: &Connection, document_id: &str) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM comments WHERE document_id = ?1 AND resolved = 0",
        [document_id],
        |row| row.get(0),
    ).unwrap_or(0)
}
