use chrono::Utc;
use common::error::AppError;
use sqlx::PgPool;

use crate::models::device::{DeviceRow, NewDeviceRow};

pub async fn create_device(pool: &PgPool, device: NewDeviceRow) -> Result<DeviceRow, AppError> {
    let row = sqlx::query_as!(
        DeviceRow,
        r#"
        INSERT INTO assets.devices (
            tenant_id,
            edge_id,
            name,
            type
        )
        VALUES (
            $1,
            $2,
            $3,
            $4
        )
        RETURNING
            id,
            uuid,
            tenant_id,
            edge_id,
            name,
            type as type_,
            last_seen,
            created_at,
            updated_at
        "#,
        device.tenant_id,
        device.edge_id,
        device.name,
        device.type_
    )
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn find_device_by_id(pool: &PgPool, id: i64) -> Result<Option<DeviceRow>, AppError> {
    let row = sqlx::query_as!(
        DeviceRow,
        r#"
        SELECT
            id,
            uuid,
            tenant_id,
            edge_id,
            name,
            type as type_,
            last_seen,
            created_at,
            updated_at
        FROM assets.devices
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

pub async fn find_devices_by_edge(pool: &PgPool, edge_id: i64) -> Result<Vec<DeviceRow>, AppError> {
    let rows = sqlx::query_as!(
        DeviceRow,
        r#"
        SELECT
            id,
            uuid,
            tenant_id,
            edge_id,
            name,
            type as type_,
            last_seen,
            created_at,
            updated_at
        FROM assets.devices
        WHERE edge_id = $1
        "#,
        edge_id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn delete_device(pool: &PgPool, id: i64) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM assets.devices
        WHERE id = $1
        "#,
        id
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update_device_last_seen(pool: &PgPool, device_id: i64) -> Result<(), AppError> {
    let now = Utc::now();
    sqlx::query!(
        r#"
        UPDATE assets.devices
        SET last_seen = $2, updated_at = $2
        WHERE id = $1
        "#,
        device_id,
        now
    )
    .execute(pool)
    .await?;

    Ok(())
}
