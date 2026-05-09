use crate::{
    connection::Db,
    models::edge_config::{EdgeConfigRow, NewEdgeConfigRow},
};

pub async fn find_edge_config_by_edge_id(
    db: &Db,
    edge_id: i64,
) -> Result<Option<EdgeConfigRow>, sqlx::Error> {
    sqlx::query_as!(
        EdgeConfigRow,
        r#"
        SELECT
            id,
            tenant_id,
            edge_id,
            mqtt_broker_url,
            backend_url,
            buffer_size,
            retry_attempts,
            retry_backoff_ms,
            heartbeat_interval_sec,
            created_at,
            updated_at
        FROM ops.edge_configs
        WHERE edge_id = $1
        "#,
        edge_id
    )
    .fetch_optional(db)
    .await
}

pub async fn create_edge_config(
    db: &Db,
    new_config: NewEdgeConfigRow,
) -> Result<EdgeConfigRow, sqlx::Error> {
    sqlx::query_as!(
        EdgeConfigRow,
        r#"
        INSERT INTO ops.edge_configs (
            tenant_id,
            edge_id,
            mqtt_broker_url,
            backend_url,
            buffer_size,
            retry_attempts,
            retry_backoff_ms,
            heartbeat_interval_sec
        )
        VALUES (
            $1,
            $2,
            $3,
            $4,
            $5,
            $6,
            $7,
            $8
        )
        RETURNING
            id,
            tenant_id,
            edge_id,
            mqtt_broker_url,
            backend_url,
            buffer_size,
            retry_attempts,
            retry_backoff_ms,
            heartbeat_interval_sec,
            created_at,
            updated_at
        "#,
        new_config.tenant_id,
        new_config.edge_id,
        new_config.mqtt_broker_url,
        new_config.backend_url,
        new_config.buffer_size,
        new_config.retry_attempts,
        new_config.retry_backoff_ms,
        new_config.heartbeat_interval_sec,
    )
    .fetch_one(db)
    .await
}

pub async fn update_edge_config(
    db: &Db,
    edge_id: i64,
    config: NewEdgeConfigRow,
) -> Result<EdgeConfigRow, sqlx::Error> {
    sqlx::query_as!(
        EdgeConfigRow,
        r#"
        UPDATE ops.edge_configs
        SET
            mqtt_broker_url = $2,
            backend_url = $3,
            buffer_size = $4,
            retry_attempts = $5,
            retry_backoff_ms = $6,
            heartbeat_interval_sec = $7,
            updated_at = CURRENT_TIMESTAMP
        WHERE edge_id = $1
        RETURNING
            id,
            tenant_id,
            edge_id,
            mqtt_broker_url,
            backend_url,
            buffer_size,
            retry_attempts,
            retry_backoff_ms,
            heartbeat_interval_sec,
            created_at,
            updated_at
        "#,
        edge_id,
        config.mqtt_broker_url,
        config.backend_url,
        config.buffer_size,
        config.retry_attempts,
        config.retry_backoff_ms,
        config.heartbeat_interval_sec,
    )
    .fetch_one(db)
    .await
}

pub async fn delete_edge_config(db: &Db, edge_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        DELETE FROM ops.edge_configs
        WHERE edge_id = $1
        "#,
        edge_id
    )
    .execute(db)
    .await?;

    Ok(())
}
