use actix_web::{HttpResponse, delete, get, patch, post, web};
use chrono::{Duration, Utc};
use common::error::{AppError, DataError, DeviceError};
use db::{
    models::{edge::NewEdgeRow, edge_config::NewEdgeConfigRow},
    queries::{
        edge::{
            create_edge, delete_edge, find_edge_by_id, find_edges_by_tenant, update_edge_status,
        },
        edge_config::{
            create_edge_config, delete_edge_config, find_edge_config_by_edge_id, update_edge_config,
        },
        onboarding_pin::{
            create_or_refresh_onboarding_pin, find_active_onboarding_pin_by_code,
            mark_onboarding_pin_used,
        },
    },
};

use crate::{
    edges::dto::{
        ClaimEdgeRequest, CreateEdgeConfigRequest, CreateEdgeRequest, CreateOnboardingPinRequest,
        EdgeConfigResponse, EdgeResponse, UpdateEdgeStatusRequest,
    },
    extractors::auth::AuthUser,
    state::AppState,
};
use cert::{CaCredentials, sign_csr};

#[utoipa::path(
    path = "/edges",
    responses((status = OK))
)]
#[get("")]
pub async fn get_edges(
    user: AuthUser,
    state: web::Data<AppState>,
) -> Result<HttpResponse, AppError> {
    let edges = find_edges_by_tenant(&state.db, user.tenant_id).await?;

    let response: Vec<EdgeResponse> = edges
        .into_iter()
        .map(|edge| EdgeResponse {
            id: edge.id,
            uuid: edge.uuid.to_string(),
            tenant_id: edge.tenant_id,
            name: edge.name,
            status: edge.status,
            last_seen: edge.last_seen.to_rfc3339(),
            created_at: edge.created_at.to_rfc3339(),
            updated_at: edge.updated_at.to_rfc3339(),
        })
        .collect();

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/edges/{edge_id}",
    responses((status = OK))
)]
#[get("/{edge_id}")]
pub async fn get_edge(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let edge_id = path.into_inner();

    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    // Ensure the edge belongs to the user's tenant
    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let response = EdgeResponse {
        id: edge.id,
        uuid: edge.uuid.to_string(),
        tenant_id: edge.tenant_id,
        name: edge.name,
        status: edge.status,
        last_seen: edge.last_seen.to_rfc3339(),
        created_at: edge.created_at.to_rfc3339(),
        updated_at: edge.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/edges",
    responses((status = OK))
)]
#[post("")]
pub async fn create_edge_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    body: web::Json<CreateEdgeRequest>,
) -> Result<HttpResponse, AppError> {
    // Only admins can create edges
    if matches!(user.role, db::models::user::UserRole::Viewer) {
        return Ok(HttpResponse::Forbidden().json("Only admins/operators can create edges"));
    }

    let new_edge = NewEdgeRow {
        tenant_id: user.tenant_id,
        name: body.name.clone(),
        status: body.status.unwrap_or(0), // Default status
    };

    let edge = create_edge(&state.db, new_edge).await?;

    let response = EdgeResponse {
        id: edge.id,
        uuid: edge.uuid.to_string(),
        tenant_id: edge.tenant_id,
        name: edge.name,
        status: edge.status,
        last_seen: edge.last_seen.to_rfc3339(),
        created_at: edge.created_at.to_rfc3339(),
        updated_at: edge.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Created().json(response))
}

#[utoipa::path(
    path = "/edges/onboarding/pins",
    responses((status = CREATED))
)]
#[post("/onboarding/pins")]
pub async fn create_onboarding_pin_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    body: web::Json<CreateOnboardingPinRequest>,
) -> Result<HttpResponse, AppError> {
    if user.role != db::models::user::UserRole::Admin {
        return Ok(HttpResponse::Forbidden().json("Only admins can generate onboarding pins"));
    }

    let ttl_minutes = body.expires_in_minutes.unwrap_or(15).max(1);
    let expires_at = Utc::now() + Duration::minutes(ttl_minutes);
    let pin_code = db::queries::onboarding_pin::generate_pin_code();

    let pin = create_or_refresh_onboarding_pin(
        &state.db,
        db::models::onboarding_pin::NewOnboardingPinRow {
            tenant_id: user.tenant_id,
            user_id: user.user_id,
            pin_code: pin_code.clone(),
            expires_at,
            used_at: None,
        },
    )
    .await?;

    let response = crate::edges::dto::OnboardingPinResponse {
        pin_code: pin.pin_code,
        expires_at: pin.expires_at.to_rfc3339(),
    };

    Ok(HttpResponse::Created().json(response))
}

