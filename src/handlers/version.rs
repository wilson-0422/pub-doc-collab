use actix_identity::Identity;
use actix_web::{web, HttpResponse};
use tera::Tera;
use crate::AppState;
use crate::middleware::auth;
use crate::models::version::SaveVersionForm;
use crate::services::{version_service, document_service, user_service};

pub async fn list(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    path: web::Path<String>,
    identity: Option<Identity>,
) -> HttpResponse {
    let doc_id = path.into_inner();
    let conn = data.db.lock().unwrap();
    let mut ctx = tera::Context::new();
    let user_id = auth::get_current_user_id(&identity);
    ctx.insert("logged_in", &user_id.is_some());

    if let Some(ref uid) = user_id {
        if let Some(user) = user_service::find_by_id(&conn, uid) {
            ctx.insert("current_user", &user);
        }
    }

    let doc = match document_service::find_by_id(&conn, &doc_id) {
        Some(d) => d,
        None => return HttpResponse::NotFound().body("文档未找到"),
    };

    let versions = version_service::get_by_document(&conn, &doc_id);
    ctx.insert("document", &doc);
    ctx.insert("versions", &versions);

    let html = tera.render("versions/list.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn save(
    data: web::Data<AppState>,
    path: web::Path<String>,
    form: web::Form<SaveVersionForm>,
    identity: Option<Identity>,
) -> HttpResponse {
    let user_id = match auth::require_auth(&identity) {
        Ok(uid) => uid,
        Err(resp) => return resp,
    };
    let doc_id = path.into_inner();
    let conn = data.db.lock().unwrap();

    let doc = match document_service::find_by_id(&conn, &doc_id) {
        Some(d) => d,
        None => return HttpResponse::NotFound().body("文档未找到"),
    };

    match version_service::save(&conn, &doc_id, &user_id, &doc.content, &form) {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", format!("/documents/{}/versions", doc_id)))
            .finish(),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}

pub async fn detail(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    path: web::Path<String>,
    identity: Option<Identity>,
) -> HttpResponse {
    let version_id = path.into_inner();
    let conn = data.db.lock().unwrap();
    let mut ctx = tera::Context::new();
    let user_id = auth::get_current_user_id(&identity);
    ctx.insert("logged_in", &user_id.is_some());

    if let Some(ref uid) = user_id {
        if let Some(user) = user_service::find_by_id(&conn, uid) {
            ctx.insert("current_user", &user);
        }
    }

    let version = match version_service::find_by_id(&conn, &version_id) {
        Some(v) => v,
        None => return HttpResponse::NotFound().body("版本未找到"),
    };

    let doc = document_service::find_by_id(&conn, &version.document_id);

    let prev_version = if version.version_number > 1 {
        conn.query_row(
            "SELECT v.id, v.document_id, v.content, v.version_number, v.created_by, v.change_summary, v.created_at, u.username \
             FROM versions v LEFT JOIN users u ON v.created_by = u.id \
             WHERE v.document_id = ?1 AND v.version_number = ?2",
            rusqlite::params![version.document_id, version.version_number - 1],
            |row| Ok(crate::models::version::Version {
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
    } else {
        None
    };

    let diff = match &prev_version {
        Some(prev) => version_service::compute_diff(&prev.content, &version.content),
        None => Vec::new(),
    };

    ctx.insert("version", &version);
    ctx.insert("document", &doc);
    ctx.insert("prev_version", &prev_version);
    ctx.insert("diff", &diff);

    let html = tera.render("versions/detail.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}
