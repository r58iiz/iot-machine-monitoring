use db::models::user::UserRole;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub tenant: String,
    pub password: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SignupRequest {
    pub email: String,
    pub tenant: String,
    pub password: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateUserRequest {
    pub email: String,
    pub tenant: String,
    pub password: String,
    pub role: Option<UserRole>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LoginResponse {
    pub user_id: i64,
    pub tenant_id: i64,
    pub email: String,
    pub role: UserRole,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SignupResponse {}
