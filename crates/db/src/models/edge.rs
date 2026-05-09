use sqlx::types::Uuid;

#[derive(sqlx::FromRow)]
pub struct EdgeRow {
    pub id: i64,
    pub uuid: Uuid,
    pub tenant_id: i64,
    pub name: String,
    pub status: i32,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

pub struct NewEdgeRow {
    pub tenant_id: i64,
    pub name: String,
    pub status: i32,
}
