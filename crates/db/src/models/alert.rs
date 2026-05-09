use sqlx::types::Uuid;

#[derive(sqlx::FromRow)]
struct AlertRow {
    id: i64,
    uuid: Uuid,
    tenant_id: i64,
    device_id: i64,
    #[sqlx(rename = "type")]
    type_: String,
    severity: i64,
    message: String,
    timestamp: chrono::DateTime<chrono::Utc>,
    resolved: bool,
}
