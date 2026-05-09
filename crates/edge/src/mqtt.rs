use anyhow::Context;
use rumqttc::{AsyncClient, MqttOptions, QoS, TlsConfiguration, Transport};
use rustls::ClientConfig;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Arc;
use tokio::task::JoinHandle;
use tokio::time::Duration;
use url::Url;

use crate::config::{EdgeConfig, get_config_dir};
use crate::modbus;

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct DeviceConfigPayload {
    pub device_id: i64,
    pub protocol: String,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub register_address: i32,
    pub register_type: String,
    pub metric: String,
    pub sampling_interval_sec: u64,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct EdgeConfigPayload {
    pub devices: Vec<DeviceConfigPayload>,
}

fn saved_config_path() -> anyhow::Result<std::path::PathBuf> {
    let config_dir = get_config_dir()?;
    Ok(config_dir.join("edge_control_config.json"))
}

fn save_edge_control_config(cfg: &EdgeConfigPayload) -> anyhow::Result<()> {
    let path = saved_config_path()?;
    let json = serde_json::to_string_pretty(cfg)?;
    std::fs::write(path, json)?;
    Ok(())
}

fn load_saved_edge_control_config() -> anyhow::Result<EdgeConfigPayload> {
    let path = saved_config_path()?;
    if !path.exists() {
        return Err(anyhow::anyhow!("No saved edge config"));
    }
    let json = std::fs::read_to_string(path)?;
    let cfg: EdgeConfigPayload = serde_json::from_str(&json)?;
    Ok(cfg)
}

fn load_certs() -> anyhow::Result<(
    Vec<CertificateDer<'static>>,
    PrivateKeyDer<'static>,
    Vec<CertificateDer<'static>>,
)> {
    let config_dir = get_config_dir()?;
    let certs_dir = config_dir.join("certs");

    let ca_cert_pem = fs::read_to_string(certs_dir.join("ca.crt"))?;
    let edge_cert_pem = fs::read_to_string(certs_dir.join("edge.crt"))?;
    let private_key_pem = fs::read_to_string(certs_dir.join("private.key"))?;

    let mut ca_reader = std::io::BufReader::new(ca_cert_pem.as_bytes());
    let ca_certs: Vec<CertificateDer> =
        rustls_pemfile::certs(&mut ca_reader).collect::<Result<Vec<_>, _>>()?;

    let mut edge_reader = std::io::BufReader::new(edge_cert_pem.as_bytes());
    let edge_certs: Vec<CertificateDer> =
        rustls_pemfile::certs(&mut edge_reader).collect::<Result<Vec<_>, _>>()?;

    let mut key_reader = std::io::BufReader::new(private_key_pem.as_bytes());
    let private_key = rustls_pemfile::private_key(&mut key_reader)?
        .ok_or_else(|| anyhow::anyhow!("No private key found"))?;

    Ok((ca_certs, private_key, edge_certs))
}

pub async fn run_mqtt_loop(config: &EdgeConfig) -> anyhow::Result<()> {
    println!("Initializing MQTT connection to {}...", config.broker_url);

    let (ca_certs, private_key, edge_certs) =
        load_certs().context("Failed to load certificates")?;

    let mut root_store = rustls::RootCertStore::empty();
    for cert in ca_certs {
        root_store.add(cert)?;
    }

    let client_config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_client_auth_cert(edge_certs, private_key)?;

    let client_id = format!("edge:{}:{}", config.tenant_id, config.edge_id);
    // Parse broker URL to extract host and port
    let parsed = Url::parse(&config.broker_url).context("Invalid broker_url in config")?;
    let host = parsed
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("Broker URL missing host"))?
        .to_string();
    let port = parsed.port_or_known_default().unwrap_or(8883);

    let mut mqttoptions = MqttOptions::new(&client_id, host, port);

    mqttoptions.set_keep_alive(Duration::from_secs(20));
    mqttoptions.set_credentials(&client_id, "");

    mqttoptions.set_transport(Transport::Tls(TlsConfiguration::Rustls(Arc::new(
        client_config,
    ))));

    let (client, mut eventloop) = AsyncClient::new(mqttoptions, 10);

    let config_topic = format!(
        "tenant/{}/control/edge/{}/config",
        config.tenant_id, config.edge_id
    );
    let command_topic = format!(
        "tenant/{}/control/edge/{}/command",
        config.tenant_id, config.edge_id
    );

    client.subscribe(&config_topic, QoS::AtLeastOnce).await?;
    client.subscribe(&command_topic, QoS::AtLeastOnce).await?;

    println!("Connected and subscribed to control topics.");

    // Spawn heartbeat task – publishes every 30 s so the backend can track last_seen
    let heartbeat_client = client.clone();
    let heartbeat_topic = format!(
        "tenant/{}/data/{}/heartbeat",
        config.tenant_id, config.edge_id
    );
    tokio::spawn(async move {
        loop {
            let payload = serde_json::json!({ "ts": chrono::Utc::now().to_rfc3339() })
                .to_string()
                .into_bytes();
            if let Err(e) = heartbeat_client
                .publish(&heartbeat_topic, QoS::AtMostOnce, false, payload)
                .await
            {
                eprintln!("Heartbeat publish error: {}", e);
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        }
    });

    let mut active_tasks: Vec<JoinHandle<()>> = Vec::new();

    // If we have a saved control config on disk, load and start tasks
    if let Ok(saved) = load_saved_edge_control_config() {
        println!(
            "Loaded saved edge control config ({} devices)",
            saved.devices.len()
        );
        for dev_config in saved.devices {
            if dev_config.protocol == "modbus-tcp" {
                let c = client.clone();
                let tenant_id = config.tenant_id;
                let handle = tokio::spawn(async move {
                    modbus::start_modbus_collection_task(dev_config, c, tenant_id).await;
                });
                active_tasks.push(handle);
            }
        }
        println!("Spawned {} tasks from saved config.", active_tasks.len());
    }

    loop {
        match eventloop.poll().await {
            Ok(event) => {
                if let rumqttc::Event::Incoming(rumqttc::Packet::Publish(p)) = event {
                    if p.topic == config_topic {
                        println!("Received new configuration payload...");
                        match serde_json::from_slice::<EdgeConfigPayload>(&p.payload) {
                            Ok(payload) => {
                                // Stop existing tasks
                                for task in active_tasks.drain(..) {
                                    task.abort();
                                }
                                // Save payload for restart persistence
                                if let Err(e) = save_edge_control_config(&payload) {
                                    eprintln!("Failed to save edge control config: {}", e);
                                }

                                // Start new tasks
                                for dev_config in payload.devices {
                                    if dev_config.protocol == "modbus-tcp" {
                                        let c = client.clone();
                                        let tenant_id = config.tenant_id;
                                        let handle = tokio::spawn(async move {
                                            modbus::start_modbus_collection_task(
                                                dev_config, c, tenant_id,
                                            )
                                            .await;
                                        });
                                        active_tasks.push(handle);
                                    }
                                }
                                println!("Spawned {} modbus collection tasks.", active_tasks.len());
                            }
                            Err(e) => {
                                eprintln!("Failed to parse config payload: {}", e);
                            }
                        }
                    } else {
                        println!("Received message on topic {}: {:?}", p.topic, p.payload);
                    }
                }
            }
            Err(e) => {
                println!("MQTT Error: {:?}", e);
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}
