use actix_identity::Identity;
use actix_web::{web, HttpResponse};
use tera::Tera;
use crate::AppState;
use crate::middleware::auth;
use crate::models::permission::AddPermissionForm;
use crate::services::{permission_service, document_service, user_service};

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

    let permissions = permission_service::get_by_document(&conn, &doc_id);
    let users = user_service::get_all_users(&conn);
    let is_owner = match &user_id {
        Some(uid) => doc.owner_id == *uid,
        None => false,
    };

    ctx.insert("document", &doc);
    ctx.insert("permissions", &permissions);
    ctx.insert("users", &users);
    ctx.insert("is_owner", &is_owner);

    let html = tera.render("documents/detail.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn add(
    data: web::Data<AppState>,
    path: web::Path<String>,
    form: web::Form<AddPermissionForm>,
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
        return HttpResponse::Forbidden().body("仅文档所有者可管理权限");
    }

    match permission_service::add(&conn, &doc_id, &form) {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", format!("/documents/{}", doc_id)))
            .finish(),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}

pub async fn remove(
    data: web::Data<AppState>,
    path: web::Path<String>,
    identity: Option<Identity>,
) -> HttpResponse {
    let user_id = match auth::require_auth(&identity) {
        Ok(uid) => uid,
        Err(resp) => return resp,
    };
    let perm_id = path.into_inner();
    let conn = data.db.lock().unwrap();

    let perm = match permission_service::find_by_id(&conn, &perm_id) {
        Some(p) => p,
        None => return HttpResponse::NotFound().body("权限记录未找到"),
    };

    let doc = match document_service::find_by_id(&conn, &perm.document_id) {
        Some(d) => d,
        None => return HttpResponse::NotFound().body("文档未找到"),
    };

    if doc.owner_id != user_id {
        return HttpResponse::Forbidden().body("仅文档所有者可管理权限");
    }

    match permission_service::remove(&conn, &perm_id) {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", format!("/documents/{}", perm.document_id)))
            .finish(),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}
