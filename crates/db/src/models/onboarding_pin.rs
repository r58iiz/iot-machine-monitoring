use chrono::DateTime;

#[derive(sqlx::FromRow, Debug)]
pub struct OnboardingPinRow {
    pub id: i64,
    pub tenant_id: i64,
    pub user_id: i64,
    pub pin_code: String,
    pub used_at: Option<DateTime<chrono::Utc>>,
    pub created_at: DateTime<chrono::Utc>,
    pub expires_at: DateTime<chrono::Utc>,
}

pub struct NewOnboardingPinRow {
    pub tenant_id: i64,
    pub user_id: i64,
    pub pin_code: String,
    pub expires_at: DateTime<chrono::Utc>,
    pub used_at: Option<DateTime<chrono::Utc>>,
}
