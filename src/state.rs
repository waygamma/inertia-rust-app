use sqlx::SqlitePool;

use crate::cache::Cache;
use crate::config::AppConfig;
use crate::storage::Storage;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: SqlitePool,
    pub cache: Cache,
    pub storage: Storage,
}
