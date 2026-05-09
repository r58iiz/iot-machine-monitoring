use actix_web::web;

use crate::devices::handlers::{
    create_device_config_handler, create_device_handler, delete_device_handler, get_device,
    get_device_config, get_device_history, get_device_latest, get_devices_by_edge,
    update_device_config_handler,
};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_devices_by_edge)
        .service(create_device_handler)
        .service(get_device)
        .service(delete_device_handler)
        .service(get_device_config)
        .service(create_device_config_handler)
        .service(update_device_config_handler)
        .service(get_device_latest)
        .service(get_device_history);
}
