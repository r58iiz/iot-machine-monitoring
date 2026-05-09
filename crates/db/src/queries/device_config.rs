use common::error::AppError;
use sqlx::PgPool;

use crate::models::device_config::{DeviceConfigRow, NewDeviceConfigRow};

pub async fn create_device_config(
    pool: &PgPool,
    config: NewDeviceConfigRow,
) -> Result<DeviceConfigRow, AppError> {
    let row = sqlx::query_as!(
        DeviceConfigRow,
        r#"
        INSERT INTO ops.device_configs (
            tenant_id,
            device_id,
            protocol,
            host,
            port,
            register_address,
            register_type,
            metric,
            aggregation,
            unit,
            sampling_interval_sec,
            reporting_interval_sec
        )
        VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12
        )
        RETURNING
            id,
            tenant_id,
            device_id,
            protocol,
            host,
            port,
            register_address,
            register_type,
            metric,
            aggregation,
            unit,
            sampling_interval_sec,
            reporting_interval_sec,
            created_at,
            updated_at
        "#,
        config.tenant_id,
        config.device_id,
        config.protocol,
        config.host,
        config.port,
        config.register_address,
        config.register_type,
        config.metric,
        config.aggregation,
        config.unit,
        config.sampling_interval_sec,
        config.reporting_interval_sec
    )
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn find_device_config_by_device_id(
    pool: &PgPool,
    device_id: i64,
) -> Result<Option<DeviceConfigRow>, AppError> {
    let row = sqlx::query_as!(
        DeviceConfigRow,
        r#"
        SELECT
            id,
            tenant_id,
            device_id,
            protocol,
            host,
            port,
            register_address,
            register_type,
            metric,
            aggregation,
            unit,
            sampling_interval_sec,
            reporting_interval_sec,
            created_at,
            updated_at
        FROM ops.device_configs
        WHERE device_id = $1
        "#,
        device_id
    )
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

pub async fn update_device_config(
    pool: &PgPool,
    device_id: i64,
    config: NewDeviceConfigRow,
) -> Result<DeviceConfigRow, AppError> {
    let row = sqlx::query_as!(
        DeviceConfigRow,
        r#"
        UPDATE ops.device_configs
        SET
            protocol = $1,
            host = $2,
            port = $3,
            register_address = $4,
            register_type = $5,
            metric = $6,
            aggregation = $7,
            unit = $8,
            sampling_interval_sec = $9,
            reporting_interval_sec = $10,
            updated_at = NOW()
        WHERE device_id = $11
        RETURNING
            id,
            tenant_id,
            device_id,
            protocol,
            host,
            port,
            register_address,
            register_type,
            metric,
            aggregation,
            unit,
            sampling_interval_sec,
            reporting_interval_sec,
            created_at,
            updated_at
        "#,
        config.protocol,
        config.host,
        config.port,
        config.register_address,
        config.register_type,
        config.metric,
        config.aggregation,
        config.unit,
        config.sampling_interval_sec,
        config.reporting_interval_sec,
        device_id,
    )
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn delete_device_config(pool: &PgPool, device_id: i64) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM ops.device_configs
        WHERE device_id = $1
        "#,
        device_id
    )
    .execute(pool)
    .await?;

    Ok(())
}
