use actix_web::{HttpResponse, delete, get, patch, post, web};
use common::error::{AppError, DataError};
use db::{
    models::{device::NewDeviceRow, device_config::NewDeviceConfigRow},
    queries::{
        device::{create_device, delete_device, find_device_by_id, find_devices_by_edge},
        device_config::{
            create_device_config, delete_device_config, find_device_config_by_device_id,
            update_device_config,
        },
        edge::find_edge_by_id,
    },
};

use crate::{
    devices::dto::{
        CreateDeviceConfigRequest, CreateDeviceRequest, DeviceConfigResponse, DeviceResponse,
    },
    extractors::auth::AuthUser,
    state::AppState,
};

#[utoipa::path(
    path = "/edges/{edge_id}/devices",
    responses((status = OK))
)]
#[get("/edges/{edge_id}/devices")]
pub async fn get_devices_by_edge(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let edge_id = path.into_inner();

    // Ensure edge belongs to user's tenant
    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let devices = find_devices_by_edge(&state.db, edge_id).await?;

    let response: Vec<DeviceResponse> = devices
        .into_iter()
        .map(|device| DeviceResponse {
            id: device.id,
            uuid: device.uuid.to_string(),
            tenant_id: device.tenant_id,
            edge_id: device.edge_id,
            name: device.name,
            type_: device.type_,
            last_seen: device.last_seen.to_rfc3339(),
            created_at: device.created_at.to_rfc3339(),
            updated_at: device.updated_at.to_rfc3339(),
        })
        .collect();

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/edges/{edge_id}/devices",
    responses((status = CREATED))
)]
#[post("/edges/{edge_id}/devices")]
pub async fn create_device_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<CreateDeviceRequest>,
) -> Result<HttpResponse, AppError> {
    if matches!(user.role, db::models::user::UserRole::Viewer) {
        return Ok(HttpResponse::Forbidden().json("Only admins/operators can create devices"));
    }

    let edge_id = path.into_inner();
    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    if edge.status != 1 {
        return Ok(HttpResponse::BadRequest()
            .json("Cannot add devices to inactive or bootstrapping edges"));
    }

    let new_device = NewDeviceRow {
        tenant_id: user.tenant_id,
        edge_id,
        name: body.name.clone(),
        type_: body.type_.clone(),
    };

    let device = create_device(&state.db, new_device).await?;

    let response = DeviceResponse {
        id: device.id,
        uuid: device.uuid.to_string(),
        tenant_id: device.tenant_id,
        edge_id: device.edge_id,
        name: device.name,
        type_: device.type_,
        last_seen: device.last_seen.to_rfc3339(),
        created_at: device.created_at.to_rfc3339(),
        updated_at: device.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Created().json(response))
}

#[utoipa::path(
    path = "/devices/{device_id}/metrics/latest",
    responses((status = OK))
)]
#[get("/devices/{device_id}/metrics/latest")]
pub async fn get_device_latest_metric(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let metric = db::queries::metric::find_latest_metric_by_device(&state.db, device_id).await?;
    if let Some(m) = metric {
        return Ok(HttpResponse::Ok().json(m));
    }

    Ok(HttpResponse::NotFound().json("No metrics found"))
}

#[get("/devices/{device_id}")]
pub async fn get_device(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let response = DeviceResponse {
        id: device.id,
        uuid: device.uuid.to_string(),
        tenant_id: device.tenant_id,
        edge_id: device.edge_id,
        name: device.name,
        type_: device.type_,
        last_seen: device.last_seen.to_rfc3339(),
        created_at: device.created_at.to_rfc3339(),
        updated_at: device.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/devices/{device_id}",
    responses((status = OK))
)]
#[delete("/devices/{device_id}")]
pub async fn delete_device_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    if !matches!(user.role, db::models::user::UserRole::Admin) {
        return Ok(HttpResponse::Forbidden().json("Only admins can delete devices"));
    }

    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    delete_device_config(&state.db, device_id).await?;
    delete_device(&state.db, device_id).await?;

    Ok(HttpResponse::Ok().json("Device deleted successfully"))
}

