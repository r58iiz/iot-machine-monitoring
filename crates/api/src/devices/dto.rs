use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateDeviceRequest {
    pub name: String,
    pub type_: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DeviceResponse {
    pub id: i64,
    pub uuid: String,
    pub tenant_id: i64,
    pub edge_id: i64,
    pub name: String,
    pub type_: String,
    pub last_seen: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateDeviceConfigRequest {
    pub protocol: String,
    pub host: String,
    pub port: Option<i32>,
    pub register_address: i32,
    pub register_type: String,
    pub metric: String,
    pub aggregation: String,
    pub unit: String,
    pub sampling_interval_sec: i32,
    pub reporting_interval_sec: i32,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DeviceConfigResponse {
    pub id: i64,
    pub tenant_id: i64,
    pub device_id: i64,
    pub protocol: String,
    pub host: String,
    pub port: Option<i32>,
    pub register_address: i32,
    pub register_type: String,
    pub metric: String,
    pub aggregation: String,
    pub unit: String,
    pub sampling_interval_sec: i32,
    pub reporting_interval_sec: i32,
    pub created_at: String,
    pub updated_at: String,
}
