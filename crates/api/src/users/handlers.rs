use actix_web::{HttpResponse, delete, patch, web};
use common::error::AppError;
use db::{
    models::user::UserRole,
    queries::user::{delete_user, find_user_by_id, update_user_password, update_user_role},
};
use domain::password::{hash_password, verify_password};

use crate::{
    extractors::auth::AuthUser,
    state::AppState,
    users::dto::{UpdatePasswordRequest, UpdateUserRoleRequest},
};

#[utoipa::path(
    path = "/users/{user_id}/role",
    responses((status = OK))
)]
#[patch("/{user_id}/role")]
pub async fn update_user_role_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<UpdateUserRoleRequest>,
) -> Result<HttpResponse, AppError> {
    if user.role != UserRole::Admin {
        return Ok(HttpResponse::Forbidden().json("Only admins can update user roles"));
    }

    let target_user_id = path.into_inner();

    // Check if target user exists
    let target_user = find_user_by_id(&state.db, target_user_id).await?;
    if target_user.is_none() {
        return Ok(HttpResponse::NotFound().json("User not found"));
    }

    // Prevent changing own role if not admin (but since we check above, it's fine)
    // Actually, admins can change anyone's role, including their own

    // Update role
    let updated_user = update_user_role(&state.db, target_user_id, body.role).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "user_id": updated_user.id,
        "email": updated_user.email,
        "role": updated_user.role,
        "message": "User role updated successfully"
    })))
}

#[utoipa::path(
    path = "/users/{user_id}/password",
    responses((status = OK))
)]
#[patch("/{user_id}/password")]
pub async fn update_password_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<UpdatePasswordRequest>,
) -> Result<HttpResponse, AppError> {
    let target_user_id = path.into_inner();

    // Users can only update their own password, or admins can update anyone's
    if user.user_id != target_user_id && user.role != UserRole::Admin {
        return Ok(HttpResponse::Forbidden().json("You can only update your own password"));
    }

    // Get current user data to verify current password
    let target_user = find_user_by_id(&state.db, target_user_id).await?;
    let target_user = match target_user {
        Some(u) => u,
        None => return Ok(HttpResponse::NotFound().json("User not found")),
    };

    // Verify current password (skip if admin updating someone else's password)
    if user.user_id == target_user_id {
        if !verify_password(&body.current_password, &target_user.password)? {
            return Ok(HttpResponse::Unauthorized().json("Current password is incorrect"));
        }
    }

    // Hash new password
    let hashed_new_password = hash_password(&body.new_password)?;

    // Update password
    let _updated_user =
        update_user_password(&state.db, target_user_id, &hashed_new_password).await?;

    Ok(HttpResponse::Ok().json("Password updated successfully"))
}

#[utoipa::path(
    path = "/users/{user_id}",
    responses((status = OK))
)]
#[delete("/{user_id}")]
pub async fn delete_user_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    if user.role != UserRole::Admin {
        return Ok(HttpResponse::Forbidden().json("Only admins can delete users"));
    }

    let target_user_id = path.into_inner();

    // Check if user exists
    let target_user = find_user_by_id(&state.db, target_user_id).await?;
    if target_user.is_none() {
        return Ok(HttpResponse::NotFound().json("User not found"));
    }

    // Prevent deleting self
    if user.user_id == target_user_id {
        return Ok(HttpResponse::BadRequest().json("Cannot delete your own account"));
    }

    // Delete user
    delete_user(&state.db, target_user_id).await?;

    Ok(HttpResponse::Ok().json("User deleted successfully"))
}
