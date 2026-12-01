pub mod app;
pub mod cache;
pub mod database;
pub mod filesystems;
pub mod logging;
pub mod session;

use app::AppSettings;
use cache::CacheConfig;
use database::DatabaseConfig;
use filesystems::FilesystemsConfig;
use logging::LoggingConfig;
use session::SessionConfig;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub app: AppSettings,
    pub database: DatabaseConfig,
    pub cache: CacheConfig,
    pub session: SessionConfig,
    pub filesystems: FilesystemsConfig,
    pub logging: LoggingConfig,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let app = AppSettings::from_env();
        let is_prod = app.is_production();

        Self {
            app,
            database: DatabaseConfig::from_env(),
            cache: CacheConfig::from_env(),
            session: SessionConfig::from_env(is_prod),
            filesystems: FilesystemsConfig::from_env(),
            logging: LoggingConfig::from_env(),
        }
    }
}