#[utoipa::path(
    path = "/edges/claim",
    responses((status = OK))
)]
#[post("/claim")]
pub async fn claim_edge_handler(
    state: web::Data<AppState>,
    body: web::Json<ClaimEdgeRequest>,
) -> Result<HttpResponse, AppError> {
    if body.csr.trim().is_empty() {
        return Err(AppError::Device(DeviceError::InvalidCsr(
            "CSR is required".into(),
        )));
    }

    let pin = find_active_onboarding_pin_by_code(&state.db, &body.pin_code)
        .await?
        .ok_or_else(|| AppError::Device(DeviceError::InvalidPin))?;

    let new_edge = NewEdgeRow {
        tenant_id: pin.tenant_id,
        name: body.edge_name.clone(),
        status: 0,
    };

    let edge = create_edge(&state.db, new_edge).await?;
    mark_onboarding_pin_used(&state.db, pin.id).await?;

    let mqtt_host = std::env::var("MQTT_BROKER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let mqtt_port: u16 = std::env::var("MQTT_BROKER_PORT")
        .unwrap_or_else(|_| "1883".to_string())
        .parse()
        .unwrap_or(1883);

    let ca_cert_pem = if let Ok(path) = std::env::var("CA_CERT_PATH") {
        std::fs::read_to_string(path)
            .map_err(|e| AppError::Device(DeviceError::InvalidCsr(e.to_string())))?
    } else {
        std::env::var("CA_CERT_PEM").unwrap_or_default()
    };

    let ca_key_pem = if let Ok(path) = std::env::var("CA_KEY_PATH") {
        std::fs::read_to_string(path)
            .map_err(|e| AppError::Device(DeviceError::InvalidCsr(e.to_string())))?
    } else {
        std::env::var("CA_KEY_PEM").unwrap_or_default()
    };

    let ca_creds = CaCredentials {
        ca_cert_pem,
        ca_key_pem,
    };

    let edge_crt = sign_csr(&body.csr, &ca_creds, edge.tenant_id, edge.id)
        .map_err(|e| AppError::Device(DeviceError::InvalidCsr(e.to_string())))?;

    let response = crate::edges::dto::ClaimEdgeResponse {
        edge_id: edge.id,
        tenant_id: edge.tenant_id,
        broker_url: format!("mqtts://{}:{}", mqtt_host, mqtt_port),
        status: "bootstrapping".to_string(),
        edge_crt,
        ca_crt: ca_creds.ca_cert_pem,
    };

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/edges/{edge_id}/status",
    responses((status = OK))
)]
#[patch("/{edge_id}/status")]
pub async fn update_edge_status_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<UpdateEdgeStatusRequest>,
) -> Result<HttpResponse, AppError> {
    let edge_id = path.into_inner();

    // Check if edge exists and belongs to tenant
    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    // Only admins can update edge status
    if !matches!(user.role, db::models::user::UserRole::Admin) {
        return Ok(HttpResponse::Forbidden().json("Only admins can update edge status"));
    }

    let updated_edge = update_edge_status(&state.db, edge_id, body.status).await?;

    let response = EdgeResponse {
        id: updated_edge.id,
        uuid: updated_edge.uuid.to_string(),
        tenant_id: updated_edge.tenant_id,
        name: updated_edge.name,
        status: updated_edge.status,
        last_seen: updated_edge.last_seen.to_rfc3339(),
        created_at: updated_edge.created_at.to_rfc3339(),
        updated_at: updated_edge.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/edges/{edge_id}",
    responses((status = OK))
)]
#[delete("/{edge_id}")]
pub async fn delete_edge_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let edge_id = path.into_inner();

    // Check if edge exists and belongs to tenant
    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    // Only admins can delete edges
    if !matches!(user.role, db::models::user::UserRole::Admin) {
        return Ok(HttpResponse::Forbidden().json("Only admins can delete edges"));
    }

    // Delete edge config first (if exists)
    delete_edge_config(&state.db, edge_id).await?;

    // Delete the edge
    delete_edge(&state.db, edge_id).await?;

    Ok(HttpResponse::Ok().json("Edge deleted successfully"))
}