#[utoipa::path(
    path = "/devices/{device_id}/config",
    responses((status = OK))
)]
#[get("/devices/{device_id}/config")]
pub async fn get_device_config(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let config = find_device_config_by_device_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device_config",
                id: device_id.to_string(),
            })
        })?;

    let response = DeviceConfigResponse {
        id: config.id,
        tenant_id: config.tenant_id,
        device_id: config.device_id,
        protocol: config.protocol,
        host: config.host,
        port: config.port,
        register_address: config.register_address,
        register_type: config.register_type,
        metric: config.metric,
        aggregation: config.aggregation,
        unit: config.unit,
        sampling_interval_sec: config.sampling_interval_sec as i32,
        reporting_interval_sec: config.reporting_interval_sec as i32,
        created_at: config.created_at.to_rfc3339(),
        updated_at: config.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/devices/{device_id}/config",
    responses((status = CREATED))
)]
#[post("/devices/{device_id}/config")]
pub async fn create_device_config_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<CreateDeviceConfigRequest>,
) -> Result<HttpResponse, AppError> {
    if !matches!(user.role, db::models::user::UserRole::Admin) {
        return Ok(HttpResponse::Forbidden().json("Only admins can create device configs"));
    }

    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let already_exists = find_device_config_by_device_id(&state.db, device_id)
        .await?
        .is_some();

    let new_config = NewDeviceConfigRow {
        tenant_id: user.tenant_id,
        device_id,
        protocol: body.protocol.clone(),
        port: body.port,
        metric: body.metric.clone(),
        aggregation: body.aggregation.clone(),
        unit: body.unit.clone(),
        sampling_interval_sec: body.sampling_interval_sec,
        reporting_interval_sec: body.reporting_interval_sec,
        host: body.host.clone(),
        register_address: body.register_address,
        register_type: body.register_type.clone(),
    };

    let config = if already_exists {
        update_device_config(&state.db, device_id, new_config).await?
    } else {
        create_device_config(&state.db, new_config).await?
    };

    // --- Publish updated full EdgeConfig via MQTT (all device configs for the edge) ---
    use rumqttc::QoS;

    let mut devices_payload: Vec<serde_json::Value> = Vec::new();
    // gather devices under this edge and their configs
    let devices = find_devices_by_edge(&state.db, device.edge_id).await?;
    for d in devices {
        if let Some(cfg) = find_device_config_by_device_id(&state.db, d.id).await? {
            devices_payload.push(serde_json::json!({
                "device_id": cfg.device_id,
                "protocol": cfg.protocol.clone(),
                "host": cfg.host.clone(),
                "port": cfg.port,
                "register_address": cfg.register_address,
                "register_type": cfg.register_type.clone(),
                "metric": cfg.metric.clone(),
                "sampling_interval_sec": cfg.sampling_interval_sec
            }));
        }
    }

    let payload = serde_json::json!({ "devices": devices_payload });

    let topic = format!(
        "tenant/{}/control/edge/{}/config",
        config.tenant_id, device.edge_id
    );
    if let Err(e) = state
        .mqtt_client
        .publish(
            &topic,
            QoS::AtLeastOnce,
            false,
            payload.to_string().into_bytes(),
        )
        .await
    {
        eprintln!(
            "Failed to publish edge config for edge {}: {}",
            device.edge_id, e
        );
    }
    // -------------------------------------------

    let response = DeviceConfigResponse {
        id: config.id,
        tenant_id: config.tenant_id,
        device_id: config.device_id,
        protocol: config.protocol,
        host: config.host,
        port: config.port,
        register_address: config.register_address,
        register_type: config.register_type,
        metric: config.metric,
        aggregation: config.aggregation,
        unit: config.unit,
        sampling_interval_sec: config.sampling_interval_sec as i32,
        reporting_interval_sec: config.reporting_interval_sec as i32,
        created_at: config.created_at.to_rfc3339(),
        updated_at: config.updated_at.to_rfc3339(),
    };

    if already_exists {
        Ok(HttpResponse::Ok().json(response))
    } else {
        Ok(HttpResponse::Created().json(response))
    }
}

