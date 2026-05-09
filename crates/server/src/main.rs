use actix_identity::IdentityMiddleware;
use actix_session::{SessionMiddleware, storage::CookieSessionStore};
use actix_web::{App, HttpServer, cookie::Key, web};
use api::{
    api_doc,
    auth::{self},
    devices, edges,
    state::AppState,
    users,
};
use common::mqtt::build_mqtt_options;
use db::connection::{create_pool, run_migrations};
use rumqttc::{AsyncClient, MqttOptions, TlsConfiguration, Transport};
use std::{fs::File, io::Read, str::FromStr, time::Duration};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use workers::{presence::start_presence_worker, telemetry::start_telemetry_worker};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let secret_key = Key::generate();

    let database_url = build_database_url();

    let pool = create_pool(&database_url)
        .await
        .expect("Failed to connect to database");

    run_migrations(&pool)
        .await
        .expect("Failed to run database migrations");
    let worker_pool = pool.clone();

    let mqtt_host: String = env_or_default("MQTT_BROKER_HOST", "127.0.0.1".to_string());
    let mqtt_port: u16 = env_or_default("MQTT_BROKER_PORT", 8883);
    let backend_key_path: String =
        env_or_default("BACKEND_KEY_PATH", "./certs/backend.key".to_string());
    let backend_cert_path: String =
        env_or_default("BACKEND_CERT_PATH", "./certs/backend.crt".to_string());
    let ca_cert_path: String = env_or_default("CA_CERT_PATH", "./certs/ca.crt".to_string());

    let mqttoptions = build_mqtt_options(
        "backend-api-publisher",
        &mqtt_host,
        mqtt_port,
        &backend_cert_path,
        &backend_key_path,
        &ca_cert_path,
    )
    .expect("backend mqtt publisher mqtt options");

    let (mqtt_client, mut eventloop) = AsyncClient::new(mqttoptions, 10);
    tokio::spawn(async move {
        loop {
            let _ = eventloop.poll().await;
        }
    });

    tokio::spawn(async move {
        start_telemetry_worker(
            worker_pool,
            &mqtt_host,
            mqtt_port,
            &backend_cert_path,
            &backend_key_path,
            &ca_cert_path,
        )
        .await;
    });

    // Mark edges as Offline (status=2) when not seen for 120 s
    let presence_pool = pool.clone();
    tokio::spawn(async move {
        start_presence_worker(presence_pool, 120).await;
    });

    let app_state = AppState {
        db: pool,
        mqtt_client,
    };

    let server_host: String = env_or_default("SERVER_HOST", "0.0.0.0".to_string());
    let server_port: u16 = env_or_default("SERVER_PORT", 8080);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(IdentityMiddleware::default())
            .wrap(SessionMiddleware::new(
                CookieSessionStore::default(),
                secret_key.clone(),
            ))
            .configure(auth::routes::config)
            .configure(users::routes::config)
            .configure(devices::routes::configure)
            .configure(edges::routes::config)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", api_doc::ApiDoc::openapi()),
            )
    })
    .bind((server_host, server_port))?
    .run()
    .await
}

fn build_database_url() -> String {
    let user: String = env_or_default("POSTGRES_USER", "postgres".to_string());
    let host: String = env_or_default("POSTGRES_HOST", "127.0.0.1".to_string());
    let port: u16 = env_or_default("POSTGRES_PORT", 5432);
    let db: String = env_or_default("POSTGRES_DB", "db".to_string());
    let password = get_postgres_password();

    format!("postgres://{}:{}@{}:{}/{}", user, password, host, port, db)
}

fn env_or_default<T>(key: &str, default: T) -> T
where
    T: FromStr + Clone,
{
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse::<T>().ok())
        .unwrap_or(default)
}

fn get_postgres_password() -> String {
    if let Ok(password) = std::env::var("POSTGRES_PASSWORD")
        && !password.trim().is_empty()
    {
        return password;
    }

    if let Ok(path) = std::env::var("POSTGRES_PASSWORD_FILE") {
        let password = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("Failed to read POSTGRES_PASSWORD_FILE '{}': {}", path, e));

        let password = password.trim().to_string();

        if !password.is_empty() {
            return password;
        }

        panic!("POSTGRES_PASSWORD_FILE '{}' is empty", path);
    }

    panic!("Missing database password: set POSTGRES_PASSWORD or POSTGRES_PASSWORD_FILE");
}
