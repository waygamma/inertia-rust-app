use axum::{
    extract::Request,
    http::Method,
    middleware::Next,
    response::Response,
};
use rand::RngCore;
use tower_sessions::Session;

use crate::error::AppError;

pub const CSRF_SESSION_KEY: &str = "_csrf_token";

fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub async fn ensure_csrf_token(session: &Session) -> Result<String, AppError> {
    if let Some(token) = session
        .get::<String>(CSRF_SESSION_KEY)
        .await
        .map_err(|e| AppError::Internal(format!("Session read error: {e}")))?
    {
        return Ok(token);
    }

    let token = generate_token();
    session
        .insert(CSRF_SESSION_KEY, token.clone())
        .await
        .map_err(|e| AppError::Internal(format!("Session write error: {e}")))?;

    Ok(token)
}

pub async fn csrf_protection(
    session: Session,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let expected = ensure_csrf_token(&session).await?;

    let is_state_changing = matches!(
        *req.method(),
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );

    if is_state_changing {
        let provided = req
            .headers()
            .get("x-csrf-token")
            .or_else(|| req.headers().get("x-xsrf-token"))
            .and_then(|v| v.to_str().ok());

        match provided {
            Some(token) if constant_time_eq(token.as_bytes(), expected.as_bytes()) => {}
            _ => return Err(AppError::CsrfMismatch),
        }
    }

    Ok(next.run(req).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, middleware as axum_mw, routing::post};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tower_sessions::{MemoryStore, SessionManagerLayer};

    #[tokio::test]
    async fn blocks_post_without_csrf_token() {
        let app = Router::new()
            .route("/submit", post(|| async { "ok" }))
            .layer(axum_mw::from_fn(csrf_protection))
            .layer(SessionManagerLayer::new(MemoryStore::default()).with_secure(false));

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream
            .write_all(b"POST /submit HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();

        let mut resp = String::new();
        stream.read_to_string(&mut resp).await.unwrap();
        assert!(resp.starts_with("HTTP/1.1 403"), "Expected 403, got:\n{resp}");
    }
}
