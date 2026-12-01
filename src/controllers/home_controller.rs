use inertia::{Inertia, Response, props};

pub async fn index(inertia: Inertia) -> Response {
    inertia.render(
        "Home",
        props! {
            greeting => "Selamat datang di Inertia + Laravel-style Rust!",
            features => vec![
                "Backend Rust dengan Axum & inertia-laravel-rust",
                "Frontend React 19 + TypeScript + Vite HMR",
                "Struktur ala Laravel: routes, controllers, middleware",
            ],
        },
    )
}
