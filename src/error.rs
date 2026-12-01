use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use inertia::{Inertia, props};
use serde_json::json;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    NotFound(String),

    #[error("CSRF token mismatch")]
    CsrfMismatch,

    #[error("{0}")]
    BadRequest(String),

    #[error("Validation failed")]
    Validation(HashMap<String, Vec<String>>),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Validation(errors) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "message": "Data yang dikirim tidak valid.",
                    "errors": errors,
                })),
            )
                .into_response(),
            AppError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                Json(json!({
                    "status": 404,
                    "message": msg,
                })),
            )
                .into_response(),
            AppError::CsrfMismatch => (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "status": 403,
                    "message": "CSRF token tidak valid atau sudah kedaluwarsa.",
                })),
            )
                .into_response(),
            AppError::BadRequest(msg) => (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "status": 400,
                    "message": msg,
                })),
            )
                .into_response(),
            AppError::Database(err) => {
                tracing::error!(error = %err, "Database error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({
                        "status": 500,
                        "message": "Terjadi kesalahan pada server.",
                    })),
                )
                    .into_response()
            }
            AppError::Internal(err) => {
                tracing::error!(error = %err, "Internal server error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({
                        "status": 500,
                        "message": "Terjadi kesalahan pada server.",
                    })),
                )
                    .into_response()
            }
        }
    }
}

pub async fn not_found_handler(inertia: Inertia) -> Response {
    let mut res = inertia
        .render(
            "Error",
            props! {
                status => 404,
                title => "Halaman Tidak Ditemukan",
                message => "Maaf, halaman yang Anda cari tidak tersedia.",
            },
        )
        .into_response();
    *res.status_mut() = StatusCode::NOT_FOUND;
    res
}
