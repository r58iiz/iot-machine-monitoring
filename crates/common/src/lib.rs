pub mod config;
pub mod error;
pub mod models;
pub mod mqtt;

#[cfg(not(any(feature = "edge", feature = "backend")))]
compile_error!("Either 'edge' or 'backend' feature must be enabled");
