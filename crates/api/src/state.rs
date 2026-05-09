use std::sync::Arc;

use db::connection::Db;
use rumqttc::AsyncClient;

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub mqtt_client: AsyncClient,
    // pub mqtt: Arc<MqttClient>,
}
