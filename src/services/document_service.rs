use rusqlite::Connection;
use uuid::Uuid;
use chrono::Utc;
use crate::models::document::{Document, CreateDocumentForm, EditDocumentForm, SearchQuery};

pub fn find_by_id(conn: &Connection, id: &str) -> Option<Document> {
    conn.query_row(
        "SELECT id, title, content, owner_id, status, category, created_at, updated_at FROM documents WHERE id = ?1",
        [id],
        |row| Ok(Document {
            id: row.get(0)?,
            title: row.get(1)?,
            content: row.get(2)?,
            owner_id: row.get(3)?,
            status: row.get(4)?,
            category: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        }),
    ).ok()
}

pub fn get_all(conn: &Connection) -> Vec<Document> {
    let mut stmt = conn.prepare("SELECT id, title, content, owner_id, status, category, created_at, updated_at FROM documents ORDER BY updated_at DESC").unwrap();
    let rows = stmt.query_map([], |row| Ok(Document {
        id: row.get(0)?,
        title: row.get(1)?,
        content: row.get(2)?,
        owner_id: row.get(3)?,
        status: row.get(4)?,
        category: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })).unwrap();
    rows.filter_map(|r| r.ok()).collect()
}

pub fn search(conn: &Connection, query: &SearchQuery) -> Vec<Document> {
    let mut sql = String::from("SELECT id, title, content, owner_id, status, category, created_at, updated_at FROM documents WHERE 1=1");
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(ref q) = query.q {
        if !q.is_empty() {
            sql.push_str(" AND (title LIKE ? OR content LIKE ?)");
            let pattern = format!("%{}%", q);
            params.push(Box::new(pattern.clone()));
            params.push(Box::new(pattern));
        }
    }

    if let Some(ref cat) = query.category {
        if !cat.is_empty() {
            sql.push_str(" AND category = ?");
            params.push(Box::new(cat.clone()));
        }
    }

    sql.push_str(" ORDER BY updated_at DESC");

    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let mut stmt = conn.prepare(&sql).unwrap();
    let rows = stmt.query_map(param_refs.as_slice(), |row| Ok(Document {
        id: row.get(0)?,
        title: row.get(1)?,
        content: row.get(2)?,
        owner_id: row.get(3)?,
        status: row.get(4)?,
        category: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })).unwrap();
    rows.filter_map(|r| r.ok()).collect()
}

pub fn create(conn: &Connection, form: &CreateDocumentForm, owner_id: &str) -> Result<Document, String> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO documents (id, title, content, owner_id, status, category, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 'draft', ?5, ?6, ?7)",
        rusqlite::params![id, form.title, form.content, owner_id, form.category, now, now],
    ).map_err(|e| e.to_string())?;
    Ok(Document {
        id,
        title: form.title.clone(),
        content: form.content.clone(),
        owner_id: owner_id.to_string(),
        status: "draft".to_string(),
        category: form.category.clone(),
        created_at: now.clone(),
        updated_at: now,
    })
}

pub fn update(conn: &Connection, id: &str, form: &EditDocumentForm) -> Result<Document, String> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE documents SET title = ?1, content = ?2, category = ?3, status = ?4, updated_at = ?5 WHERE id = ?6",
        rusqlite::params![form.title, form.content, form.category, form.status, now, id],
    ).map_err(|e| e.to_string())?;
    find_by_id(conn, id).ok_or("文档未找到".to_string())
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM comments WHERE document_id = ?1", [id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM versions WHERE document_id = ?1", [id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM permissions WHERE document_id = ?1", [id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM documents WHERE id = ?1", [id]).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn count_by_owner(conn: &Connection, owner_id: &str) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM documents WHERE owner_id = ?1",
        [owner_id],
        |row| row.get(0),
    ).unwrap_or(0)
}

pub fn count_all(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM documents", [], |row| row.get(0)).unwrap_or(0)
}
