use actix_web::web;

use crate::edges::handlers::{
    claim_edge_handler, create_edge_config_handler, create_edge_handler,
    create_onboarding_pin_handler, delete_edge_handler, get_edge, get_edge_config, get_edges,
    update_edge_config_handler, update_edge_status_handler,
};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/edges")
            .service(get_edges)
            .service(get_edge)
            .service(create_edge_handler)
            .service(update_edge_status_handler)
            .service(delete_edge_handler)
            .service(get_edge_config)
            .service(create_edge_config_handler)
            .service(update_edge_config_handler)
            .service(create_onboarding_pin_handler)
            .service(claim_edge_handler),
    );
}
