use axum::{
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Json, Router,
};
use serde_json::json;

use crate::report;
use crate::types::Fixture;

static INDEX_HTML: &str = include_str!("../static/index.html");

pub async fn run_server(port: u16) {
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/build", post(build))
        .route("/", get(index));

    let addr = format!("127.0.0.1:{}", port);
    println!("http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");
    axum::serve(listener, app).await.expect("Server error");
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({"ok": true}))
}

async fn build(
    payload: Result<Json<Fixture>, JsonRejection>,
) -> (StatusCode, Json<serde_json::Value>) {
    let fixture = match payload {
        Ok(Json(f)) => f,
        Err(e) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "ok": false,
                    "error": {
                        "code": "INVALID_FIXTURE",
                        "message": e.body_text()
                    }
                })),
            );
        }
    };

    match report::build_report(&fixture) {
        Ok(json_str) => {
            let val: serde_json::Value = serde_json::from_str(&json_str).unwrap_or_default();
            (StatusCode::OK, Json(val))
        }
        Err(err) => {
            let val = serde_json::to_value(&err).unwrap_or_default();
            (StatusCode::UNPROCESSABLE_ENTITY, Json(val))
        }
    }
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}
