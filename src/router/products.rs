use axum::{
    Json,
    extract::{Path, Query, State, rejection::QueryRejection},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

use super::router::AppState;

#[derive(Deserialize)]
pub struct ProductListParams {
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Product {
    id: i64,
    name: String,
    price_cents: i32,
}

pub async fn list(
    State(state): State<AppState>,
    query: Result<Query<ProductListParams>, QueryRejection>,
) -> Result<Json<Vec<Product>>, StatusCode> {
    let Query(params) = query.map_err(|_| StatusCode::BAD_REQUEST)?;
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    if !(1..=100).contains(&limit) || !(0..=100_000).contains(&offset) {
        return Err(StatusCode::BAD_REQUEST);
    }

    sqlx::query_as::<_, Product>(
        "SELECT id, name, price_cents FROM products ORDER BY id LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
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
