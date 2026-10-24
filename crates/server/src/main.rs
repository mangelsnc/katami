//! The instance process: load the configuration, bind the port, serve until
//! stopped (ADR 0019, ADR 0022).

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use eternia_server::{router, Config, Instance};

const DEFAULT_CONFIG: &str = "/etc/eternia/eternia.toml";
const DEFAULT_ADDRESS: &str = "0.0.0.0:8080";

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt().with_target(false).init();

    let config_path = PathBuf::from(
        std::env::var("ETERNIA_CONFIG").unwrap_or_else(|_| DEFAULT_CONFIG.to_string()),
    );
    let config = match Config::load(&config_path) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let configured_address =
        std::env::var("ETERNIA_ADDRESS").unwrap_or_else(|_| DEFAULT_ADDRESS.to_string());
    let address: SocketAddr = match configured_address.parse() {
        Ok(address) => address,
        Err(_) => {
            eprintln!("ETERNIA_ADDRESS is not a host:port address: {configured_address}");
            return ExitCode::FAILURE;
        }
    };

    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("cannot listen on {address}: {error}");
            return ExitCode::FAILURE;
        }
    };

    tracing::info!("the instance is listening on {address}");

    let service = router(Arc::new(Instance::new(config)));
    if let Err(error) = axum::serve(listener, service)
        .with_graceful_shutdown(shutdown())
        .await
    {
        eprintln!("the instance stopped: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// `docker stop` sends SIGTERM, so without this the container would always be
/// killed rather than closing its connections.
async fn shutdown() {
    let interrupt = async {
        tokio::signal::ctrl_c()
            .await
            .expect("the interrupt handler installs");
    };
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("the termination handler installs")
            .recv()
            .await;
    };
    tokio::select! {
        _ = interrupt => {}
        _ = terminate => {}
    }
}
