use serde::{Deserialize, Serialize};

#[derive(Debug, sqlx::FromRow, Serialize, Deserialize)]
pub struct MetricRow {
    pub time: chrono::DateTime<chrono::Utc>,
    pub tenant_id: i64,
    pub device_id: i64,
    pub metric: String,
    pub value: f64,
    pub unit: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewMetricRow {
    pub time: chrono::DateTime<chrono::Utc>,
    pub tenant_id: i64,
    pub device_id: i64,
    pub metric: String,
    pub value: f64,
    pub unit: String,
}
