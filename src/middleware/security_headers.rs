use axum::{
    extract::Request,
    http::{HeaderValue, header},
    middleware::Next,
    response::Response,
};
use std::path::Path;

fn is_vite_dev() -> bool {
    std::env::var("VITE_DEV").as_deref() == Ok("1")
        || !Path::new("public/build/.vite/manifest.json").exists()
}

fn build_csp() -> HeaderValue {
    let policy = if is_vite_dev() {
        let dev_url = std::env::var("VITE_DEV_URL")
            .unwrap_or_else(|_| "http://localhost:5173".to_string());
        let ws_url = dev_url
            .replacen("https://", "wss://", 1)
            .replacen("http://", "ws://", 1);

        format!(
            "default-src 'self'; \
             script-src 'self' 'unsafe-inline' {dev_url}; \
             style-src 'self' 'unsafe-inline' {dev_url}; \
             img-src 'self' data: {dev_url}; \
             font-src 'self' data: {dev_url}; \
             connect-src 'self' {dev_url} {ws_url}; \
             object-src 'none'; \
             base-uri 'self'; \
             form-action 'self'; \
             frame-ancestors 'none'"
        )
    } else {
        "default-src 'self'; \
         script-src 'self'; \
         style-src 'self' 'unsafe-inline'; \
         img-src 'self' data:; \
         font-src 'self' data:; \
         connect-src 'self'; \
         object-src 'none'; \
         base-uri 'self'; \
         form-action 'self'; \
         frame-ancestors 'none'"
            .to_string()
    };

    HeaderValue::from_str(&policy).expect("CSP header value must be valid ASCII")
}

pub async fn security_headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();

    headers.insert(
        header::STRICT_TRANSPORT_SECURITY,
        HeaderValue::from_static("max-age=31536000; includeSubDomains"),
    );
    headers.insert(header::CONTENT_SECURITY_POLICY, build_csp());
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=(), usb=()"),
    );
    headers.insert(
        header::HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );

    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, middleware as axum_mw, routing::get};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};

    #[tokio::test]
    async fn sets_all_expected_security_headers() {
        let app = Router::new()
            .route("/", get(|| async { "ok" }))
            .layer(axum_mw::from_fn(security_headers));

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();

        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        let lower = response.to_ascii_lowercase();

        for expected in [
            "strict-transport-security:",
            "content-security-policy:",
            "x-content-type-options: nosniff",
            "x-frame-options: deny",
            "referrer-policy: strict-origin-when-cross-origin",
            "permissions-policy:",
            "cross-origin-opener-policy: same-origin",
        ] {
            assert!(
                lower.contains(expected),
                "Missing expected header `{expected}` in response:\n{response}"
            );
        }
    }
}