#[utoipa::path(
    path = "/devices/{device_id}/config",
    responses((status = OK))
)]
#[patch("/devices/{device_id}/config")]
pub async fn update_device_config_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<CreateDeviceConfigRequest>,
) -> Result<HttpResponse, AppError> {
    if !matches!(user.role, db::models::user::UserRole::Admin) {
        return Ok(HttpResponse::Forbidden().json("Only admins can update device configs"));
    }

    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    if find_device_config_by_device_id(&state.db, device_id)
        .await?
        .is_none()
    {
        return Ok(HttpResponse::NotFound().json("Device config not found"));
    }

    let new_config = NewDeviceConfigRow {
        tenant_id: user.tenant_id,
        device_id,
        protocol: body.protocol.clone(),
        port: body.port,
        metric: body.metric.clone(),
        aggregation: body.aggregation.clone(),
        unit: body.unit.clone(),
        sampling_interval_sec: body.sampling_interval_sec,
        reporting_interval_sec: body.reporting_interval_sec,
        host: body.host.clone(),
        register_address: body.register_address,
        register_type: body.register_type.clone(),
    };

    let config = update_device_config(&state.db, device_id, new_config).await?;

    use rumqttc::QoS;
    let mut devices_payload: Vec<serde_json::Value> = Vec::new();
    let devices = find_devices_by_edge(&state.db, device.edge_id).await?;
    for d in devices {
        if let Some(cfg) = find_device_config_by_device_id(&state.db, d.id).await? {
            devices_payload.push(serde_json::json!({
                "device_id": cfg.device_id,
                "protocol": cfg.protocol.clone(),
                "host": cfg.host.clone(),
                "port": cfg.port,
                "register_address": cfg.register_address,
                "register_type": cfg.register_type.clone(),
                "metric": cfg.metric.clone(),
                "sampling_interval_sec": cfg.sampling_interval_sec
            }));
        }
    }

    let payload = serde_json::json!({ "devices": devices_payload });
    let topic = format!(
        "tenant/{}/control/edge/{}/config",
        config.tenant_id, device.edge_id
    );
    if let Err(e) = state
        .mqtt_client
        .publish(
            &topic,
            QoS::AtLeastOnce,
            false,
            payload.to_string().into_bytes(),
        )
        .await
    {
        eprintln!(
            "Failed to publish edge config for edge {}: {}",
            device.edge_id, e
        );
    }

    let response = DeviceConfigResponse {
        id: config.id,
        tenant_id: config.tenant_id,
        device_id: config.device_id,
        protocol: config.protocol,
        host: config.host,
        port: config.port,
        register_address: config.register_address,
        register_type: config.register_type,
        metric: config.metric,
        aggregation: config.aggregation,
        unit: config.unit,
        sampling_interval_sec: config.sampling_interval_sec as i32,
        reporting_interval_sec: config.reporting_interval_sec as i32,
        created_at: config.created_at.to_rfc3339(),
        updated_at: config.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Ok().json(response))
}

#[derive(serde::Deserialize)]
pub struct HistoryQuery {
    pub limit: Option<i64>,
}

#[utoipa::path(
    path = "/devices/{device_id}/history",
    responses((status = OK))
)]
#[get("/devices/{device_id}/history")]
pub async fn get_device_history(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    query: web::Query<HistoryQuery>,
) -> Result<HttpResponse, AppError> {
    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let limit = query.limit.unwrap_or(100).clamp(1, 1000);
    let metrics = db::queries::metric::find_metrics_by_device(&state.db, device_id, limit).await?;

    let response: Vec<serde_json::Value> = metrics
        .into_iter()
        .map(|m| {
            serde_json::json!({
                "metric": m.metric,
                "value": m.value,
                "time": m.time.to_rfc3339()
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/devices/{device_id}/metrics/latest",
    responses((status = OK))
)]
#[get("/devices/{device_id}/metrics/latest")]
pub async fn get_device_latest(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let device_id = path.into_inner();
    let device = find_device_by_id(&state.db, device_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "device",
                id: device_id.to_string(),
            })
        })?;

    if device.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let metric = db::queries::metric::find_latest_metric_by_device(&state.db, device_id).await?;

    if let Some(m) = metric {
        let response = serde_json::json!({
            "metric": m.metric,
            "value": m.value,
            "unit": m.unit,
            "time": m.time.to_rfc3339()
        });
        return Ok(HttpResponse::Ok().json(response));
    }

    Ok(HttpResponse::NoContent().finish())
}
