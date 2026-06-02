use actix_identity::Identity;
use actix_web::{HttpRequest, HttpResponse};

pub fn get_current_user_id(identity: &Option<Identity>) -> Option<String> {
    identity.as_ref()?.id().ok()
}

pub fn require_auth(identity: &Option<Identity>) -> Result<String, HttpResponse> {
    match identity {
        Some(id) => id.id().map_err(|_| HttpResponse::Unauthorized().finish()),
        None => Err(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish()),
    }
}

pub fn is_authenticated(identity: &Option<Identity>) -> bool {
    identity.as_ref().map_or(false, |id| id.id().is_ok())
}
