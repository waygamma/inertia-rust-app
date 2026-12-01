use std::env;

#[derive(Clone, Debug)]
pub struct LoggingConfig {
    pub channel: String,
    pub level: String,
    pub path: String,
}

impl LoggingConfig {
    pub fn from_env() -> Self {
        Self {
            channel: env::var("LOG_CHANNEL").unwrap_or_else(|_| "stdout".to_string()),
            level: env::var("LOG_LEVEL")
                .unwrap_or_else(|_| "inertia_rust_app=debug,tower_http=info".to_string()),
            path: env::var("LOG_PATH").unwrap_or_else(|_| "storage/logs".to_string()),
        }
    }
}
