use actix_identity::Identity;
use actix_web::{web, HttpRequest, HttpResponse};
use tera::Tera;
use crate::AppState;
use crate::middleware::auth;
use crate::services::{document_service, comment_service, user_service};

pub async fn dashboard(
    req: HttpRequest,
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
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

    let documents = document_service::get_all(&conn);
    let doc_count = document_service::count_all(&conn);
    let total_comments = documents.iter().map(|d| comment_service::count_by_document(&conn, &d.id)).sum::<i64>();
    let unresolved = documents.iter().map(|d| comment_service::count_unresolved(&conn, &d.id)).sum::<i64>();

    let my_doc_count = match &user_id {
        Some(uid) => document_service::count_by_owner(&conn, uid),
        None => 0,
    };

    let users = user_service::get_all_users(&conn);

    let mut doc_with_owners = Vec::new();
    for doc in &documents {
        let owner = users.iter().find(|u| u.id == doc.owner_id);
        let comment_count = comment_service::count_by_document(&conn, &doc.id);
        let unresolved_count = comment_service::count_unresolved(&conn, &doc.id);
        doc_with_owners.push(serde_json::json!({
            "id": doc.id,
            "title": doc.title,
            "status": doc.status,
            "category": doc.category,
            "created_at": doc.created_at,
            "updated_at": doc.updated_at,
            "owner_name": owner.map(|o| o.display_name.clone()).unwrap_or_default(),
            "comment_count": comment_count,
            "unresolved_count": unresolved_count,
        }));
    }

    ctx.insert("documents", &doc_with_owners);
    ctx.insert("doc_count", &doc_count);
    ctx.insert("total_comments", &total_comments);
    ctx.insert("unresolved_comments", &unresolved);
    ctx.insert("my_doc_count", &my_doc_count);

    let html = tera.render("index.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}
