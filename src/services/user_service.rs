use rusqlite::Connection;
use bcrypt::{verify, hash, DEFAULT_COST};
use uuid::Uuid;
use chrono::Utc;
use crate::models::user::{User, LoginForm, RegisterForm};

pub fn find_by_username(conn: &Connection, username: &str) -> Option<User> {
    conn.query_row(
        "SELECT id, username, email, password_hash, display_name, role, created_at FROM users WHERE username = ?1",
        [username],
        |row| Ok(User {
            id: row.get(0)?,
            username: row.get(1)?,
            email: row.get(2)?,
            password_hash: row.get(3)?,
            display_name: row.get(4)?,
            role: row.get(5)?,
            created_at: row.get(6)?,
        }),
    ).ok()
}

pub fn find_by_id(conn: &Connection, id: &str) -> Option<User> {
    conn.query_row(
        "SELECT id, username, email, password_hash, display_name, role, created_at FROM users WHERE id = ?1",
        [id],
        |row| Ok(User {
            id: row.get(0)?,
            username: row.get(1)?,
            email: row.get(2)?,
            password_hash: row.get(3)?,
            display_name: row.get(4)?,
            role: row.get(5)?,
            created_at: row.get(6)?,
        }),
    ).ok()
}

pub fn verify_password(user: &User, password: &str) -> bool {
    verify(password, &user.password_hash).unwrap_or(false)
}

pub fn create_user(conn: &Connection, form: &RegisterForm) -> Result<User, String> {
    if find_by_username(conn, &form.username).is_some() {
        return Err("用户名已存在".to_string());
    }
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let password_hash = hash(&form.password, DEFAULT_COST).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO users (id, username, email, password_hash, display_name, role, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 'user', ?6)",
        rusqlite::params![id, form.username, form.email, password_hash, form.display_name, now],
    ).map_err(|e| e.to_string())?;
    Ok(User {
        id,
        username: form.username.clone(),
        email: form.email.clone(),
        password_hash,
        display_name: form.display_name.clone(),
        role: "user".to_string(),
        created_at: now,
    })
}

pub fn get_all_users(conn: &Connection) -> Vec<User> {
    let mut stmt = conn.prepare("SELECT id, username, email, password_hash, display_name, role, created_at FROM users").unwrap();
    let rows = stmt.query_map([], |row| Ok(User {
        id: row.get(0)?,
        username: row.get(1)?,
        email: row.get(2)?,
        password_hash: row.get(3)?,
        display_name: row.get(4)?,
        role: row.get(5)?,
        created_at: row.get(6)?,
    })).unwrap();
    rows.filter_map(|r| r.ok()).collect()
}

pub fn authenticate(conn: &Connection, form: &LoginForm) -> Option<User> {
    let user = find_by_username(conn, &form.username)?;
    if verify_password(&user, &form.password) {
        Some(user)
    } else {
        None
    }
}
