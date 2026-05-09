#[derive(sqlx::FromRow)]
pub struct EdgeConfigRow {
    pub id: i64,
    pub tenant_id: i64,
    pub edge_id: i64,
    pub mqtt_broker_url: String,
    pub backend_url: String,
    pub buffer_size: i32,
    pub retry_attempts: i32,
    pub retry_backoff_ms: i32,
    pub heartbeat_interval_sec: Option<i32>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

pub struct NewEdgeConfigRow {
    pub tenant_id: i64,
    pub edge_id: i64,
    pub mqtt_broker_url: String,
    pub backend_url: String,
    pub buffer_size: i32,
    pub retry_attempts: i32,
    pub retry_backoff_ms: i32,
    pub heartbeat_interval_sec: Option<i32>,
}
