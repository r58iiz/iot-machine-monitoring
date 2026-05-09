use common::mqtt::build_mqtt_options;
use db::queries::metric::insert_metric;
use db::{connection::Db, models::metric::NewMetricRow};
use rumqttc::{AsyncClient, QoS};
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize, Debug)]
struct TelemetryPayload {
    device_id: i64,
    metrics: serde_json::Value,
    timestamp: String,
}

pub async fn start_telemetry_worker(
    pool: Db,
    mqtt_host: &str,
    mqtt_port: u16,
    backend_cert_path: &str,
    backend_key_path: &str,
    ca_cert_path: &str,
) {
    println!(
        "Starting Telemetry Worker, connecting to {}:{}",
        mqtt_host, mqtt_port
    );

    let mqttoptions = build_mqtt_options(
        "backend-telemetry-worker",
        mqtt_host,
        mqtt_port,
        backend_cert_path,
        backend_key_path,
        ca_cert_path,
    )
    .expect("telemetry worker mqtt options");

    let (client, mut eventloop) = AsyncClient::new(mqttoptions, 10);

    // Subscribe to all telemetry and heartbeat topics
    client
        .subscribe("tenant/+/data/+/metrics", QoS::AtLeastOnce)
        .await
        .unwrap();
    client
        .subscribe("tenant/+/data/+/heartbeat", QoS::AtLeastOnce)
        .await
        .unwrap();

    loop {
        match eventloop.poll().await {
            Ok(event) => {
                if let rumqttc::Event::Incoming(rumqttc::Packet::Publish(p)) = event {
                    let topic_parts: Vec<&str> = p.topic.split('/').collect();
                    // Expected: tenant/{tenant_id}/data/{edge_id}/{type}
                    if topic_parts.len() == 5
                        && topic_parts[0] == "tenant"
                        && topic_parts[2] == "data"
                    {
                        let tenant_id: i64 = topic_parts[1].parse().unwrap_or(0);
                        let edge_id: i64 = topic_parts[3].parse().unwrap_or(0);
                        let msg_type = topic_parts[4];

                        if msg_type == "heartbeat" {
                            // Update the edge's last_seen on heartbeat
                            if edge_id > 0 {
                                if let Err(e) =
                                    db::queries::edge::update_edge_last_seen(&pool, edge_id).await
                                {
                                    eprintln!(
                                        "Failed to update edge last_seen for edge {}: {}",
                                        edge_id, e
                                    );
                                }
                            }
                        } else if msg_type == "metrics" {
                            if let Ok(payload) =
                                serde_json::from_slice::<TelemetryPayload>(&p.payload)
                            {
                                let device_id = payload.device_id;

                                // Update edge and device last_seen on telemetry
                                if edge_id > 0 {
                                    if let Err(e) =
                                        db::queries::edge::update_edge_last_seen(&pool, edge_id)
                                            .await
                                    {
                                        eprintln!(
                                            "Failed to update edge last_seen for edge {}: {}",
                                            edge_id, e
                                        );
                                    }
                                }
                                if device_id > 0 {
                                    if let Err(e) =
                                        db::queries::device::update_device_last_seen(
                                            &pool, device_id,
                                        )
                                        .await
                                    {
                                        eprintln!(
                                            "Failed to update device last_seen for device {}: {}",
                                            device_id, e
                                        );
                                    }
                                }

                                let Some(metrics_obj) = payload.metrics.as_object() else {
                                    continue;
                                };
                                for (metric_name, value) in metrics_obj {
                                    if let Some(num_val) = value.as_f64() {
                                        let time = chrono::DateTime::parse_from_rfc3339(
                                            &payload.timestamp,
                                        )
                                        .map(|dt| dt.with_timezone(&chrono::Utc))
                                        .unwrap_or_else(|_| chrono::Utc::now());

                                        let new_metric = NewMetricRow {
                                            time,
                                            tenant_id,
                                            device_id,
                                            metric: metric_name.clone(),
                                            value: num_val,
                                            unit: String::new(),
                                        };

                                        if let Err(e) = insert_metric(&pool, new_metric).await {
                                            eprintln!("Failed to insert metric: {}", e);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Telemetry Worker MQTT Error: {:?}", e);
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}
