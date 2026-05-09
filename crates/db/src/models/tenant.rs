use sqlx::types::Uuid;

#[derive(sqlx::FromRow)]
pub struct TenantRow {
    pub id: i64,
    pub uuid: Uuid,
    pub name: String,
    pub slug: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

pub struct NewTenantRow {
    pub name: String,
    pub slug: String,
}
