use std::env;

#[derive(Clone, Debug)]
pub struct FilesystemsConfig {
    pub default_disk: String,
    pub local_root: String,
    pub public_root: String,
    pub public_url: String,
}

impl FilesystemsConfig {
    pub fn from_env() -> Self {
        Self {
            default_disk: env::var("FILESYSTEM_DISK").unwrap_or_else(|_| "local".to_string()),
            local_root: env::var("STORAGE_LOCAL_ROOT")
                .unwrap_or_else(|_| "storage/app/private".to_string()),
            public_root: env::var("STORAGE_PUBLIC_ROOT")
                .unwrap_or_else(|_| "storage/app/public".to_string()),
            public_url: env::var("STORAGE_PUBLIC_URL").unwrap_or_else(|_| "/storage".to_string()),
        }
    }
}
