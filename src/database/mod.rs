use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use std::fs;
use std::path::Path;

pub async fn init_pool(database_url: &str, max_connections: u32) -> Result<SqlitePool, sqlx::Error> {
    ensure_sqlite_parent_dir(database_url);

    let pool = SqlitePoolOptions::new()
        .max_connections(max_connections)
        .connect(database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}

fn ensure_sqlite_parent_dir(database_url: &str) {
    let Some(path_part) = database_url.strip_prefix("sqlite://") else {
        return;
    };
    let clean_path = path_part.split('?').next().unwrap_or(path_part);
    if clean_path.is_empty() || clean_path == ":memory:" {
        return;
    }
    if let Some(parent) = Path::new(clean_path).parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = fs::create_dir_all(parent);
    }
}
