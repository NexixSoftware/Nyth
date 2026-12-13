use tracing_subscriber;

pub fn init_tracer() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "NSYNC_LOG_LEVEL=warn".into()),
        )
        .init();
}
