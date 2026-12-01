use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Serialize;

use super::router::AppState;

#[derive(Serialize, sqlx::FromRow)]
pub struct Product {
    id: i64,
    name: String,
    price_cents: i32,
}

pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<Product>>, StatusCode> {
    sqlx::query_as::<_, Product>("SELECT id, name, price_cents FROM products ORDER BY id")
        .fetch_all(&state.pool)
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Product>, StatusCode> {
    let id = i64::try_from(id).map_err(|_| StatusCode::NOT_FOUND)?;
    sqlx::query_as::<_, Product>("SELECT id, name, price_cents FROM products WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
