use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};

use super::AppState;

#[derive(Deserialize)]
pub(super) struct RegistrationRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct RegistrationResponse {
    id: i64,
    email: String,
}

pub async fn create(
    State(state): State<AppState>,
    request: Result<Json<RegistrationRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<RegistrationResponse>), (StatusCode, &'static str)> {
    let Json(request) = request.map_err(|rejection| {
        let status = rejection.into_response().status();
        if status == StatusCode::PAYLOAD_TOO_LARGE {
            (StatusCode::PAYLOAD_TOO_LARGE, "Request body too large")
        } else {
            (StatusCode::UNPROCESSABLE_ENTITY, "Invalid registration data")
        }
    })?;

    let email = request.email.trim();
    if email.chars().count() > 254
        || email.chars().any(char::is_whitespace)
        || email.matches('@').count() != 1
        || request.password.chars().count() < 12
        || request.password.chars().count() > 128
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid registration data",
        ));
    }

    let Some((local, domain)) = email.split_once('@') else {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid registration data",
        ));
    };
    if local.is_empty() || domain.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid registration data",
        ));
    }

    let email = email.to_lowercase();
    let permit = state
        .hash_semaphore
        .clone()
        .acquire_owned()
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed",
            )
        })?;
    let password = request.password;
    let password_hash = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
    })
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Registration failed",
        )
    })?
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Registration failed",
        )
    })?;

    let inserted_id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (email, password_hash) VALUES ($1, $2) \
         ON CONFLICT (lower(email)) DO NOTHING RETURNING id",
    )
    .bind(&email)
    .bind(password_hash)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Registration failed",
        )
    })?;

    let Some(id) = inserted_id else {
        return Err((StatusCode::CONFLICT, "Account already exists"));
    };

    Ok((StatusCode::CREATED, Json(RegistrationResponse { id, email })))
}
