use redis::AsyncCommands;
use redis::aio::ConnectionManager;

use crate::error::AppError;

#[derive(Clone)]
pub struct Cache {
    conn: Option<ConnectionManager>,
}

impl Cache {
    pub fn disabled() -> Self {
        Self { conn: None }
    }

    pub async fn connect_optional(redis_url: Option<&str>) -> Self {
        let Some(url) = redis_url else {
            return Self::disabled();
        };

        let client = match redis::Client::open(url) {
            Ok(client) => client,
            Err(err) => {
                tracing::warn!(error = %err, "REDIS_URL tidak valid, fitur cache Redis dinonaktifkan");
                return Self::disabled();
            }
        };

        match ConnectionManager::new(client).await {
            Ok(conn) => {
                tracing::info!("Terhubung ke Redis cache");
                Self { conn: Some(conn) }
            }
            Err(err) => {
                tracing::warn!(error = %err, "Gagal terhubung ke Redis, fallback tanpa cache");
                Self::disabled()
            }
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.conn.is_some()
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, AppError> {
        let Some(mut conn) = self.conn.clone() else {
            return Ok(None);
        };
        conn.get(key)
            .await
            .map_err(|e| AppError::Internal(format!("Redis GET error: {e}")))
    }

    pub async fn set_ex(&self, key: &str, value: &str, ttl_seconds: u64) -> Result<(), AppError> {
        let Some(mut conn) = self.conn.clone() else {
            return Ok(());
        };
        let _: () = conn
            .set_ex(key, value, ttl_seconds)
            .await
            .map_err(|e| AppError::Internal(format!("Redis SETEX error: {e}")))?;
        Ok(())
    }

    pub async fn del(&self, key: &str) -> Result<(), AppError> {
        let Some(mut conn) = self.conn.clone() else {
            return Ok(());
        };
        let _: () = conn
            .del(key)
            .await
            .map_err(|e| AppError::Internal(format!("Redis DEL error: {e}")))?;
        Ok(())
    }

    pub async fn ping(&self) -> Result<bool, AppError> {
        let Some(mut conn) = self.conn.clone() else {
            return Ok(false);
        };
        let pong: String = redis::cmd("PING")
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Internal(format!("Redis PING error: {e}")))?;
        Ok(pong == "PONG")
    }
}
