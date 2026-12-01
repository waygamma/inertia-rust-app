use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub app_debug: bool,
    pub app_url: String,
    pub app_host: String,
    pub app_port: u16,
    pub log_level: String,

    pub db_connection: String,
    pub db_host: String,
    pub db_port: u16,
    pub db_database: String,
    pub db_username: String,
    pub db_password: String,
    pub db_max_connections: u32,

    pub session_driver: String,
    pub session_lifetime: i64,
    pub session_secure_cookie: bool,

    pub cache_store: String,
    pub redis_host: String,
    pub redis_password: Option<String>,
    pub redis_port: u16,
    pub redis_db: u8,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let app_env = env_str("APP_ENV", "local");
        let is_prod = app_env.eq_ignore_ascii_case("production");

        let app_debug = env_bool("APP_DEBUG").unwrap_or(!is_prod);
        let session_secure_cookie = env_bool("SESSION_SECURE_COOKIE").unwrap_or(is_prod);

        let redis_password = env::var("REDIS_PASSWORD")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("null"));

        Self {
            app_name: env_str("APP_NAME", "Inertia Rust App"),
            app_env,
            app_debug,
            app_url: env_str("APP_URL", "http://127.0.0.1:3000"),
            app_host: env_str("APP_HOST", "127.0.0.1"),
            app_port: env_parse("APP_PORT", 3000),
            log_level: env_str("LOG_LEVEL", "inertia_rust_app=debug,tower_http=info"),

            db_connection: env_str("DB_CONNECTION", "sqlite"),
            db_host: env_str("DB_HOST", "127.0.0.1"),
            db_port: env_parse("DB_PORT", 5432),
            db_database: env_str("DB_DATABASE", "database/app.db"),
            db_username: env_str("DB_USERNAME", "root"),
            db_password: env_str("DB_PASSWORD", ""),
            db_max_connections: env_parse("DB_MAX_CONNECTIONS", 5),

            session_driver: env_str("SESSION_DRIVER", "memory"),
            session_lifetime: env_parse("SESSION_LIFETIME", 120),
            session_secure_cookie,

            cache_store: env_str("CACHE_STORE", "none"),
            redis_host: env_str("REDIS_HOST", "127.0.0.1"),
            redis_password,
            redis_port: env_parse("REDIS_PORT", 6379),
            redis_db: env_parse("REDIS_DB", 0),
        }
    }

    pub fn app_addr(&self) -> String {
        format!("{}:{}", self.app_host, self.app_port)
    }

    pub fn database_url(&self) -> String {
        match self.db_connection.to_ascii_lowercase().as_str() {
            "sqlite" => {
                if self.db_database == ":memory:" {
                    "sqlite://:memory:".to_string()
                } else {
                    format!("sqlite://{}?mode=rwc", self.db_database)
                }
            }
            "postgres" | "pgsql" => {
                if self.db_password.is_empty() {
                    format!(
                        "postgres://{}@{}:{}/{}",
                        self.db_username, self.db_host, self.db_port, self.db_database
                    )
                } else {
                    format!(
                        "postgres://{}:{}@{}:{}/{}",
                        self.db_username,
                        self.db_password,
                        self.db_host,
                        self.db_port,
                        self.db_database
                    )
                }
            }
            "mysql" => {
                if self.db_password.is_empty() {
                    format!(
                        "mysql://{}@{}:{}/{}",
                        self.db_username, self.db_host, self.db_port, self.db_database
                    )
                } else {
                    format!(
                        "mysql://{}:{}@{}:{}/{}",
                        self.db_username,
                        self.db_password,
                        self.db_host,
                        self.db_port,
                        self.db_database
                    )
                }
            }
            other => format!(
                "{other}://{}:{}@{}:{}/{}",
                self.db_username, self.db_password, self.db_host, self.db_port, self.db_database
            ),
        }
    }

    pub fn redis_url(&self) -> Option<String> {
        if !self.cache_store.eq_ignore_ascii_case("redis") {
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

    pub fn is_production(&self) -> bool {
        self.app_env.eq_ignore_ascii_case("production")
    }
}

fn env_str(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_parse<T: std::str::FromStr>(key: &str, default: T) -> T {
    env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<T>().ok())
        .unwrap_or(default)
}

fn env_bool(key: &str) -> Option<bool> {
    env::var(key)
        .ok()
        .and_then(|v| v.trim().to_ascii_lowercase().parse::<bool>().ok())
}
