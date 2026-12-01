use inertia::{Inertia, Response, props};

pub async fn index(inertia: Inertia) -> Response {
    inertia.render(
        "About",
        props! {
            framework => "inertia-laravel-rust",
            version => "0.1.0",
            description => "Starter framework full-stack Rust + Axum + Inertia.js + React.",
        },
    )
}
