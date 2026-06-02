use actix_identity::Identity;
use actix_web::{web, HttpResponse};
use tera::Tera;
use crate::AppState;
use crate::middleware::auth;
use crate::models::comment::CreateCommentForm;
use crate::services::{comment_service, document_service, user_service};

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

    let comments = comment_service::get_by_document(&conn, &doc_id);
    ctx.insert("document", &doc);
    ctx.insert("comments", &comments);

    let html = tera.render("comments/list.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn create(
    data: web::Data<AppState>,
    path: web::Path<String>,
    form: web::Form<CreateCommentForm>,
    identity: Option<Identity>,
) -> HttpResponse {
    let user_id = match auth::require_auth(&identity) {
        Ok(uid) => uid,
        Err(resp) => return resp,
    };
    let doc_id = path.into_inner();
    let conn = data.db.lock().unwrap();

    if document_service::find_by_id(&conn, &doc_id).is_none() {
        return HttpResponse::NotFound().body("文档未找到");
    }

    match comment_service::create(&conn, &doc_id, &user_id, &form) {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", format!("/documents/{}", doc_id)))
            .finish(),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}

pub async fn resolve(
    data: web::Data<AppState>,
    path: web::Path<String>,
    identity: Option<Identity>,
) -> HttpResponse {
    let _user_id = match auth::require_auth(&identity) {
        Ok(uid) => uid,
        Err(resp) => return resp,
    };
    let comment_id = path.into_inner();
    let conn = data.db.lock().unwrap();

    let comment = match comment_service::find_by_id(&conn, &comment_id) {
        Some(c) => c,
        None => return HttpResponse::NotFound().body("评论未找到"),
    };

    match comment_service::resolve(&conn, &comment_id) {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", format!("/documents/{}", comment.document_id)))
            .finish(),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}
