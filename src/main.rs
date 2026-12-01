mod app;
mod cache;
mod config;
mod controllers;
mod database;
mod error;
mod middleware;
mod models;
mod routes;
mod state;
mod storage;
mod validation;

use axum::middleware as axum_mw;
use inertia::axum::InertiaLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_sessions::{MemoryStore, SessionManagerLayer};
use tracing_subscriber::EnvFilter;

use crate::app::inertia_config;
use crate::cache::Cache;
use crate::config::AppConfig;
use crate::database::init_pool;
use crate::error::not_found_handler;
use crate::middleware::csrf::csrf_protection;
use crate::middleware::handle_inertia_requests::handle_inertia_requests;
use crate::middleware::security_headers::security_headers;
use crate::routes::web::web_routes;
use crate::state::AppState;
use crate::storage::Storage;

#[tokio::main]
async fn main() {
    let config = AppConfig::from_env();

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(&config.logging.level));
    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    let db = init_pool(&config.database.url(), config.database.max_connections)
        .await
        .expect("Gagal menginisialisasi database SQLite");

    let redis_url = config.cache.redis_url();
    let cache = Cache::connect_optional(redis_url.as_deref()).await;

    let storage = Storage::init(&config.filesystems, &config.logging)
        .expect("Gagal menginisialisasi direktori storage");

    let session_secure = config.session.secure_cookie;
    let addr = config.app.addr();
    let app_name = config.app.name.clone();
    let public_storage_root = config.filesystems.public_root.clone();
    let public_storage_url = config.filesystems.public_url.clone();

    let state = AppState {
        config,
        db,
        cache,
        storage,
    };

    let app = web_routes(state)
        .fallback(not_found_handler)
        .layer(axum_mw::from_fn(handle_inertia_requests))
        .layer(axum_mw::from_fn(csrf_protection))
        .layer(InertiaLayer::new(inertia_config(app_name)))
        .layer(SessionManagerLayer::new(MemoryStore::default()).with_secure(session_secure))
        .nest_service("/build", ServeDir::new("public/build"))
        .nest_service(&public_storage_url, ServeDir::new(&public_storage_root))
        .route_service("/favicon.svg", ServeFile::new("public/favicon.svg"))
        .layer(axum_mw::from_fn(security_headers));

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("Server berjalan di http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
