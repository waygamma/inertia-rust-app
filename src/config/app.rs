use std::env;

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub name: String,
    pub env: String,
    pub debug: bool,
    pub url: String,
    pub host: String,
    pub port: u16,
    pub timezone: String,
    pub locale: String,
}

impl AppSettings {
    pub fn from_env() -> Self {
        let env = env::var("APP_ENV").unwrap_or_else(|_| "local".to_string());
        let is_prod = env.eq_ignore_ascii_case("production");
        let debug = env::var("APP_DEBUG")
            .ok()
            .and_then(|v| v.trim().to_ascii_lowercase().parse::<bool>().ok())
            .unwrap_or(!is_prod);

        Self {
            name: env::var("APP_NAME").unwrap_or_else(|_| "Inertia Rust App".to_string()),
            env,
            debug,
            url: env::var("APP_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".to_string()),
            host: env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("APP_PORT")
                .ok()
                .and_then(|v| v.trim().parse::<u16>().ok())
                .unwrap_or(3000),
            timezone: env::var("APP_TIMEZONE").unwrap_or_else(|_| "UTC".to_string()),
            locale: env::var("APP_LOCALE").unwrap_or_else(|_| "id".to_string()),
        }
    }

    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn is_production(&self) -> bool {
        self.env.eq_ignore_ascii_case("production")
    }
}
