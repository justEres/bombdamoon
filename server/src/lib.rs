//! Gemeinsamer Rust-Webserver für statische Dateien, Windows-Download und
//! Leaderboard. API und Frontend haben denselben Origin, kein CORS nötig.
mod db;
pub mod model;
#[cfg(test)]
mod tests;

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Query, State},
    http::{HeaderValue, Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
pub use db::Database;
use model::*;
use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use tower_http::{
    compression::{
        CompressionLayer,
        predicate::{DefaultPredicate, Predicate},
    },
    services::ServeDir,
};

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}
impl ApiError {
    fn bad(message: &str) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }
    fn conflict(message: &str) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            message: message.into(),
        }
    }
    fn too_many() -> Self {
        Self {
            status: StatusCode::TOO_MANY_REQUESTS,
            message: "Zu viele offene Partien. Bitte später erneut versuchen.".into(),
        }
    }
    fn internal() -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: "Serverfehler. Bitte später erneut versuchen.".into(),
        }
    }
}
impl From<rusqlite::Error> for ApiError {
    fn from(error: rusqlite::Error) -> Self {
        eprintln!("Leaderboard-Datenbank: {error}");
        Self::internal()
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(serde_json::json!({"error":self.message}))).into_response()
    }
}
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}

pub fn router(db: Database, public: PathBuf) -> Router {
    let api = Router::new()
        .route("/runs", post(start_run))
        .route("/leaderboard", get(leaderboard).post(submit_score))
        .fallback(|| async {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error":"API-Pfad nicht gefunden."})),
            )
        })
        .layer(DefaultBodyLimit::max(4096));
    Router::new()
        .route("/healthz", get(|| async { "ok\n" }))
        .nest("/api", api)
        .fallback_service(ServeDir::new(public).precompressed_gzip())
        .with_state(db)
        .layer(middleware::from_fn(response_headers))
        .layer(
            CompressionLayer::new()
                .gzip(true)
                .compress_when(DefaultPredicate::new().and(
                    |_, _, headers: &axum::http::HeaderMap, _: &axum::http::Extensions| {
                        !headers.contains_key(header::CONTENT_DISPOSITION)
                    },
                )),
        )
}
async fn start_run(
    State(db): State<Database>,
    Json(input): Json<StartRun>,
) -> Result<(StatusCode, Json<StartedRun>), ApiError> {
    Ok((StatusCode::CREATED, Json(db.start(input, now_ms()).await?)))
}
async fn submit_score(
    State(db): State<Database>,
    Json(input): Json<SubmitScore>,
) -> Result<(StatusCode, Json<Entry>), ApiError> {
    Ok((StatusCode::CREATED, Json(db.submit(input, now_ms()).await?)))
}
async fn leaderboard(
    State(db): State<Database>,
    Query(query): Query<BoardQuery>,
) -> Result<Json<Board>, ApiError> {
    Ok(Json(db.board(query).await?))
}
async fn response_headers(request: Request<Body>, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let mut response = next.run(request).await;
    let h = response.headers_mut();
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    // Desktop-Links tragen einen einmaligen Token; nie an andere Origins weitergeben.
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    let cache = if path == "/healthz"
        || path == "/"
        || path.ends_with(".html")
        || path.starts_with("/api/")
        || path.starts_with("/downloads/")
    {
        "no-store"
    } else {
        "public, max-age=3600"
    };
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    if path == "/downloads/bombdamoon.exe" && response.status().is_success() {
        response.headers_mut().insert(
            header::CONTENT_DISPOSITION,
            HeaderValue::from_static("attachment; filename=\"bombdamoon.exe\""),
        );
    }
    response
}
