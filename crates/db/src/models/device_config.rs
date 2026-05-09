use serde::{Deserialize, Serialize};

#[derive(Debug, sqlx::FromRow, Serialize, Deserialize)]
pub struct DeviceConfigRow {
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
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewDeviceConfigRow {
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
}
