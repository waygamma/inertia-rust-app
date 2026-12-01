use std::env;

#[derive(Clone, Debug)]
pub struct SessionConfig {
    pub driver: String,
    pub lifetime: i64,
    pub cookie: String,
    pub secure_cookie: bool,
    pub http_only: bool,
    pub same_site: String,
}

impl SessionConfig {
    pub fn from_env(is_prod: bool) -> Self {
        let secure_cookie = env::var("SESSION_SECURE_COOKIE")
            .ok()
            .and_then(|v| v.trim().to_ascii_lowercase().parse::<bool>().ok())
            .unwrap_or(is_prod);

        Self {
            driver: env::var("SESSION_DRIVER").unwrap_or_else(|_| "memory".to_string()),
            lifetime: env::var("SESSION_LIFETIME")
                .ok()
                .and_then(|v| v.trim().parse::<i64>().ok())
                .unwrap_or(120),
            cookie: env::var("SESSION_COOKIE")
                .unwrap_or_else(|_| "inertia_rust_session".to_string()),
            secure_cookie,
            http_only: true,
            same_site: env::var("SESSION_SAME_SITE").unwrap_or_else(|_| "lax".to_string()),
        }
    }
}
