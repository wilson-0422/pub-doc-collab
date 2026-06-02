use actix_identity::Identity;
use actix_web::{web, HttpResponse};
use tera::Tera;
use crate::AppState;
use crate::middleware::auth;
use crate::models::document::{CreateDocumentForm, EditDocumentForm, SearchQuery};
use crate::services::{document_service, comment_service, user_service, version_service};

pub async fn list(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    query: web::Query<SearchQuery>,
    identity: Option<Identity>,
) -> HttpResponse {
    let conn = data.db.lock().unwrap();
    let mut ctx = tera::Context::new();
    let user_id = auth::get_current_user_id(&identity);
    let logged_in = user_id.is_some();
    ctx.insert("logged_in", &logged_in);

    if let Some(ref uid) = user_id {
        if let Some(user) = user_service::find_by_id(&conn, uid) {
            ctx.insert("current_user", &user);
        }
    }

    let documents = document_service::search(&conn, &query);
    let users = user_service::get_all_users(&conn);

    let mut doc_with_owners = Vec::new();
    for doc in &documents {
        let owner = users.iter().find(|u| u.id == doc.owner_id);
        let comment_count = comment_service::count_by_document(&conn, &doc.id);
        let version_count = version_service::get_by_document(&conn, &doc.id).len();
        doc_with_owners.push(serde_json::json!({
            "id": doc.id,
            "title": doc.title,
            "status": doc.status,
            "category": doc.category,
            "created_at": doc.created_at,
            "updated_at": doc.updated_at,
            "owner_name": owner.map(|o| o.display_name.clone()).unwrap_or_default(),
            "comment_count": comment_count,
            "version_count": version_count,
        }));
    }

    ctx.insert("documents", &doc_with_owners);
    ctx.insert("query", &query.q);
    ctx.insert("category", &query.category);

    let html = tera.render("documents/list.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn create_form(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    identity: Option<Identity>,
) -> HttpResponse {
    let user_id = match auth::require_auth(&identity) {
        Ok(uid) => uid,
        Err(resp) => return resp,
    };
    let conn = data.db.lock().unwrap();
    let mut ctx = tera::Context::new();
    ctx.insert("logged_in", &true);
    if let Some(user) = user_service::find_by_id(&conn, &user_id) {
        ctx.insert("current_user", &user);
    }
    let html = tera.render("documents/create.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn create(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    form: web::Form<CreateDocumentForm>,
    identity: Option<Identity>,
) -> HttpResponse {
    let user_id = match auth::require_auth(&identity) {
        Ok(uid) => uid,
        Err(resp) => return resp,
    };
    let conn = data.db.lock().unwrap();
    match document_service::create(&conn, &form, &user_id) {
        Ok(doc) => HttpResponse::Found()
            .insert_header(("Location", format!("/documents/{}", doc.id)))
            .finish(),
        Err(e) => {
            let mut ctx = tera::Context::new();
            ctx.insert("error", &e);
            ctx.insert("logged_in", &true);
            let html = tera.render("documents/create.html", &ctx).unwrap();
            HttpResponse::Ok().content_type("text/html").body(html)
        }
    }
}

pub async fn detail(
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

    let owner = user_service::find_by_id(&conn, &doc.owner_id);
    let comments = comment_service::get_by_document(&conn, &doc_id);
    let version_count = version_service::get_by_document(&conn, &doc_id).len();

    let can_edit = match &user_id {
        Some(uid) => {
            doc.owner_id == *uid
                || permission_service_has_edit(&conn, &doc_id, uid)
        }
        None => false,
    };

    ctx.insert("document", &doc);
    ctx.insert("owner", &owner);
    ctx.insert("comments", &comments);
    ctx.insert("version_count", &version_count);
    ctx.insert("can_edit", &can_edit);
    ctx.insert("comment_count", &comments.len());

    let html = tera.render("documents/detail.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

fn permission_service_has_edit(conn: &rusqlite::Connection, doc_id: &str, user_id: &str) -> bool {
    crate::services::permission_service::check_permission(conn, doc_id, user_id, "editor")
}

pub async fn edit_form(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    path: web::Path<String>,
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

    if doc.owner_id != user_id && !permission_service_has_edit(&conn, &doc_id, &user_id) {
        return HttpResponse::Forbidden().body("无编辑权限");
    }

    let mut ctx = tera::Context::new();
    ctx.insert("logged_in", &true);
    if let Some(user) = user_service::find_by_id(&conn, &user_id) {
        ctx.insert("current_user", &user);
    }
    ctx.insert("document", &doc);

    let html = tera.render("documents/edit.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn update(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    path: web::Path<String>,
    form: web::Form<EditDocumentForm>,
    identity: Option<Identity>,
) -> HttpResponse {
    let user_id = match auth::require_auth(&identity) {
        Ok(uid) => uid,
        Err(resp) => return resp,
    };
    let doc_id = path.into_inner();
    let conn = data.db.lock().unwrap();

    if !permission_service_has_edit(&conn, &doc_id, &user_id) && document_service::find_by_id(&conn, &doc_id).map(|d| d.owner_id != user_id).unwrap_or(true) {
        return HttpResponse::Forbidden().body("无编辑权限");
    }

    match document_service::update(&conn, &doc_id, &form) {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", format!("/documents/{}", doc_id)))
            .finish(),
        Err(e) => {
            let mut ctx = tera::Context::new();
            ctx.insert("error", &e);
            ctx.insert("logged_in", &true);
            let html = tera.render("documents/edit.html", &ctx).unwrap();
            HttpResponse::Ok().content_type("text/html").body(html)
        }
    }
}

pub async fn delete(
    data: web::Data<AppState>,
    path: web::Path<String>,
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

    if doc.owner_id != user_id {
        return HttpResponse::Forbidden().body("仅文档所有者可删除");
    }

    match document_service::delete(&conn, &doc_id) {
        Ok(_) => HttpResponse::Found().insert_header(("Location", "/documents")).finish(),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}
