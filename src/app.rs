//! The web server: its settings, routes and error answers.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;
use sqlx::PgPool;
use tower_http::cors::CorsLayer;
use tower_http::timeout::TimeoutLayer;
use url::Url;

use crate::{auth, deputies};

pub const GOOGLE: &str = "https://accounts.google.com";

pub struct Config {
    pub google_client_id: String,
    pub google_client_secret: String,
    /// Always `GOOGLE`, except in tests.
    pub google_issuer: String,
    /// Where this server is reached, such as https://core.api.example.org
    pub api_url: Url,
    /// Where the web app is reached. The only site allowed to use someone's sign-in.
    pub web_url: Url,
}

#[derive(Clone)]
pub struct App {
    pub pool: PgPool,
    pub config: Arc<Config>,
}

pub fn router(app: App) -> Router {
    let web = app.config.web_url.origin().ascii_serialization();
    let cors = CorsLayer::new()
        .allow_origin(
            web.parse::<axum::http::HeaderValue>()
                .expect("a valid origin"),
        )
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE]);
    Router::new()
        .route("/health", get(health))
        .route("/auth/google/login", get(auth::login))
        .route("/auth/google/callback", get(auth::callback))
        .route("/auth/me", get(auth::me))
        .route("/auth/logout", post(auth::logout))
        .route("/deputies", get(deputies::list).post(deputies::add))
        .route(
            "/deputies/{committee}/{person_id}",
            delete(deputies::remove),
        )
        .fallback(async || Problem::new(StatusCode::NOT_FOUND, "There's nothing here."))
        .layer(cors)
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            Duration::from_secs(20),
        ))
        .with_state(app)
}

async fn health(State(app): State<App>) -> Result<&'static str, Problem> {
    sqlx::query("select 1").execute(&app.pool).await?;
    Ok("ok")
}

/// An answer that says what went wrong, in words the web app can show.
#[derive(Debug)]
pub struct Problem {
    pub status: StatusCode,
    pub message: String,
}

impl Problem {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

/// Anything unexpected is logged here, and the browser only gets a general message.
impl<E: Into<anyhow::Error>> From<E> for Problem {
    fn from(error: E) -> Self {
        tracing::error!("{:#}", error.into());
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Something went wrong on our side.",
        )
    }
}
