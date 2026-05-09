use rumqttc::{MqttOptions, TlsConfiguration, Transport};
use std::{fs::File, io::Read, time::Duration};

use crate::error::AppError;

pub fn build_mqtt_options(
    client_id: &str,
    mqtt_host: &str,
    mqtt_port: u16,
    backend_cert_path: &str,
    backend_key_path: &str,
    ca_cert_path: &str,
) -> Result<MqttOptions, AppError> {
    let mut client_cert = vec![];
    File::open(backend_cert_path)?.read_to_end(&mut client_cert)?;

    let mut client_key = vec![];
    File::open(backend_key_path)?.read_to_end(&mut client_key)?;

    let mut ca_cert = vec![];
    File::open(ca_cert_path)?.read_to_end(&mut ca_cert)?;

    let mut mqttoptions = MqttOptions::new(client_id, mqtt_host, mqtt_port);

    mqttoptions.set_keep_alive(Duration::from_secs(20));

    mqttoptions.set_transport(Transport::tls_with_config(TlsConfiguration::Simple {
        ca: ca_cert,
        alpn: None,
        client_auth: Some((client_cert, client_key)),
    }));

    Ok(mqttoptions)
}
