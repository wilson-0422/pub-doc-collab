use actix_identity::Identity;
use actix_session::Session;
use actix_web::{web, HttpResponse};
use tera::Tera;
use crate::AppState;
use crate::models::user::{LoginForm, RegisterForm};
use crate::services::user_service;

pub async fn login_form(
    tera: web::Data<Tera>,
    identity: Option<Identity>,
) -> HttpResponse {
    if identity.as_ref().map(|i| i.id().is_ok()).unwrap_or(false) {
        return HttpResponse::Found().insert_header(("Location", "/")).finish();
    }
    let mut ctx = tera::Context::new();
    ctx.insert("error", "");
    let html = tera.render("auth/login.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn login(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    form: web::Form<LoginForm>,
    identity: Option<Identity>,
    session: Session,
) -> HttpResponse {
    let conn = data.db.lock().unwrap();
    match user_service::authenticate(&conn, &form) {
        Some(user) => {
            if let Some(identity) = identity {
                identity.remember(user.id.clone());
            }
            HttpResponse::Found().insert_header(("Location", "/")).finish()
        }
        None => {
            let mut ctx = tera::Context::new();
            ctx.insert("error", "用户名或密码错误");
            ctx.insert("username", &form.username);
            let html = tera.render("auth/login.html", &ctx).unwrap();
            HttpResponse::Ok().content_type("text/html").body(html)
        }
    }
}

pub async fn register_form(
    tera: web::Data<Tera>,
    identity: Option<Identity>,
) -> HttpResponse {
    if identity.as_ref().map(|i| i.id().is_ok()).unwrap_or(false) {
        return HttpResponse::Found().insert_header(("Location", "/")).finish();
    }
    let mut ctx = tera::Context::new();
    ctx.insert("error", "");
    let html = tera.render("auth/register.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn register(
    data: web::Data<AppState>,
    tera: web::Data<Tera>,
    form: web::Form<RegisterForm>,
    identity: Option<Identity>,
) -> HttpResponse {
    let conn = data.db.lock().unwrap();
    match user_service::create_user(&conn, &form) {
        Ok(user) => {
            if let Some(identity) = identity {
                identity.remember(user.id.clone());
            }
            HttpResponse::Found().insert_header(("Location", "/")).finish()
        }
        Err(e) => {
            let mut ctx = tera::Context::new();
            ctx.insert("error", &e);
            ctx.insert("username", &form.username);
            ctx.insert("email", &form.email);
            ctx.insert("display_name", &form.display_name);
            let html = tera.render("auth/register.html", &ctx).unwrap();
            HttpResponse::Ok().content_type("text/html").body(html)
        }
    }
}

pub async fn logout(identity: Option<Identity>) -> HttpResponse {
    if let Some(identity) = identity {
        identity.logout();
    }
    HttpResponse::Found().insert_header(("Location", "/login")).finish()
}
