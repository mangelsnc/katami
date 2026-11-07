//! The instance process: load the configuration, bind the port, serve until
//! stopped (ADR 0019, ADR 0022).

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use eternia_server::check_in::{ConfiguredProviders, ProviderSet};
use eternia_server::pipeline::{OutboxProvider, Provider, ProviderType, SevenIoProvider};
use eternia_server::throttle::{Clock, SystemClock};
use eternia_server::{router, runner, Config, Instance};

const DEFAULT_CONFIG: &str = "/etc/eternia/eternia.toml";
const DEFAULT_ADDRESS: &str = "0.0.0.0:5000";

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

    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let instance = match Instance::with_clock(config, Arc::clone(&clock)).with_switch() {
        Ok(instance) => Arc::new(instance),
        Err(error) => {
            eprintln!("the check-in state cannot be opened: {error}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(switch) = instance.switch().cloned() {
        let providers = built_providers(&instance);
        let config = instance.config();
        let base_url = config.public_base_url.clone();
        let heirs = Arc::new(runner::Heirs {
            data_directory: config.data_directory.clone(),
            pipeline: config
                .pipeline
                .clone()
                .expect("a switch is only built when a pipeline is configured"),
            language: config.language,
        });
        tokio::spawn(runner::run(
            switch,
            providers,
            Arc::clone(&clock),
            base_url,
            heirs,
        ));
    }

    let service = router(Arc::clone(&instance));
    if let Err(error) = axum::serve(listener, service)
        .with_graceful_shutdown(shutdown())
        .await
    {
        eprintln!("the instance stopped: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// One provider per declared id, built from the type the owner declared.
fn built_providers(instance: &Instance) -> Arc<dyn ProviderSet> {
    let config = instance.config();
    let pipeline = config
        .pipeline
        .as_ref()
        .expect("a switch is only built when a pipeline is configured");
    let built = pipeline
        .mail_providers
        .iter()
        .chain(pipeline.sms_providers.iter())
        .map(|declared| {
            let provider: Arc<dyn Provider> = match declared.provider_type {
                ProviderType::Outbox => Arc::new(OutboxProvider::new(&config.data_directory)),
                ProviderType::SevenIo => Arc::new(SevenIoProvider::new(&declared.settings)),
            };
            (declared.id.clone(), provider)
        })
        .collect();
    Arc::new(ConfiguredProviders::new(built))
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
