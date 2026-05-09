use actix_web::web;

use crate::users::handlers::{
    delete_user_handler, update_password_handler, update_user_role_handler,
};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/users")
            .service(update_user_role_handler)
            .service(update_password_handler)
            .service(delete_user_handler),
    );
}
