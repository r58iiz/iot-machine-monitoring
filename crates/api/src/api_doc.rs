use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::auth::handlers::login,
        crate::auth::handlers::logout,
        crate::auth::handlers::register,
        crate::auth::handlers::me,
        crate::auth::handlers::create_user_handler,
        crate::users::handlers::update_user_role_handler,
        crate::users::handlers::update_password_handler,
        crate::users::handlers::delete_user_handler,
        crate::edges::handlers::get_edges,
        crate::edges::handlers::get_edge,
        crate::edges::handlers::create_edge_handler,
        crate::edges::handlers::update_edge_status_handler,
        crate::edges::handlers::delete_edge_handler,
        crate::edges::handlers::get_edge_config,
        crate::edges::handlers::create_edge_config_handler,
        crate::edges::handlers::update_edge_config_handler,
        crate::edges::handlers::create_onboarding_pin_handler,
        crate::edges::handlers::claim_edge_handler,
        crate::devices::handlers::get_devices_by_edge,
        crate::devices::handlers::create_device_handler,
        crate::devices::handlers::delete_device_handler,
        crate::devices::handlers::get_device_config,
        crate::devices::handlers::create_device_config_handler
    ),
    components(
        schemas(
            crate::auth::dto::LoginRequest,
            crate::auth::dto::LoginResponse,
            crate::auth::dto::SignupRequest,
            crate::auth::dto::SignupResponse,
            crate::auth::dto::CreateUserRequest,
            crate::users::dto::UpdateUserRoleRequest,
            crate::users::dto::UpdatePasswordRequest,
            crate::edges::dto::CreateEdgeRequest,
            crate::edges::dto::EdgeResponse,
            crate::edges::dto::UpdateEdgeStatusRequest,
            crate::edges::dto::CreateEdgeConfigRequest,
            crate::edges::dto::EdgeConfigResponse,
            crate::edges::dto::CreateOnboardingPinRequest,
            crate::edges::dto::OnboardingPinResponse,
            crate::edges::dto::ClaimEdgeRequest,
            crate::edges::dto::ClaimEdgeResponse,
            crate::devices::dto::CreateDeviceRequest,
            crate::devices::dto::DeviceResponse,
            crate::devices::dto::CreateDeviceConfigRequest,
            crate::devices::dto::DeviceConfigResponse
        )
    ),
    tags(
        (name = "auth", description = "Authentication"),
        (name = "users", description = "User management"),
        (name = "edges", description = "Edge device management"),
        (name = "devices", description = "Device management")
    )
)]
pub struct ApiDoc;
