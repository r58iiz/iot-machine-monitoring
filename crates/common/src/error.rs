use std::fmt;
use std::sync::Arc;

use actix_web::http::StatusCode;
use actix_web::web::Json;
use actix_web::{HttpResponse, ResponseError};
use serde_json::json;

// ---

#[derive(Debug, Clone)]
pub enum AppError {
    Auth(AuthError),
    Transport(TransportError),
    Io(String),
    Device(DeviceError),
    Data(DataError),
    Logic(LogicError),
    Edge(EdgeError),
    Internal(Arc<dyn std::error::Error + Send + Sync>),
    StringErr(String), // Fallback
}

#[derive(Debug, Clone)]
pub enum AuthError {
    Unauthorized(String),
    Forbidden { reason: String },
    TokenExpired,
}

#[derive(Debug, Clone)]
pub enum TransportError {
    MqttError {
        topic: Option<String>,
        message: String,
    },
    BrokerUnavailable,
    TlsError(String),
}

#[derive(Debug, Clone)]
pub enum DeviceError {
    InvalidCsr(String),
    CertInvalid { edge_id: String, reason: String },
    InvalidPin,
    EdgeNotFound { edge_id: String },
}

#[derive(Debug, Clone)]
pub enum DataError {
    NotFound {
        resource: &'static str,
        id: String,
    },
    Conflict {
        resource: &'static str,
        detail: String,
    },
    DatabaseError(String),
    SerializationError(String),
}

#[derive(Debug, Clone)]
pub enum LogicError {
    ValidationError { field: String, message: String },
    InvalidConfig(String),
    RuleError(String),
    MlError(String),
}

#[derive(Debug, Clone)]
pub enum EdgeError {
    SensorReadError { device_id: String, message: String },
    ConfigApplyError { device_id: String, message: String },
}

// ---

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auth(AuthError::Unauthorized(msg)) => write!(f, "unauthorized: {msg}"),
            Self::Auth(AuthError::Forbidden { reason }) => write!(f, "forbidden: {reason}"),
            Self::Auth(AuthError::TokenExpired) => write!(f, "token has expired"),

            Self::Io(msg) => write!(f, "io error: {msg}"),

            Self::Transport(TransportError::MqttError { topic, message }) => match topic {
                Some(t) => write!(f, "MQTT error on topic {t}: {message}"),
                None => write!(f, "MQTT error: {message}"),
            },
            Self::Transport(TransportError::BrokerUnavailable) => {
                write!(f, "message broker is unavailable")
            }
            Self::Transport(TransportError::TlsError(msg)) => write!(f, "TLS error: {msg}"),

            Self::Device(DeviceError::InvalidCsr(msg)) => write!(f, "invalid CSR: {msg}"),
            Self::Device(DeviceError::CertInvalid { edge_id, reason }) => {
                write!(f, "certificate invalid for edge {edge_id}: {reason}")
            }
            Self::Device(DeviceError::InvalidPin) => write!(f, "invalid or expired PIN"),
            Self::Device(DeviceError::EdgeNotFound { edge_id }) => {
                write!(f, "edge not found: {edge_id}")
            }

            Self::Data(DataError::NotFound { resource, id }) => {
                write!(f, "{resource} not found: {id}")
            }
            Self::Data(DataError::Conflict { resource, detail }) => {
                write!(f, "{resource} conflict: {detail}")
            }
            Self::Data(DataError::DatabaseError(msg)) => write!(f, "database error: {msg}"),
            Self::Data(DataError::SerializationError(msg)) => {
                write!(f, "serialization error: {msg}")
            }

            Self::Logic(LogicError::ValidationError { field, message }) => {
                write!(f, "validation failed for '{field}': {message}")
            }
            Self::Logic(LogicError::InvalidConfig(msg)) => {
                write!(f, "invalid configuration: {msg}")
            }
            Self::Logic(LogicError::RuleError(msg)) => write!(f, "rule error: {msg}"),
            Self::Logic(LogicError::MlError(msg)) => write!(f, "ML service error: {msg}"),

            Self::Internal(e) => write!(f, "internal error: {e}"),

            Self::StringErr(e) => write!(f, "internal error (string): {e}"),

            Self::Edge(EdgeError::SensorReadError { device_id, message }) => {
                write!(f, "sensor read failed for device {device_id}: {message}")
            }
            Self::Edge(EdgeError::ConfigApplyError { device_id, message }) => {
                write!(f, "config apply failed for device {device_id}: {message}")
            }
        }
    }
}

