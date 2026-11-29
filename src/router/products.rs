use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Serialize;
use sqlx::PgPool;

#[derive(Serialize, sqlx::FromRow)]
pub struct Product {
    id: i64,
    name: String,
    price_cents: i32,
}

pub async fn list(State(pool): State<PgPool>) -> Result<Json<Vec<Product>>, StatusCode> {
    sqlx::query_as::<_, Product>("SELECT id, name, price_cents FROM products ORDER BY id")
        .fetch_all(&pool)
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn get(
    State(pool): State<PgPool>,
    Path(id): Path<u64>,
) -> Result<Json<Product>, StatusCode> {
    let id = i64::try_from(id).map_err(|_| StatusCode::NOT_FOUND)?;
    sqlx::query_as::<_, Product>("SELECT id, name, price_cents FROM products WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
