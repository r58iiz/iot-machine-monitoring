use common::error::AppError;
use sqlx::PgPool;

use crate::models::metric::NewMetricRow;

pub async fn insert_metric(pool: &PgPool, metric: NewMetricRow) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        INSERT INTO telemetry.metrics (time, tenant_id, device_id, metric, value, unit)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        metric.time,
        metric.tenant_id,
        metric.device_id,
        metric.metric,
        metric.value,
        metric.unit
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn find_latest_metric_by_device(
    pool: &PgPool,
    device_id: i64,
) -> Result<Option<crate::models::metric::MetricRow>, AppError> {
    let row = sqlx::query_as!(
        crate::models::metric::MetricRow,
        r#"
        SELECT
            time,
            tenant_id,
            device_id,
            metric,
            value,
            unit
        FROM telemetry.metrics
        WHERE device_id = $1
        ORDER BY time DESC
        LIMIT 1
        "#,
        device_id
    )
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

pub async fn find_metrics_by_device(
    pool: &PgPool,
    device_id: i64,
    limit: i64,
) -> Result<Vec<crate::models::metric::MetricRow>, AppError> {
    let rows = sqlx::query_as!(
        crate::models::metric::MetricRow,
        r#"
        SELECT * FROM (
            SELECT
                time,
                tenant_id,
                device_id,
                metric,
                value,
                unit
            FROM telemetry.metrics
            WHERE device_id = $1
            ORDER BY time DESC
            LIMIT $2
        ) sub
        ORDER BY time ASC
        "#,
        device_id,
        limit
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}
