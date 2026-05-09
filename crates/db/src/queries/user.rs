use crate::{
    connection::Db,
    models::user::{NewUserRow, UserRole, UserRow},
};

pub async fn find_user_by_email(db: &Db, email: &str) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        r#"
        SELECT
            id,
            uuid,
            tenant_id,
            email,
            password,
            role as "role: crate::models::user::UserRole",
            created_at,
            updated_at
        FROM iam.users
        WHERE email = $1
        "#,
        email
    )
    .fetch_optional(db)
    .await
}

pub async fn find_user_by_tenant_and_email(
    db: &Db,
    tenant_slug: &str,
    email: &str,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        r#"
        SELECT
            u.id,
            u.uuid,
            u.tenant_id,
            u.email,
            u.password,
            u.role as "role: crate::models::user::UserRole",
            u.created_at,
            u.updated_at
        FROM iam.users u
        INNER JOIN iam.tenants t
            ON t.id = u.tenant_id
        WHERE t.slug = $1
          AND u.email = $2
        "#,
        tenant_slug,
        email
    )
    .fetch_optional(db)
    .await
}

pub async fn create_user(db: &Db, new_user: NewUserRow) -> Result<UserRow, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        r#"
        INSERT INTO iam.users (
            tenant_id,
            email,
            password,
            role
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
            email,
            password,
            role as "role: crate::models::user::UserRole",
            created_at,
            updated_at
        "#,
        new_user.tenant_id,
        new_user.email,
        new_user.password,
        new_user.role as UserRole,
    )
    .fetch_one(db)
    .await
}

pub async fn find_user_by_id(db: &Db, user_id: i64) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        r#"
        SELECT
            id,
            uuid,
            tenant_id,
            email,
            password,
            role as "role: crate::models::user::UserRole",
            created_at,
            updated_at
        FROM iam.users
        WHERE id = $1
        "#,
        user_id
    )
    .fetch_optional(db)
    .await
}

pub async fn update_user_role(
    db: &Db,
    user_id: i64,
    role: UserRole,
) -> Result<UserRow, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        r#"
        UPDATE iam.users
        SET role = $2, updated_at = NOW()
        WHERE id = $1
        RETURNING
            id,
            uuid,
            tenant_id,
            email,
            password,
            role as "role: crate::models::user::UserRole",
            created_at,
            updated_at
        "#,
        user_id,
        role as UserRole,
    )
    .fetch_one(db)
    .await
}

pub async fn update_user_password(
    db: &Db,
    user_id: i64,
    password: &str,
) -> Result<UserRow, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        r#"
        UPDATE iam.users
        SET password = $2, updated_at = NOW()
        WHERE id = $1
        RETURNING
            id,
            uuid,
            tenant_id,
            email,
            password,
            role as "role: crate::models::user::UserRole",
            created_at,
            updated_at
        "#,
        user_id,
        password,
    )
    .fetch_one(db)
    .await
}

pub async fn delete_user(db: &Db, user_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        DELETE FROM iam.users
        WHERE id = $1
        "#,
        user_id
    )
    .execute(db)
    .await?;

    Ok(())
}
