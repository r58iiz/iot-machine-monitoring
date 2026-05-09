use common::models::rule::Rule;
use sqlx::types::Uuid;

#[derive(sqlx::FromRow)]
pub struct RuleRow {
    pub id: i64,
    pub uuid: Uuid,
    pub tenant_id: i64,
    pub rule: sqlx::types::Json<Rule>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