// ---

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Internal(e) => Some(e.as_ref()),
            _ => None,
        }
    }
}

// ---

impl AppError {
    pub fn internal(e: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::Internal(Arc::new(e))
    }

    pub fn is_server_fault(&self) -> bool {
        matches!(
            self,
            Self::Data(DataError::DatabaseError(_))
                | Self::Logic(LogicError::MlError(_))
                | Self::Transport(TransportError::BrokerUnavailable)
                | Self::Internal(_)
        )
    }

    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            Self::Auth(AuthError::Unauthorized(_))
                | Self::Auth(AuthError::Forbidden { reason: _ })
                | Self::Auth(AuthError::TokenExpired)
                | Self::Device(DeviceError::InvalidCsr(_))
                | Self::Device(DeviceError::InvalidPin)
                | Self::Data(DataError::NotFound { resource: _, id: _ })
                | Self::Data(DataError::Conflict {
                    resource: _,
                    detail: _
                })
                | Self::Logic(LogicError::ValidationError {
                    field: _,
                    message: _
                })
                | Self::Logic(LogicError::InvalidConfig(_))
        )
    }
}

// ---

impl From<AuthError> for AppError {
    fn from(e: AuthError) -> Self {
        Self::Auth(e)
    }
}
impl From<TransportError> for AppError {
    fn from(e: TransportError) -> Self {
        Self::Transport(e)
    }
}
impl From<DeviceError> for AppError {
    fn from(e: DeviceError) -> Self {
        Self::Device(e)
    }
}
impl From<DataError> for AppError {
    fn from(e: DataError) -> Self {
        Self::Data(e)
    }
}
impl From<LogicError> for AppError {
    fn from(e: LogicError) -> Self {
        Self::Logic(e)
    }
}

impl From<EdgeError> for AppError {
    fn from(e: EdgeError) -> Self {
        Self::Edge(e)
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::Data(DataError::SerializationError(e.to_string()))
    }
}

// Move to `crates/backend/src/db.rs`?
impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        Self::Data(DataError::DatabaseError(e.to_string()))
    }
}

// Move to `crates/edge/src/transport.rs`?
impl From<rumqttc::Error> for AppError {
    fn from(e: rumqttc::Error) -> Self {
        Self::Transport(TransportError::MqttError {
            topic: None,
            message: e.to_string(),
        })
    }
}

// Move to `crates/domain/src/password.rs`?
impl From<argon2::password_hash::Error> for AppError {
    fn from(e: argon2::password_hash::Error) -> Self {
        Self::StringErr(e.to_string())
    }
}

impl From<actix_identity::error::LoginError> for AppError {
    fn from(e: actix_identity::error::LoginError) -> Self {
        Self::Auth(AuthError::Unauthorized(e.to_string()))
    }
}

impl From<actix_identity::error::GetIdentityError> for AppError {
    fn from(_e: actix_identity::error::GetIdentityError) -> Self {
        Self::Auth(AuthError::TokenExpired)
    }
}

// Move to `crates/api/...`?
impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            AppError::Auth(e) => match e {
                AuthError::Unauthorized(_) | AuthError::TokenExpired => StatusCode::UNAUTHORIZED,
                AuthError::Forbidden { reason: _ } => StatusCode::FORBIDDEN,
            },
            AppError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Transport(_) => StatusCode::BAD_GATEWAY,
            AppError::Device(e) => match e {
                DeviceError::InvalidCsr(_) | DeviceError::InvalidPin => StatusCode::BAD_REQUEST,
                DeviceError::CertInvalid {
                    edge_id: _,
                    reason: _,
                } => StatusCode::UNAUTHORIZED,
                DeviceError::EdgeNotFound { edge_id: _ } => StatusCode::NOT_FOUND,
            },
            AppError::Data(e) => match e {
                DataError::NotFound { resource: _, id: _ } => StatusCode::NOT_FOUND,
                DataError::Conflict {
                    resource: _,
                    detail: _,
                } => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            AppError::Logic(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::Edge(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::StringErr(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let user_message = if self.is_client_error() {
            self.to_string()
        } else {
            "an internal error occurred".to_string()
        };
        dbg!(self.to_string());
        let body = Json(json!({
            "error": user_message,
        }));

        HttpResponse::build(self.status_code()).json(body)
    }
}
