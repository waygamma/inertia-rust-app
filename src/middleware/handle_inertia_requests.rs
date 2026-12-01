use axum::{extract::Request, middleware::Next, response::Response};
use inertia::Inertia;
use tower_sessions::Session;

use crate::middleware::csrf::ensure_csrf_token;

/// Middleware ala Laravel `HandleInertiaRequests` untuk membagikan props per-request.
pub async fn handle_inertia_requests(
    session: Session,
    inertia: Inertia,
    request: Request,
    next: Next,
) -> Response {
    let csrf_token = ensure_csrf_token(&session).await.unwrap_or_default();

    inertia.share("csrf_token", csrf_token);
    inertia.share("auth", serde_json::json!({
        "user": null
    }));
    inertia.share("flash", serde_json::json!({
        "message": null
    }));

    next.run(request).await
}
