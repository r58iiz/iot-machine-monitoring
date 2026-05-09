use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateEdgeRequest {
    pub name: String,
    pub status: Option<i32>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct EdgeResponse {
    pub id: i64,
    pub uuid: String,
    pub tenant_id: i64,
    pub name: String,
    pub status: i32,
    pub last_seen: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct UpdateEdgeStatusRequest {
    pub status: i32,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateOnboardingPinRequest {
    pub expires_in_minutes: Option<i64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OnboardingPinResponse {
    pub pin_code: String,
    pub expires_at: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ClaimEdgeRequest {
    pub pin_code: String,
    pub csr: String,
    pub edge_name: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ClaimEdgeResponse {
    pub edge_id: i64,
    pub tenant_id: i64,
    pub broker_url: String,
    pub status: String,
    pub edge_crt: String,
    pub ca_crt: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateEdgeConfigRequest {
    pub mqtt_broker_url: String,
    pub backend_url: String,
    pub buffer_size: i32,
    pub retry_attempts: i32,
    pub retry_backoff_ms: i32,
    pub heartbeat_interval_sec: Option<i32>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct EdgeConfigResponse {
    pub id: i64,
    pub tenant_id: i64,
    pub edge_id: i64,
    pub mqtt_broker_url: String,
    pub backend_url: String,
    pub buffer_size: i32,
    pub retry_attempts: i32,
    pub retry_backoff_ms: i32,
    pub heartbeat_interval_sec: Option<i32>,
    pub created_at: String,
    pub updated_at: String,
}
