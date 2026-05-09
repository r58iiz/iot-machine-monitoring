use serde::{Deserialize, Serialize};
use sqlx::types::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct DeviceRow {
    pub id: i64,
    pub uuid: Uuid,
    pub tenant_id: i64,
    pub edge_id: i64,
    pub name: String,
    #[sqlx(rename = "type")]
    pub type_: String,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewDeviceRow {
    pub tenant_id: i64,
    pub edge_id: i64,
    pub name: String,
    pub type_: String,
}
