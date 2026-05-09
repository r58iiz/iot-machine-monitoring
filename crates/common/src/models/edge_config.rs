// Think about this
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeRuntimeConfig {
    pub version: u64,
    pub inputs: Vec<InputConfig>,
    pub processors: Vec<ProcessorConfig>,
    pub outputs: Vec<OutputConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputConfig {
    Modbus { address: String, port: u16 },
    OpcUa { endpoint: String },
    Simulator { interval_ms: u64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ProcessorConfig {
    Filter {
        field: String,
        operator: String,
        value: serde_json::Value,
    },
    Transform {
        field: String,
        operation: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum OutputConfig {
    Mqtt,
    LocalBuffer,
}
