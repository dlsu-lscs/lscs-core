//! The web server: its settings, routes and error answers.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{Method, StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;
use tower_http::cors::CorsLayer;
use tower_http::timeout::TimeoutLayer;
use url::Url;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::{apps, auth, deputies, directory, history, imports, logs, people, tools};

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

#[derive(OpenApi)]
#[openapi(
    info(title = "LSCS Core", description = "Members, officers, and who has which role in each tool."),
    modifiers(&SignIn),
)]
struct Description;

struct SignIn;
impl Modify for SignIn {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let cookie = ApiKeyValue::with_description(auth::SESSION, "Set by signing in with Google");
        let key = HttpBuilder::new()
            .scheme(HttpAuthScheme::Bearer)
            .description(Some("A tool's key. Send it only from the tool's server."))
            .build();
        let components = openapi.components.get_or_insert_default();
        components.add_security_scheme("session", SecurityScheme::ApiKey(ApiKey::Cookie(cookie)));
        components.add_security_scheme("key", SecurityScheme::Http(key));
    }
}

/// Everything another program can call. Adding a route here also adds it to openapi.json.
fn routes() -> OpenApiRouter<App> {
    OpenApiRouter::with_openapi(Description::openapi())
        .routes(routes!(tools::members))
        .routes(routes!(tools::member))
        .routes(routes!(tools::committees))
        .routes(routes!(apps::list, apps::add))
        .routes(routes!(apps::change, apps::remove))
        .routes(routes!(apps::add_key))
        .routes(routes!(apps::revoke_key))
        .routes(routes!(apps::add_role))
        .routes(routes!(apps::remove_role))
        .routes(routes!(apps::add_rule))
        .routes(routes!(apps::remove_rule))
        .routes(routes!(apps::give_role))
        .routes(routes!(apps::take_role))
        .routes(routes!(apps::access))
        .routes(routes!(directory::show))
        .routes(routes!(directory::catalog))
        .routes(routes!(people::find))
        .routes(routes!(people::details))
        .routes(routes!(people::correct_email))
        .routes(routes!(people::add_position))
        .routes(routes!(people::end_position))
        .routes(routes!(history::list))
        .routes(routes!(logs::list))
        .routes(routes!(auth::me))
        .routes(routes!(auth::logout))
        .routes(routes!(deputies::list, deputies::add))
        .routes(routes!(deputies::remove))
        .routes(routes!(imports::list))
        .merge(
            OpenApiRouter::new()
                .routes(routes!(imports::import))
                .layer(DefaultBodyLimit::max(imports::LARGEST)),
        )
}

/// The contents of openapi.json.
pub fn openapi() -> Result<String, serde_json::Error> {
    Ok(routes().into_openapi().to_pretty_json()? + "\n")
}

pub fn router(app: App) -> Router {
    let web = app.config.web_url.origin().ascii_serialization();
    let cors = CorsLayer::new()
        .allow_origin(
            web.parse::<axum::http::HeaderValue>()
                .expect("a valid origin"),
        )
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE]);
    Router::from(routes())
        .route("/health", get(health))
        .route("/auth/google/login", get(auth::login))
        .route("/auth/google/callback", get(auth::callback))
        .fallback(async || Problem::new(StatusCode::NOT_FOUND, "There's nothing here."))
        .layer(cors)
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            Duration::from_secs(20),
        ))
        .layer(from_fn_with_state(app.clone(), logs::record))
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

#[derive(Serialize, ToSchema)]
pub struct ErrorAnswer {
    /// What went wrong, in words that can be shown to people.
    error: String,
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
        let answer = ErrorAnswer {
            error: self.message,
        };
        (self.status, Json(answer)).into_response()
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
