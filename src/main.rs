use actix_files as fs;
use actix_identity::IdentityMiddleware;
use actix_session::{CookieMiddleware, SessionMiddleware, storage::CookieSessionStore};
use actix_web::{web, App, HttpServer, cookie::Key, middleware::Logger};
use rusqlite::Connection;

mod config;
mod handlers;
mod middleware;
mod models;
mod services;

use config::database::init_db;

pub struct AppState {
    pub db: std::sync::Mutex<Connection>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));

    let conn = init_db();
    let data = web::Data::new(AppState {
        db: std::sync::Mutex::new(conn),
    });

    let tera = match tera::Tera::new("templates/**/*") {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Tera parsing error(s): {}", e);
            std::process::exit(1);
        }
    };

    let secret_key = Key::generate();

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .wrap(IdentityMiddleware::default())
            .wrap(
                SessionMiddleware::builder(CookieSessionStore::default(), secret_key.clone())
                    .cookie_name("pub-doc-collab-session".to_string())
                    .cookie_secure(false)
                    .build(),
            )
            .wrap(CookieMiddleware::default())
            .app_data(data.clone())
            .app_data(web::Data::new(tera.clone()))
            .service(fs::Files::new("/static", "static").show_files_listing())
            .route("/", web::get().to(handlers::home::dashboard))
            .route("/login", web::get().to(handlers::auth::login_form))
            .route("/login", web::post().to(handlers::auth::login))
            .route("/register", web::get().to(handlers::auth::register_form))
            .route("/register", web::post().to(handlers::auth::register))
            .route("/logout", web::get().to(handlers::auth::logout))
            .route("/documents", web::get().to(handlers::document::list))
            .route("/documents/create", web::get().to(handlers::document::create_form))
            .route("/documents/create", web::post().to(handlers::document::create))
            .route("/documents/{id}", web::get().to(handlers::document::detail))
            .route("/documents/{id}/edit", web::get().to(handlers::document::edit_form))
            .route("/documents/{id}/edit", web::post().to(handlers::document::update))
            .route("/documents/{id}/delete", web::post().to(handlers::document::delete))
            .route("/documents/{id}/comments", web::get().to(handlers::comment::list))
            .route("/documents/{id}/comments", web::post().to(handlers::comment::create))
            .route("/comments/{id}/resolve", web::post().to(handlers::comment::resolve))
            .route("/documents/{id}/versions", web::get().to(handlers::version::list))
            .route("/documents/{id}/versions/save", web::post().to(handlers::version::save))
            .route("/versions/{id}", web::get().to(handlers::version::detail))
            .route("/documents/{id}/permissions", web::get().to(handlers::permission::list))
            .route("/documents/{id}/permissions", web::post().to(handlers::permission::add))
            .route("/permissions/{id}/delete", web::post().to(handlers::permission::remove))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
