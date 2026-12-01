use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::{Router, http::header::CONTENT_TYPE, response::Response};
use router::create_router;
use sqlx::PgPool;
use std::collections::HashSet;
use tower::util::ServiceExt;

async fn post_user(app: Router, body: &str) -> Response {
    app.oneshot(
        Request::builder()
            .method("POST")
            .uri("/users")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .unwrap(),
    )
    .await
    .unwrap()
}

async fn get_products(app: Router, uri: &str) -> Response {
    app.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn root_returns_200(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(migrations = "./migrations")]
async fn health_returns_ok(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&body[..], b"ok");
}

#[sqlx::test(migrations = "./migrations")]
async fn version_is_not_empty(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/version")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert!(!body.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_route_returns_404(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/does-not-exist")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn echo_returns_message(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/echo?message=hello")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&body[..], b"hello");
}

#[sqlx::test(migrations = "./migrations")]
async fn echo_without_message_returns_fallback(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(Request::builder().uri("/echo").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&body[..], b"No message provided!");
}

#[sqlx::test(migrations = "./migrations")]
async fn products_returns_json_list(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/products")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let products: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let products = products.as_array().unwrap();

    assert!(products.len() >= 3);
    let mut ids = HashSet::new();
    for product in products {
        assert!(product["id"].is_u64());
        assert!(product["name"].is_string());
        assert!(product["price_cents"].is_u64());
        assert!(ids.insert(product["id"].as_u64().unwrap()));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn products_support_limit_offset_and_ignore_unknown_parameters(pool: PgPool) {
    let app = create_router(pool);

    let first_response = get_products(app.clone(), "/products?limit=1").await;
    assert_eq!(first_response.status(), StatusCode::OK);
    let first_body = axum::body::to_bytes(first_response.into_body(), usize::MAX)
        .await
        .unwrap();
    let first: serde_json::Value = serde_json::from_slice(&first_body).unwrap();
    assert_eq!(first.as_array().unwrap().len(), 1);
    assert_eq!(first[0]["id"], 1);

    let second_response = get_products(app.clone(), "/products?limit=1&offset=1").await;
    assert_eq!(second_response.status(), StatusCode::OK);
    let second_body = axum::body::to_bytes(second_response.into_body(), usize::MAX)
        .await
        .unwrap();
    let second: serde_json::Value = serde_json::from_slice(&second_body).unwrap();
    assert_eq!(second.as_array().unwrap().len(), 1);
    assert_eq!(second[0]["id"], 2);

    let empty_response = get_products(app.clone(), "/products?offset=100000").await;
    assert_eq!(empty_response.status(), StatusCode::OK);
    let empty_body = axum::body::to_bytes(empty_response.into_body(), usize::MAX)
        .await
        .unwrap();
    let empty: serde_json::Value = serde_json::from_slice(&empty_body).unwrap();
    assert_eq!(empty, serde_json::json!([]));

    let extra_response = get_products(app, "/products?limit=1&extra=ignored").await;
    assert_eq!(extra_response.status(), StatusCode::OK);
    let extra_body = axum::body::to_bytes(extra_response.into_body(), usize::MAX)
        .await
        .unwrap();
    let extra: serde_json::Value = serde_json::from_slice(&extra_body).unwrap();
    assert_eq!(extra.as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn products_reject_invalid_pagination_parameters(pool: PgPool) {
    let app = create_router(pool);

    for query in [
        "limit=0",
        "limit=101",
        "limit=-1",
        "limit=abc",
        "offset=-1",
        "offset=100001",
        "offset=abc",
    ] {
        let response = get_products(app.clone(), &format!("/products?{query}")).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{query}");

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(!body.contains(query.split('=').nth(1).unwrap()));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn product_id_returns_one_product(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/products/2")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let product: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(product["id"], 2);
    assert_eq!(product["name"], "Mouse");
    assert_eq!(product["price_cents"], 4999);
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_product_id_returns_404(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/products/999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn non_numeric_product_id_returns_400(pool: PgPool) {
    let app = create_router(pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/products/not-a-number")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "./migrations")]
async fn user_registration_returns_public_fields_and_stores_unique_argon2id_hashes(pool: PgPool) {
    let app = create_router(pool.clone());
    let response = post_user(
        app.clone(),
        r#"{"email":"  Alice@Example.Test ","password":"a sufficiently long password"}"#,
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let response_text = String::from_utf8(body.to_vec()).unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(response_json["email"], "alice@example.test");
    assert_eq!(response_json.as_object().unwrap().len(), 2);
    assert!(response_json.get("password").is_none());
    assert!(response_json.get("password_hash").is_none());
    assert!(!response_text.contains("a sufficiently long password"));

    let first_hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE email = $1")
        .bind("alice@example.test")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(first_hash.starts_with("$argon2id$"));
    assert_ne!(first_hash, "a sufficiently long password");
    assert!(!response_text.contains(&first_hash));

    let second_response = post_user(
        app,
        r#"{"email":"bob@example.test","password":"a sufficiently long password"}"#,
    )
    .await;
    assert_eq!(second_response.status(), StatusCode::CREATED);
    let second_hash: String =
        sqlx::query_scalar("SELECT password_hash FROM users WHERE email = $1")
            .bind("bob@example.test")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_ne!(first_hash, second_hash);
}

#[sqlx::test(migrations = "./migrations")]
async fn user_registration_rejects_case_insensitive_duplicate_email(pool: PgPool) {
    let app = create_router(pool.clone());
    let first = post_user(
        app.clone(),
        r#"{"email":"A@x.io","password":"a sufficiently long password"}"#,
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);

    let duplicate = post_user(
        app,
        r#"{"email":"a@x.io","password":"another sufficiently long password"}"#,
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::CONFLICT);

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn user_registration_enforces_inclusive_email_and_password_limits(pool: PgPool) {
    let app = create_router(pool.clone());
    let too_long_email = format!("{}@x.io", "e".repeat(250));
    let too_long_email_request = format!(
        r#"{{"email":"{}","password":"a sufficiently long password"}}"#,
        too_long_email
    );
    let too_long_email_response = post_user(app.clone(), &too_long_email_request).await;
    assert_eq!(
        too_long_email_response.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let too_long_password_request = format!(
        r#"{{"email":"valid@example.test","password":"{}"}}"#,
        "p".repeat(129)
    );
    let too_long_password_response = post_user(app.clone(), &too_long_password_request).await;
    assert_eq!(
        too_long_password_response.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);

    let max_email = format!("{}@x.io", "e".repeat(249));
    let max_email_request = format!(
        r#"{{"email":"{}","password":"{}"}}"#,
        max_email,
        "p".repeat(12)
    );
    let max_email_response = post_user(app.clone(), &max_email_request).await;
    assert_eq!(max_email_response.status(), StatusCode::CREATED);

    let max_password_request = format!(
        r#"{{"email":"password-limit@example.test","password":"{}"}}"#,
        "p".repeat(128)
    );
    let max_password_response = post_user(app, &max_password_request).await;
    assert_eq!(max_password_response.status(), StatusCode::CREATED);

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn invalid_user_registration_requests_are_rejected_without_storage(pool: PgPool) {
    let app = create_router(pool.clone());
    let cases = [
        r#"{"email":"valid@example.test","password":"short"}"#.to_owned(),
        format!(
            r#"{{"email":"valid@example.test","password":"{}"}}"#,
            "p".repeat(129)
        ),
        r#"{"email":"bad email","password":"a sufficiently long password"}"#.to_owned(),
        r#"{"email":"no-at.example.test","password":"a sufficiently long password"}"#.to_owned(),
        r#"{"email":"two@@example.test","password":"a sufficiently long password"}"#.to_owned(),
        r#"{"email":"@example.test","password":"a sufficiently long password"}"#.to_owned(),
        r#"{"password":"a sufficiently long password"}"#.to_owned(),
        r#"{"email":"missing-password@example.test"}"#.to_owned(),
        r#"{"email":"malformed@example.test","password":"a sufficiently long password""#.to_owned(),
    ];

    for body in cases {
        let response = post_user(app.clone(), &body).await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let response_body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let response_text = String::from_utf8(response_body.to_vec()).unwrap();
        assert!(!response_text.contains("valid@example.test"));
        assert!(!response_text.contains("a sufficiently long password"));
        assert!(!response_text.contains("bad email"));
    }

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn user_registration_database_errors_are_generic(pool: PgPool) {
    pool.close().await;
    let app = create_router(pool);
    let response = post_user(
        app,
        r#"{"email":"private@example.test","password":"a sufficiently long password"}"#,
    )
    .await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let response_text = String::from_utf8(body.to_vec()).unwrap();
    assert!(!response_text.contains("private@example.test"));
    assert!(!response_text.contains("a sufficiently long password"));
    assert!(!response_text.contains("argon2"));
    assert_eq!(response_text, "Registration failed");
}

#[sqlx::test(migrations = "./migrations")]
async fn user_registration_rejects_request_bodies_over_4_kb(pool: PgPool) {
    let app = create_router(pool.clone());
    let body = format!(
        r#"{{"email":"large@example.test","password":"{}"}}"#,
        "p".repeat(4090)
    );
    let response = post_user(app, &body).await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let response_body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert!(
        !String::from_utf8(response_body.to_vec())
            .unwrap()
            .contains("large@example.test")
    );

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
