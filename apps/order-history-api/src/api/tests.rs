//! Kiểm thử tầng HTTP end-to-end (router + middleware + extractor + Swagger)
//! với repository in-memory — không cần Cassandra.

use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{header, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use crate::config::Config;
use crate::services::fakes::{
    FakeClusterRepository, InMemoryCustomerRepository, InMemoryOrderRepository,
    InMemoryUserRepository,
};
use crate::state::{AppState, Repositories};

async fn test_app() -> Router {
    let config = Config {
        bind_addr: "127.0.0.1:0".into(),
        cassandra_nodes: vec![],
        keyspace: "order_history".into(),
        consistency: scylla::statement::Consistency::LocalQuorum,
        auth_secret: "test-secret".into(),
        admin_password: "admin123".into(),
        token_ttl_hours: 1,
    };
    let repos = Repositories {
        customers: Arc::new(InMemoryCustomerRepository::default()),
        orders: Arc::new(InMemoryOrderRepository::default()),
        users: Arc::new(InMemoryUserRepository::default()),
        cluster: Arc::new(FakeClusterRepository),
    };
    let state = AppState::from_repositories(repos, &config);
    state
        .users
        .ensure_default_admin(&config.admin_password)
        .await
        .unwrap();
    super::router(state)
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn get(uri: &str, token: Option<&str>) -> Request<Body> {
    let mut b = Request::get(uri);
    if let Some(t) = token {
        b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    b.body(Body::empty()).unwrap()
}

fn post_json(uri: &str, token: Option<&str>, body: Value) -> Request<Body> {
    let mut b = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
    if let Some(t) = token {
        b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    b.body(Body::from(body.to_string())).unwrap()
}

async fn login(app: &Router) -> String {
    let (status, body) = send(
        app,
        post_json(
            "/api/auth/login",
            None,
            json!({"username": "admin", "password": "admin123"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    body["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn health_is_public() {
    let app = test_app().await;
    let (status, body) = send(&app, get("/api/health", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "UP");
}

#[tokio::test]
async fn swagger_document_is_served() {
    let app = test_app().await;
    let (status, body) = send(&app, get("/api-docs/openapi.json", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["paths"]["/api/orders"].is_object());

    let res = app
        .clone()
        .oneshot(get("/swagger-ui/", None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn protected_route_requires_token() {
    let app = test_app().await;
    let (status, body) = send(&app, get("/api/customers", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHORIZED");
}

#[tokio::test]
async fn wrong_password_is_rejected() {
    let app = test_app().await;
    let req = post_json(
        "/api/auth/login",
        None,
        json!({"username": "admin", "password": "sai"}),
    );
    let (status, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn bad_input_returns_json_validation_error() {
    let app = test_app().await;
    let token = login(&app).await;

    let (status, body) = send(&app, get("/api/customers/khong-phai-uuid", Some(&token))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");

    let (status, body) = send(
        &app,
        post_json("/api/customers", Some(&token), json!({"email": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn customer_crud_through_http() {
    let app = test_app().await;
    let token = login(&app).await;
    let input =
        json!({"full_name": "Nguyễn Văn A", "email": "a@example.com", "phone": "0901234567"});

    let (status, created) = send(
        &app,
        post_json("/api/customers", Some(&token), input.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["customer_id"].as_str().unwrap();

    let (status, found) = send(&app, get(&format!("/api/customers/{id}"), Some(&token))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found["email"], "a@example.com");

    let (status, body) = send(&app, post_json("/api/customers", Some(&token), input)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "CONFLICT");
}
