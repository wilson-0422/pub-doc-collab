use rusqlite::Connection;
use uuid::Uuid;
use chrono::Utc;
use crate::models::version::{Version, SaveVersionForm};

pub fn get_by_document(conn: &Connection, document_id: &str) -> Vec<Version> {
    let mut stmt = conn.prepare(
        "SELECT v.id, v.document_id, v.content, v.version_number, v.created_by, v.change_summary, v.created_at, u.username \
         FROM versions v LEFT JOIN users u ON v.created_by = u.id \
         WHERE v.document_id = ?1 ORDER BY v.version_number DESC"
    ).unwrap();
    let rows = stmt.query_map([document_id], |row| Ok(Version {
        id: row.get(0)?,
        document_id: row.get(1)?,
        content: row.get(2)?,
        version_number: row.get(3)?,
        created_by: row.get(4)?,
        change_summary: row.get(5)?,
        created_at: row.get(6)?,
        username: row.get(7)?,
    })).unwrap();
    rows.filter_map(|r| r.ok()).collect()
}

pub fn find_by_id(conn: &Connection, id: &str) -> Option<Version> {
    conn.query_row(
        "SELECT v.id, v.document_id, v.content, v.version_number, v.created_by, v.change_summary, v.created_at, u.username \
         FROM versions v LEFT JOIN users u ON v.created_by = u.id WHERE v.id = ?1",
        [id],
        |row| Ok(Version {
            id: row.get(0)?,
            document_id: row.get(1)?,
            content: row.get(2)?,
            version_number: row.get(3)?,
            created_by: row.get(4)?,
            change_summary: row.get(5)?,
            created_at: row.get(6)?,
            username: row.get(7)?,
        }),
    ).ok()
}

pub fn save(conn: &Connection, document_id: &str, user_id: &str, content: &str, form: &SaveVersionForm) -> Result<Version, String> {
    let max_version: i32 = conn.query_row(
        "SELECT COALESCE(MAX(version_number), 0) FROM versions WHERE document_id = ?1",
        [document_id],
        |row| row.get(0),
    ).unwrap_or(0);

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let version_number = max_version + 1;
    conn.execute(
        "INSERT INTO versions (id, document_id, content, version_number, created_by, change_summary, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![id, document_id, content, version_number, user_id, form.change_summary, now],
    ).map_err(|e| e.to_string())?;
    Ok(Version {
        id,
        document_id: document_id.to_string(),
        content: content.to_string(),
        version_number,
        created_by: user_id.to_string(),
        change_summary: form.change_summary.clone(),
        created_at: now,
        username: None,
    })
}

pub fn get_latest_version(conn: &Connection, document_id: &str) -> Option<Version> {
    let mut versions = get_by_document(conn, document_id);
    versions.sort_by(|a, b| b.version_number.cmp(&a.version_number));
    versions.into_iter().next()
}

pub fn compute_diff(old_content: &str, new_content: &str) -> Vec<String> {
    let old_lines: Vec<&str> = old_content.lines().collect();
    let new_lines: Vec<&str> = new_content.lines().collect();
    let mut diff = Vec::new();
    let max_len = old_lines.len().max(new_lines.len());
    for i in 0..max_len {
        let old_line = old_lines.get(i).copied().unwrap_or("");
        let new_line = new_lines.get(i).copied().unwrap_or("");
        if old_line != new_line {
            if i < old_lines.len() {
                diff.push(format!("- {}", old_line));
            }
            if i < new_lines.len() {
                diff.push(format!("+ {}", new_line));
            }
        }
    }
    diff
}
