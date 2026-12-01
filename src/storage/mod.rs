use std::path::{Component, Path, PathBuf};
use tokio::fs;

use crate::config::filesystems::FilesystemsConfig;
use crate::config::logging::LoggingConfig;
use crate::error::AppError;

#[derive(Clone, Debug)]
pub struct Storage {
    local_root: PathBuf,
    public_root: PathBuf,
    public_url: String,
}

impl Storage {
    pub fn init(filesystems: &FilesystemsConfig, logging: &LoggingConfig) -> Result<Self, AppError> {
        let dirs = [
            filesystems.local_root.as_str(),
            filesystems.public_root.as_str(),
            "storage/framework/cache",
            "storage/framework/sessions",
            logging.path.as_str(),
        ];

        for dir in dirs {
            std::fs::create_dir_all(dir)
                .map_err(|e| AppError::Internal(format!("Gagal membuat direktori {dir}: {e}")))?;
        }

        Ok(Self {
            local_root: PathBuf::from(&filesystems.local_root),
            public_root: PathBuf::from(&filesystems.public_root),
            public_url: filesystems.public_url.trim_end_matches('/').to_string(),
        })
    }

    pub async fn put_private(&self, rel_path: &str, bytes: &[u8]) -> Result<PathBuf, AppError> {
        self.write_to(&self.local_root, rel_path, bytes).await
    }

    pub async fn get_private(&self, rel_path: &str) -> Result<Vec<u8>, AppError> {
        self.read_from(&self.local_root, rel_path).await
    }

    pub async fn delete_private(&self, rel_path: &str) -> Result<(), AppError> {
        self.delete_from(&self.local_root, rel_path).await
    }

    pub async fn put_public(&self, rel_path: &str, bytes: &[u8]) -> Result<String, AppError> {
        self.write_to(&self.public_root, rel_path, bytes).await?;
        Ok(self.public_url(rel_path))
    }

    pub async fn get_public(&self, rel_path: &str) -> Result<Vec<u8>, AppError> {
        self.read_from(&self.public_root, rel_path).await
    }

    pub async fn delete_public(&self, rel_path: &str) -> Result<(), AppError> {
        self.delete_from(&self.public_root, rel_path).await
    }

    pub fn public_url(&self, rel_path: &str) -> String {
        let clean = rel_path.trim_start_matches('/');
        format!("{}/{clean}", self.public_url)
    }

    async fn write_to(
        &self,
        root: &Path,
        rel_path: &str,
        bytes: &[u8],
    ) -> Result<PathBuf, AppError> {
        let target = resolve_safe_path(root, rel_path)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| AppError::Internal(format!("Gagal membuat folder storage: {e}")))?;
        }
        fs::write(&target, bytes)
            .await
            .map_err(|e| AppError::Internal(format!("Gagal menulis file storage: {e}")))?;
        Ok(target)
    }

    async fn read_from(&self, root: &Path, rel_path: &str) -> Result<Vec<u8>, AppError> {
        let target = resolve_safe_path(root, rel_path)?;
        fs::read(&target)
            .await
            .map_err(|_| AppError::NotFound("File tidak ditemukan di storage.".to_string()))
    }

    async fn delete_from(&self, root: &Path, rel_path: &str) -> Result<(), AppError> {
        let target = resolve_safe_path(root, rel_path)?;
        fs::remove_file(&target)
            .await
            .map_err(|_| AppError::NotFound("File tidak ditemukan di storage.".to_string()))
    }
}

fn resolve_safe_path(root: &Path, rel_path: &str) -> Result<PathBuf, AppError> {
    let candidate = Path::new(rel_path);
    let mut clean = PathBuf::new();

    for comp in candidate.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(AppError::BadRequest("Path file tidak valid.".to_string()));
            }
        }
    }

    if clean.as_os_str().is_empty() {
        return Err(AppError::BadRequest("Path file tidak boleh kosong.".to_string()));
    }

    Ok(root.join(clean))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal() {
        let root = Path::new("storage/app/private");
        assert!(resolve_safe_path(root, "../secret.txt").is_err());
        assert!(resolve_safe_path(root, "/etc/passwd").is_err());
        assert!(resolve_safe_path(root, "").is_err());
        assert_eq!(
            resolve_safe_path(root, "avatars/user.png").unwrap(),
            PathBuf::from("storage/app/private/avatars/user.png")
        );
    }
}
