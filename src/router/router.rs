use std::collections::HashMap;

use axum::{
    Router,
    body::Body,
    extract::{DefaultBodyLimit, Query},
    http::Request,
    routing::{get, post},
};
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::Level;

use super::{AppState, products, users};

pub fn create_router(pool: sqlx::PgPool) -> Router {
    let state = AppState {
        pool,
        hash_semaphore: std::sync::Arc::new(tokio::sync::Semaphore::new(2)),
    };

    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/version", get(version))
        .route("/echo", get(echo))
        .route("/products", get(products::list))
        .route("/products/{id}", get(products::get))
        .route(
            "/users",
            post(users::create).layer(DefaultBodyLimit::max(4096)),
        )
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<Body>| {
                    tracing::info_span!(
                        "request",
                        method = %request.method(),
                        path = %request.uri().path(),
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(state)
}

async fn root() -> &'static str {
    "Hello from fly.io!"
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

async fn echo(Query(params): Query<HashMap<String, String>>) -> String {
    match params.get("message") {
        Some(msg) => msg.clone(),
        None => "No message provided!".to_string(),
    }
}
