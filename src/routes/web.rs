use axum::{Json, Router, extract::State, routing::get};
use serde_json::{Value, json};

use crate::controllers::{about_controller, home_controller};
use crate::error::AppError;
use crate::state::AppState;

async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    let redis_status = if state.cache.is_enabled() {
        if state.cache.ping().await.unwrap_or(false) {
            "ok"
        } else {
            "degraded"
        }
    } else {
        "disabled"
    };

    Ok(Json(json!({
        "status": "ok",
        "database": "sqlite",
        "redis": redis_status
    })))
}

pub fn web_routes(state: AppState) -> Router {
    Router::new()
        .route("/", get(home_controller::index))
        .route("/about", get(about_controller::index))
        .route("/health", get(health))
        .with_state(state)
}
