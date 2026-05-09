use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct EdgeConfig {
    pub tenant_id: i64,
    pub edge_id: i64,
    pub broker_url: String,
}

pub fn get_config_dir() -> anyhow::Result<PathBuf> {
    let proj_dirs = ProjectDirs::from("com", "iot", "edge-agent")
        .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;

    let config_dir = proj_dirs.config_dir().to_path_buf();
    if !config_dir.exists() {
        std::fs::create_dir_all(&config_dir)?;
    }
    Ok(config_dir)
}

pub fn save_config(config: &EdgeConfig) -> anyhow::Result<()> {
    let config_dir = get_config_dir()?;
    let config_path = config_dir.join("config.json");

    let json = serde_json::to_string_pretty(config)?;
    std::fs::write(config_path, json)?;
    Ok(())
}

pub fn load_config() -> anyhow::Result<EdgeConfig> {
    let config_dir = get_config_dir()?;
    let config_path = config_dir.join("config.json");

    if !config_path.exists() {
        return Err(anyhow::anyhow!(
            "Config file not found at {:?}",
            config_path
        ));
    }

    let json = std::fs::read_to_string(config_path)?;
    let config: EdgeConfig = serde_json::from_str(&json)?;
    Ok(config)
}
