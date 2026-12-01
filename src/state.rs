use sqlx::SqlitePool;

use crate::cache::Cache;
use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: SqlitePool,
    pub cache: Cache,
}