#[utoipa::path(
    path = "/edges/{edge_id}/config",
    responses((status = OK))
)]
#[get("/{edge_id}/config")]
pub async fn get_edge_config(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let edge_id = path.into_inner();

    // Check if edge exists and belongs to tenant
    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    let config = find_edge_config_by_edge_id(&state.db, edge_id)
        .await?
        .ok_or_else(|| {
            AppError::Data(DataError::NotFound {
                resource: "edge_config",
                id: edge_id.to_string(),
            })
        })?;

    let response = EdgeConfigResponse {
        id: config.id,
        tenant_id: config.tenant_id,
        edge_id: config.edge_id,
        mqtt_broker_url: config.mqtt_broker_url,
        backend_url: config.backend_url,
        buffer_size: config.buffer_size,
        retry_attempts: config.retry_attempts,
        retry_backoff_ms: config.retry_backoff_ms,
        heartbeat_interval_sec: config.heartbeat_interval_sec,
        created_at: config.created_at.to_rfc3339(),
        updated_at: config.updated_at.to_rfc3339(),
    };

    // Publish full edge config (including device configs) to MQTT control topic
    {
        use rumqttc::QoS;
        let mut devices_payload: Vec<serde_json::Value> = Vec::new();
        if let Ok(devs) = db::queries::device::find_devices_by_edge(&state.db, edge_id).await {
            for d in devs {
                if let Ok(Some(cfg)) =
                    db::queries::device_config::find_device_config_by_device_id(&state.db, d.id)
                        .await
                {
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
        }

        let payload = serde_json::json!({ "devices": devices_payload });
        let topic = format!(
            "tenant/{}/control/edge/{}/config",
            config.tenant_id, edge_id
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
            eprintln!("Failed to publish edge config for edge {}: {}", edge_id, e);
        }
    }

    // Publish full edge config (including device configs) to MQTT control topic
    {
        use rumqttc::QoS;
        let mut devices_payload: Vec<serde_json::Value> = Vec::new();
        if let Ok(devs) = db::queries::device::find_devices_by_edge(&state.db, edge_id).await {
            for d in devs {
                if let Ok(Some(cfg)) =
                    db::queries::device_config::find_device_config_by_device_id(&state.db, d.id)
                        .await
                {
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
        }

        let payload = serde_json::json!({ "devices": devices_payload });
        let topic = format!(
            "tenant/{}/control/edge/{}/config",
            config.tenant_id, edge_id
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
            eprintln!("Failed to publish edge config for edge {}: {}", edge_id, e);
        }
    }

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    path = "/edges/{edge_id}/config",
    responses((status = OK))
)]
#[post("/{edge_id}/config")]
pub async fn create_edge_config_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<CreateEdgeConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let edge_id = path.into_inner();

    // Check if edge exists and belongs to tenant
    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    // Only admins can create edge configs
    if !matches!(user.role, db::models::user::UserRole::Admin) {
        return Ok(HttpResponse::Forbidden().json("Only admins can create edge configs"));
    }

    // Check if config already exists
    if find_edge_config_by_edge_id(&state.db, edge_id)
        .await?
        .is_some()
    {
        return Ok(HttpResponse::Conflict().json("Edge config already exists"));
    }

    let new_config = NewEdgeConfigRow {
        tenant_id: user.tenant_id,
        edge_id,
        mqtt_broker_url: body.mqtt_broker_url.clone(),
        backend_url: body.backend_url.clone(),
        buffer_size: body.buffer_size,
        retry_attempts: body.retry_attempts,
        retry_backoff_ms: body.retry_backoff_ms,
        heartbeat_interval_sec: body.heartbeat_interval_sec,
    };

    let config = create_edge_config(&state.db, new_config).await?;

    let response = EdgeConfigResponse {
        id: config.id,
        tenant_id: config.tenant_id,
        edge_id: config.edge_id,
        mqtt_broker_url: config.mqtt_broker_url,
        backend_url: config.backend_url,
        buffer_size: config.buffer_size,
        retry_attempts: config.retry_attempts,
        retry_backoff_ms: config.retry_backoff_ms,
        heartbeat_interval_sec: config.heartbeat_interval_sec,
        created_at: config.created_at.to_rfc3339(),
        updated_at: config.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Created().json(response))
}

#[utoipa::path(
    path = "/edges/{edge_id}/config",
    responses((status = OK))
)]
#[patch("/{edge_id}/config")]
pub async fn update_edge_config_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<CreateEdgeConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let edge_id = path.into_inner();

    // Check if edge exists and belongs to tenant
    let edge = find_edge_by_id(&state.db, edge_id).await?.ok_or_else(|| {
        AppError::Data(DataError::NotFound {
            resource: "edge",
            id: edge_id.to_string(),
        })
    })?;

    if edge.tenant_id != user.tenant_id {
        return Ok(HttpResponse::Forbidden().json("Access denied"));
    }

    // Only admins can update edge configs
    if !matches!(user.role, db::models::user::UserRole::Admin) {
        return Ok(HttpResponse::Forbidden().json("Only admins can update edge configs"));
    }

    let update_config = NewEdgeConfigRow {
        tenant_id: user.tenant_id,
        edge_id,
        mqtt_broker_url: body.mqtt_broker_url.clone(),
        backend_url: body.backend_url.clone(),
        buffer_size: body.buffer_size,
        retry_attempts: body.retry_attempts,
        retry_backoff_ms: body.retry_backoff_ms,
        heartbeat_interval_sec: body.heartbeat_interval_sec,
    };

    let already_exists = find_edge_config_by_edge_id(&state.db, edge_id)
        .await?
        .is_some();

    let config = if already_exists {
        update_edge_config(&state.db, edge_id, update_config).await?
    } else {
        create_edge_config(&state.db, update_config).await?
    };

    let response = EdgeConfigResponse {
        id: config.id,
        tenant_id: config.tenant_id,
        edge_id: config.edge_id,
        mqtt_broker_url: config.mqtt_broker_url,
        backend_url: config.backend_url,
        buffer_size: config.buffer_size,
        retry_attempts: config.retry_attempts,
        retry_backoff_ms: config.retry_backoff_ms,
        heartbeat_interval_sec: config.heartbeat_interval_sec,
        created_at: config.created_at.to_rfc3339(),
        updated_at: config.updated_at.to_rfc3339(),
    };

    Ok(HttpResponse::Ok().json(response))
}
