use std::env;

#[derive(Clone, Debug)]
pub struct CacheConfig {
    pub store: String,
    pub prefix: String,
    pub redis_host: String,
    pub redis_password: Option<String>,
    pub redis_port: u16,
    pub redis_db: u8,
}

impl CacheConfig {
    pub fn from_env() -> Self {
        let redis_password = env::var("REDIS_PASSWORD")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("null"));

        Self {
            store: env::var("CACHE_STORE").unwrap_or_else(|_| "none".to_string()),
            prefix: env::var("CACHE_PREFIX").unwrap_or_else(|_| "inertia_rust_cache_".to_string()),
            redis_host: env::var("REDIS_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            redis_password,
            redis_port: env::var("REDIS_PORT")
                .ok()
                .and_then(|v| v.trim().parse::<u16>().ok())
                .unwrap_or(6379),
            redis_db: env::var("REDIS_DB")
                .ok()
                .and_then(|v| v.trim().parse::<u8>().ok())
                .unwrap_or(0),
        }
    }

    pub fn redis_url(&self) -> Option<String> {
        if !self.store.eq_ignore_ascii_case("redis") {
            return None;
        }
        Some(match &self.redis_password {
            Some(pass) => format!(
                "redis://:{pass}@{}:{}/{}",
                self.redis_host, self.redis_port, self.redis_db
            ),
            None => format!(
                "redis://{}:{}/{}",
                self.redis_host, self.redis_port, self.redis_db
            ),
        })
    }
}
