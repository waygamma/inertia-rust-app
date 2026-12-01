use axum::{
    Json,
    extract::{FromRequest, Request},
};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use validator::Validate;

use crate::error::AppError;

pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|err| AppError::BadRequest(format!("Format JSON tidak valid: {err}")))?;

        if let Err(validation_errors) = value.validate() {
            let mut errors: HashMap<String, Vec<String>> = HashMap::new();
            for (field, field_errors) in validation_errors.field_errors() {
                let messages = field_errors
                    .iter()
                    .map(|e| {
                        e.message
                            .as_ref()
                            .map(|m| m.to_string())
                            .unwrap_or_else(|| format!("Field '{field}' tidak valid"))
                    })
                    .collect();
                errors.insert(field.to_string(), messages);
            }
            return Err(AppError::Validation(errors));
        }

        Ok(ValidatedJson(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, routing::post};
    use serde::Deserialize;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};

    #[derive(Deserialize, Validate)]
    struct SamplePayload {
        #[validate(length(min = 3, message = "Judul minimal 3 karakter"))]
        title: String,
    }

    async fn test_handler(ValidatedJson(payload): ValidatedJson<SamplePayload>) -> String {
        payload.title
    }

    #[tokio::test]
    async fn rejects_invalid_payload_with_422() {
        let app = Router::new().route("/test", post(test_handler));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let mut stream = TcpStream::connect(addr).await.unwrap();
        let body = r#"{"title":"ab"}"#;
        let req = format!(
            "POST /test HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(req.as_bytes()).await.unwrap();

        let mut resp = String::new();
        stream.read_to_string(&mut resp).await.unwrap();
        assert!(resp.starts_with("HTTP/1.1 422"), "Expected 422, got:\n{resp}");
        assert!(resp.contains("Judul minimal 3 karakter"), "Missing validation message:\n{resp}");
    }
}
