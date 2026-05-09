use serde::{Deserialize, Serialize};

use crate::error::{AppError, LogicError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub env: Environment,
    pub mqtt: MqttConfig,
    pub tls: TlsConfig,
    pub auth: AuthConfig,
    pub backend: BackendConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Environment {
    Local,
    Dev,
    Staging,
    Prod,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttConfig {
    pub broker_url: String,
    pub client_id: String,
    pub clean_session: bool,
    pub keep_alive_secs: u16,

    pub qos_data: u8,
    pub qos_control: u8,
    pub qos_system: u8,

    pub reconnect_interval_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsConfig {
    pub ca_cert_path: String,
    pub cert_path: String,
    pub key_path: String,

    pub verify_peer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiry_secs: u64,
    pub enable_mtls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendConfig {
    pub http_port: u16,
    pub ws_port: u16,

    pub db_url: String,
    pub timeseries_url: String,

    pub enable_ml: bool,
}

impl AppConfig {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.mqtt.broker_url.is_empty() {
            return Err(AppError::Logic(LogicError::InvalidConfig(
                "broker_url".to_owned(),
            )));
        }

        if self.mqtt.qos_data > 2 {
            return Err(AppError::Logic(LogicError::InvalidConfig(
                "qos_data".to_owned(),
            )));
        }

        Ok(())
    }
}
