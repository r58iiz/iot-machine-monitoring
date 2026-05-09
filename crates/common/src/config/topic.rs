#[derive(Debug, Clone)]
pub struct TopicConfig {
    pub tenant_id: String,
}

impl TopicConfig {
    pub fn metrics(&self, device_id: &str) -> String {
        format!("tenant/{}/data/{}/metrics", self.tenant_id, device_id)
    }

    pub fn events(&self, device_id: &str) -> String {
        format!("tenant/{}/data/{}/events", self.tenant_id, device_id)
    }

    pub fn edge_config(&self, edge_id: &str) -> String {
        format!("tenant/{}/control/edge/{}/config", self.tenant_id, edge_id)
    }

    pub fn edge_config_ack(&self, edge_id: &str) -> String {
        format!(
            "tenant/{}/control/edge/{}/config_ack",
            self.tenant_id, edge_id
        )
    }

    pub fn edge_status(&self, edge_id: &str) -> String {
        format!("tenant/{}/system/edge/{}/status", self.tenant_id, edge_id)
    }
}
