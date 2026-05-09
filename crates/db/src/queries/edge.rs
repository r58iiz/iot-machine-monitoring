use crate::{
    connection::Db,
    models::edge::{EdgeRow, NewEdgeRow},
};

pub async fn find_edge_by_id(db: &Db, edge_id: i64) -> Result<Option<EdgeRow>, sqlx::Error> {
    sqlx::query_as!(
        EdgeRow,
        r#"
        SELECT
            id,
            uuid,
            tenant_id,
            name,
            status,
            last_seen,
            created_at,
            updated_at
        FROM assets.edges
        WHERE id = $1
        "#,
        edge_id
    )
    .fetch_optional(db)
    .await
}

pub async fn find_edges_by_tenant(db: &Db, tenant_id: i64) -> Result<Vec<EdgeRow>, sqlx::Error> {
    sqlx::query_as!(
        EdgeRow,
        r#"
        SELECT
            id,
            uuid,
            tenant_id,
            name,
            status,
            last_seen,
            created_at,
            updated_at
        FROM assets.edges
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        "#,
        tenant_id
    )
    .fetch_all(db)
    .await
}

pub async fn create_edge(db: &Db, new_edge: NewEdgeRow) -> Result<EdgeRow, sqlx::Error> {
    sqlx::query_as!(
        EdgeRow,
        r#"
        INSERT INTO assets.edges (
            tenant_id,
            name,
            status,
            last_seen
        )
        VALUES (
            $1,
            $2,
            $3,
            CURRENT_TIMESTAMP
        )
        RETURNING
            id,
            uuid,
            tenant_id,
            name,
            status,
            last_seen,
            created_at,
            updated_at
        "#,
        new_edge.tenant_id,
        new_edge.name,
        new_edge.status,
    )
    .fetch_one(db)
    .await
}

pub async fn update_edge_status(
    db: &Db,
    edge_id: i64,
    status: i32,
) -> Result<EdgeRow, sqlx::Error> {
    sqlx::query_as!(
        EdgeRow,
        r#"
        UPDATE assets.edges
        SET status = $2, last_seen = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP
        WHERE id = $1
        RETURNING
            id,
            uuid,
            tenant_id,
            name,
            status,
            last_seen,
            created_at,
            updated_at
        "#,
        edge_id,
        status,
    )
    .fetch_one(db)
    .await
}

pub async fn update_edge_last_seen(db: &Db, edge_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        UPDATE assets.edges
        SET last_seen   = CURRENT_TIMESTAMP,
            updated_at  = CURRENT_TIMESTAMP,
            -- If the edge was marked Offline (2), bring it back to Active (1)
            status      = CASE WHEN status = 2 THEN 1 ELSE status END
        WHERE id = $1
        "#,
        edge_id
    )
    .execute(db)
    .await?;

    Ok(())
}

/// Set status = 2 (Offline) for every Active edge that hasn't been seen
/// within the given number of seconds.
pub async fn mark_stale_edges_offline(
    db: &Db,
    offline_after_seconds: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        r#"
        UPDATE assets.edges
        SET status     = 2,
            updated_at = CURRENT_TIMESTAMP
        WHERE status    = 1
          AND last_seen < NOW() - ($1::bigint * INTERVAL '1 second')
        "#,
        offline_after_seconds
    )
    .execute(db)
    .await?;

    Ok(result.rows_affected())
}

pub async fn delete_edge(db: &Db, edge_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        DELETE FROM assets.edges
        WHERE id = $1
        "#,
        edge_id
    )
    .execute(db)
    .await?;

    Ok(())
}
