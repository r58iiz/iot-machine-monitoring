use rand::random_range;

use crate::{
    connection::Db,
    models::onboarding_pin::{NewOnboardingPinRow, OnboardingPinRow},
};

pub async fn find_active_onboarding_pin_by_code(
    db: &Db,
    pin_code: &str,
) -> Result<Option<OnboardingPinRow>, sqlx::Error> {
    sqlx::query_as!(
        OnboardingPinRow,
        r#"
        SELECT
            id,
            tenant_id,
            user_id,
            pin_code,
            used_at,
            created_at,
            expires_at
        FROM ops.device_onboarding_pins
        WHERE pin_code = $1
          AND used_at IS NULL
          AND expires_at > NOW()
        "#,
        pin_code
    )
    .fetch_optional(db)
    .await
}

pub async fn create_or_refresh_onboarding_pin(
    db: &Db,
    new_pin: NewOnboardingPinRow,
) -> Result<OnboardingPinRow, sqlx::Error> {
    sqlx::query_as!(
        OnboardingPinRow,
        r#"
        INSERT INTO ops.device_onboarding_pins (
            tenant_id,
            user_id,
            pin_code,
            expires_at,
            used_at
        )
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (tenant_id, user_id) DO UPDATE
        SET pin_code = EXCLUDED.pin_code,
            expires_at = EXCLUDED.expires_at,
            used_at = EXCLUDED.used_at
        RETURNING
            id,
            tenant_id,
            user_id,
            pin_code,
            used_at,
            created_at,
            expires_at
        "#,
        new_pin.tenant_id,
        new_pin.user_id,
        new_pin.pin_code,
        new_pin.expires_at,
        new_pin.used_at,
    )
    .fetch_one(db)
    .await
}

pub async fn mark_onboarding_pin_used(db: &Db, pin_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        UPDATE ops.device_onboarding_pins
        SET used_at = NOW()
        WHERE id = $1
        "#,
        pin_id
    )
    .execute(db)
    .await?;

    Ok(())
}

pub fn generate_pin_code() -> String {
    random_range(100000..=999999).to_string()
}
