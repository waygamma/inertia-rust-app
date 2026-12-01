use std::env;

#[derive(Clone, Debug)]
pub struct DatabaseConfig {
    pub connection: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub max_connections: u32,
}

impl DatabaseConfig {
    pub fn from_env() -> Self {
        Self {
            connection: env::var("DB_CONNECTION").unwrap_or_else(|_| "sqlite".to_string()),
            host: env::var("DB_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("DB_PORT")
                .ok()
                .and_then(|v| v.trim().parse::<u16>().ok())
                .unwrap_or(5432),
            database: env::var("DB_DATABASE").unwrap_or_else(|_| "database/app.db".to_string()),
            username: env::var("DB_USERNAME").unwrap_or_else(|_| "root".to_string()),
            password: env::var("DB_PASSWORD").unwrap_or_default(),
            max_connections: env::var("DB_MAX_CONNECTIONS")
                .ok()
                .and_then(|v| v.trim().parse::<u32>().ok())
                .unwrap_or(5),
        }
    }

    pub fn url(&self) -> String {
        match self.connection.to_ascii_lowercase().as_str() {
            "sqlite" => {
                if self.database == ":memory:" {
                    "sqlite://:memory:".to_string()
                } else {
                    format!("sqlite://{}?mode=rwc", self.database)
                }
            }
            "postgres" | "pgsql" => format_dsn(
                "postgres",
                &self.username,
                &self.password,
                &self.host,
                self.port,
                &self.database,
            ),
            "mysql" => format_dsn(
                "mysql",
                &self.username,
                &self.password,
                &self.host,
                self.port,
                &self.database,
            ),
            other => format_dsn(
                other,
                &self.username,
                &self.password,
                &self.host,
                self.port,
                &self.database,
            ),
        }
    }
}

fn format_dsn(
    scheme: &str,
    user: &str,
    pass: &str,
    host: &str,
    port: u16,
    db: &str,
) -> String {
    if pass.is_empty() {
        format!("{scheme}://{user}@{host}:{port}/{db}")
    } else {
        format!("{scheme}://{user}:{pass}@{host}:{port}/{db}")
    }
}
