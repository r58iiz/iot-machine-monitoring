// Think about this
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub status: EdgeStatus,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EdgeStatus {
    Bootstrapping,
    Active,
    Offline,
    Error,
    Revoked,
}
