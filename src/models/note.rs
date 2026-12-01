use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub created_at: String,
}

impl Note {
    pub async fn all(db: &SqlitePool) -> Result<Vec<Self>, AppError> {
        let rows = sqlx::query_as::<_, Self>(
            "SELECT id, title, body, created_at FROM notes ORDER BY id DESC",
        )
        .fetch_all(db)
        .await?;
        Ok(rows)
    }

    pub async fn find(db: &SqlitePool, id: i64) -> Result<Self, AppError> {
        sqlx::query_as::<_, Self>(
            "SELECT id, title, body, created_at FROM notes WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Note #{id} tidak ditemukan.")))
    }

    pub async fn create(db: &SqlitePool, title: &str, body: &str) -> Result<Self, AppError> {
        let res = sqlx::query("INSERT INTO notes (title, body) VALUES (?, ?)")
            .bind(title)
            .bind(body)
            .execute(db)
            .await?;

        Self::find(db, res.last_insert_rowid()).await
    }

    pub async fn delete(db: &SqlitePool, id: i64) -> Result<(), AppError> {
        let res = sqlx::query("DELETE FROM notes WHERE id = ?")
            .bind(id)
            .execute(db)
            .await?;

        if res.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Note #{id} tidak ditemukan.")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::init_pool;

    #[tokio::test]
    async fn can_create_list_and_delete_note() {
        let db = init_pool("sqlite://:memory:", 1).await.unwrap();

        let created = Note::create(&db, "Judul Test", "Isi catatan").await.unwrap();
        assert_eq!(created.title, "Judul Test");

        let all = Note::all(&db).await.unwrap();
        assert_eq!(all.len(), 1);

        Note::delete(&db, created.id).await.unwrap();
        assert!(Note::find(&db, created.id).await.is_err());
    }
}
