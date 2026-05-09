mod config;
mod modbus;
mod mqtt;
mod onboarding;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "edge-agent")]
#[command(about = "IoT Edge Agent", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Onboard the edge device to a tenant
    Onboard {
        #[arg(long)]
        backend_url: String,
        #[arg(long)]
        pin: String,
        #[arg(long)]
        name: String,
    },
    /// Run the edge agent
    Run,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::Onboard {
            backend_url,
            pin,
            name,
        } => {
            onboarding::onboard(backend_url, pin, name).await?;
        }
        Commands::Run => {
            let config = match config::load_config() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!(
                        "Failed to load config. Please run 'onboard' first. Error: {}",
                        e
                    );
                    std::process::exit(1);
                }
            };

            println!("Starting edge agent for edge {}", config.edge_id);
            mqtt::run_mqtt_loop(&config).await?;
        }
    }

    Ok(())
}
