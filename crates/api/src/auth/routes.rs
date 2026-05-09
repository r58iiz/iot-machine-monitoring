use actix_web::web;

use crate::auth::handlers::{create_user_handler, login, logout, me, register};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .service(login)
            .service(logout)
            .service(me)
            .service(register)
            .service(create_user_handler),
    );
}
