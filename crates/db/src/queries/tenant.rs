use crate::{
    connection::Db,
    models::tenant::{NewTenantRow, TenantRow},
};

pub async fn find_tenant_by_tenantslug(
    db: &Db,
    slug: &str,
) -> Result<Option<TenantRow>, sqlx::Error> {
    sqlx::query_as!(
        TenantRow,
        r#"
        SELECT *
        FROM iam.tenants
        WHERE slug = $1
        "#,
        slug
    )
    .fetch_optional(db)
    .await
}

pub async fn create_tenant(db: &Db, tenant: NewTenantRow) -> Result<TenantRow, sqlx::Error> {
    sqlx::query_as!(
        TenantRow,
        r#"
        INSERT INTO iam.tenants (
            name,
            slug
        )
        VALUES (
            $1,
            $2
        )
        RETURNING
            id,
            uuid,
            name,
            slug,
            created_at,
            updated_at
        "#,
        tenant.name,
        tenant.slug,
    )
    .fetch_one(db)
    .await
}
