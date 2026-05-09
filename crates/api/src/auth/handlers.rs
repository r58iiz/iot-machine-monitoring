use actix_identity::Identity;
use actix_web::{HttpMessage, HttpRequest, HttpResponse, get, post, web};
use common::error::AppError;
use db::{
    models::{
        tenant::NewTenantRow,
        user::{NewUserRow, UserRole},
    },
    queries::{
        tenant::{create_tenant, find_tenant_by_tenantslug},
        user::{create_user, find_user_by_tenant_and_email},
    },
};
use domain::password::{hash_password, verify_password};

use crate::{
    auth::dto::{CreateUserRequest, LoginRequest, LoginResponse, SignupRequest},
    extractors::auth::AuthUser,
    state::AppState,
};

#[utoipa::path(
    path = "/auth/login",
    responses((status = OK))
)]
#[post("/login")]
pub async fn login(
    req: HttpRequest,
    state: web::Data<AppState>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let user = find_user_by_tenant_and_email(&state.db, &body.tenant, &body.email).await?;

    match user {
        Some(user) => match verify_password(&body.password, &user.password) {
            Ok(true) => {
                let session = AuthUser {
                    user_id: user.id,
                    tenant_id: user.tenant_id,
                    email: user.email.clone(),
                    role: user.role,
                };

                Identity::login(&req.extensions(), serde_json::to_string(&session)?)?;

                Ok(HttpResponse::Ok().json(LoginResponse {
                    user_id: user.id,
                    tenant_id: user.tenant_id,
                    email: user.email,
                    role: user.role,
                }))
            }

            _ => Ok(HttpResponse::Unauthorized().finish()),
        },

        None => Ok(HttpResponse::Unauthorized().finish()),
    }
}

#[utoipa::path(
    path = "/auth/logout",
    responses((status = OK))
)]
#[post("/logout")]
pub async fn logout(identity: Identity) -> Result<HttpResponse, AppError> {
    identity.logout();

    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    path = "/auth/register",
    responses((status = OK))
)]
#[post("/register")]
pub async fn register(
    state: web::Data<AppState>,
    body: web::Json<SignupRequest>,
) -> Result<HttpResponse, AppError> {
    // Check if tenant already exists
    if find_tenant_by_tenantslug(&state.db, &body.tenant)
        .await?
        .is_some()
    {
        return Ok(HttpResponse::Conflict().json("Tenant already exists"));
    }

    // Create new tenant
    let new_tenant = NewTenantRow {
        name: body.tenant.clone(),
        slug: body.tenant.clone(),
    };
    let tenant = create_tenant(&state.db, new_tenant).await?;

    // Hash password
    let hashed_password = hash_password(&body.password)?;

    // Create admin user
    let new_user = NewUserRow {
        tenant_id: tenant.id,
        email: body.email.clone(),
        password: hashed_password,
        role: UserRole::Admin,
    };
    let _user = create_user(&state.db, new_user).await?;

    Ok(HttpResponse::Created().json("Registration successful"))
}

#[utoipa::path(
    path = "/auth/createUser",
    responses((status = OK))
)]
#[post("/createUser")]
pub async fn create_user_handler(
    user: AuthUser,
    state: web::Data<AppState>,
    body: web::Json<CreateUserRequest>,
) -> Result<HttpResponse, AppError> {
    if user.role != UserRole::Admin {
        return Ok(HttpResponse::Unauthorized().finish());
    }

    // Check if tenant exists
    let tenant = find_tenant_by_tenantslug(&state.db, &body.tenant).await?;
    let tenant = match tenant {
        Some(t) => t,
        None => return Ok(HttpResponse::NotFound().json("Tenant not found")),
    };

    // Check if user already exists
    if find_user_by_tenant_and_email(&state.db, &body.tenant, &body.email)
        .await?
        .is_some()
    {
        return Ok(HttpResponse::Conflict().json("User already exists"));
    }

    // Hash password
    let hashed_password = hash_password(&body.password)?;

    // Create user with specified role (default: Viewer)
    let new_user = NewUserRow {
        tenant_id: tenant.id,
        email: body.email.clone(),
        password: hashed_password,
        role: body.role.unwrap_or(UserRole::Viewer),
    };
    let _created_user = create_user(&state.db, new_user).await?;

    Ok(HttpResponse::Created().json("User created successfully"))
}

#[utoipa::path(
    path = "/auth/me",
    responses((status = OK))
)]
#[get("/me")]
pub async fn me(user: AuthUser) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(user))
}
