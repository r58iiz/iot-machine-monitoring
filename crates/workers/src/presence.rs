use db::{connection::Db, queries::edge::mark_stale_edges_offline};
use std::time::Duration;

/// Runs every 60 seconds and marks edges that haven't sent a heartbeat
/// within `offline_after_seconds` as Offline (status = 2).
/// When the edge reconnects and sends a heartbeat, `update_edge_last_seen`
/// will automatically restore status back to Active (1).
pub async fn start_presence_worker(pool: Db, offline_after_seconds: i64) {
    println!(
        "Starting Presence Worker (offline threshold: {}s, check interval: 60s)",
        offline_after_seconds
    );

    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;

        match mark_stale_edges_offline(&pool, offline_after_seconds).await {
            Ok(count) if count > 0 => {
                println!("Presence Worker: marked {} edge(s) as Offline", count);
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("Presence Worker: error marking stale edges: {}", e);
            }
        }
    }
}
