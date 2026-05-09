use rumqttc::{AsyncClient, QoS};
use std::time::Duration;
use tokio::time::sleep;
use tokio_modbus::prelude::*;

use crate::mqtt::DeviceConfigPayload;

pub async fn start_modbus_collection_task(
    device_config: DeviceConfigPayload,
    mqtt_client: AsyncClient,
    tenant_id: i64,
) {
    let host = device_config
        .host
        .clone()
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let port = device_config.port.unwrap_or(5020);

    let socket_addr = format!("{}:{}", host, port);
    println!(
        "Starting Modbus task for device {} at {}",
        device_config.device_id, socket_addr
    );

    let addr: std::net::SocketAddr = match socket_addr.parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Invalid modbus address {}: {}", socket_addr, e);
            return;
        }
    };

    loop {
        match tcp::connect(addr).await {
            Ok(mut ctx) => {
                println!("Connected to Modbus TCP server at {}", addr);

                let mut error_count = 0;
                loop {
                    // Decide what to read based on register_type
                    let read_result = if device_config.register_type == "input" {
                        ctx.read_input_registers(device_config.register_address as u16, 1)
                            .await
                    } else {
                        ctx.read_holding_registers(device_config.register_address as u16, 1)
                            .await
                    };

                    match read_result {
                        Ok(Ok(data)) => {
                            error_count = 0;
                            if let Some(val) = data.first() {
                                let payload = serde_json::json!({
                                    "device_id": device_config.device_id,
                                    "metrics": {
                                        &device_config.metric: val
                                    },
                                    "timestamp": chrono::Utc::now().to_rfc3339()
                                });

                                let topic = format!(
                                    "tenant/{}/data/{}/metrics",
                                    tenant_id, device_config.device_id
                                );
                                if let Err(e) = mqtt_client
                                    .publish(
                                        &topic,
                                        QoS::AtLeastOnce,
                                        false,
                                        payload.to_string().into_bytes(),
                                    )
                                    .await
                                {
                                    eprintln!(
                                        "Failed to publish metric for device {}: {}",
                                        device_config.device_id, e
                                    );
                                } else {
                                    println!(
                                        "Published metric {}={} to {}",
                                        device_config.metric, val, topic
                                    );
                                }
                            }
                        }
                        Ok(Err(e)) => {
                            eprintln!(
                                "Failed to read modbus register for device {}: {}",
                                device_config.device_id, e
                            );
                            error_count += 1;
                            if error_count > 5 {
                                eprintln!("Too many modbus errors. Reconnecting...");
                                break;
                            }
                        }
                        Err(e) => {
                            eprintln!(
                                "Failed to read modbus register for device {}: {}",
                                device_config.device_id, e
                            );
                            error_count += 1;
                            if error_count > 5 {
                                eprintln!("Too many modbus errors. Reconnecting...");
                                break;
                            }
                        }
                    }

                    sleep(Duration::from_secs(device_config.sampling_interval_sec)).await;
                }
            }
            Err(e) => {
                eprintln!("Failed to connect to Modbus TCP server at {}: {}", addr, e);
                sleep(Duration::from_secs(5)).await;
            }
        }
    }
}
