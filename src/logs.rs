//! A log of requests, without anyone's name, email or key.
//!
//! Every request gets a line in the server's own log. The ones from tools, and anything refused or
//! failed, are also saved for 30 days so directory admins can see them.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use anyhow::Result;
use axum::Json;
use axum::extract::{MatchedPath, Query, Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::{IntoParams, ToSchema};

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::Actor;

const PAGE: i64 = 100;

/// Where a request came from, and why it was refused.
type Noted = (String, Option<String>);

/// What a request's own code adds to its log line. Never put a name, email or key in it.
#[derive(Clone, Default)]
pub struct Note(Arc<Mutex<Option<Noted>>>);

impl Note {
    /// `source` is the tool's name, or what was being tried.
    pub fn set(&self, source: &str, refused_because: Option<&str>) {
        let note = (source.to_owned(), refused_because.map(str::to_owned));
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(note);
    }

    fn take(&self) -> Option<Noted> {
        let mut note = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        note.take()
    }
}

/// Runs around every request.
pub async fn record(State(app): State<App>, mut request: Request, next: Next) -> Response {
    let note = Note::default();
    request.extensions_mut().insert(note.clone());
    let method = request.method().clone();
    // The route, not the address: searches and IDs stay out of the log.
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map_or("(unknown address)", MatchedPath::as_str)
        .to_owned();
    let start = Instant::now();
    let response = next.run(request).await;

    let status = response.status();
    let is_noise = method == Method::OPTIONS || (route == "/health" && status.is_success());
    if is_noise {
        return response;
    }
    let ms = i32::try_from(start.elapsed().as_millis()).unwrap_or(i32::MAX);
    let note = note.take();
    let (source, reason) = note.clone().unwrap_or_else(|| ("Web".to_owned(), None));
    let refused = reason.as_deref().map(|r| format!(" ({r})"));
    tracing::info!(
        "{} {method} {route} {} {ms}ms{}",
        // An app's name can't add lines of its own.
        source.escape_debug(),
        status.as_u16(),
        refused.unwrap_or_default().escape_debug()
    );
    if note.is_some() || status.is_server_error() {
        let request = format!("{method} {route}");
        let saving = save(&app.pool, &source, &request, status.as_u16(), reason, ms);
        // The answer shouldn't wait long for this if the database is having trouble.
        match tokio::time::timeout(Duration::from_secs(1), saving).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::error!("Couldn't save the log: {error:#}"),
            Err(_) => tracing::error!("Couldn't save the log in time"),
        }
    }
    response
}

async fn save(
    pool: &PgPool,
    source: &str,
    request: &str,
    status: u16,
    reason: Option<String>,
    ms: i32,
) -> Result<()> {
    sqlx::query("delete from request_log where minute < now() - interval '30 days'")
        .execute(pool)
        .await?;
    sqlx::query(
        "insert into request_log (source, request, status, reason, slowest_ms)
         values ($1, $2, $3, $4, $5)
         on conflict on constraint request_log_minute do update set
             times = request_log.times + 1,
             slowest_ms = greatest(request_log.slowest_ms, excluded.slowest_ms)",
    )
    .bind(source)
    .bind(request)
    .bind(i16::try_from(status)?)
    .bind(reason)
    .bind(ms)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Filter {
    /// For the next page: the `id` of the last line you have
    before: Option<i64>,
    /// Only this tool's requests, by its name
    source: Option<String>,
    /// Only requests that were refused or failed
    #[serde(default)]
    problems: bool,
}

/// The same request, as often as it was made within one minute
#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Line {
    id: i64,
    minute: DateTime<Utc>,
    /// The tool's name, or "Unknown key", "Sign-in" or "Web".
    source: String,
    #[schema(example = "GET /members")]
    request: String,
    status: i16,
    /// Why it was refused.
    reason: Option<String>,
    times: i32,
    slowest_ms: i32,
}

/// What tools asked for in the last 30 days, and what was refused or failed
///
/// Newest first, 100 at a time.
#[utoipa::path(
    get,
    path = "/logs",
    operation_id = "list_logs",
    tag = "History",
    security(("session" = [])),
    params(Filter),
    responses(
        (status = 200, body = Vec<Line>),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
    ),
)]
pub async fn list(
    State(app): State<App>,
    actor: Actor,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Line>>, Problem> {
    actor.require_admin("see the logs")?;
    let lines = sqlx::query_as(
        "select id, minute, source, request, status, reason, times, slowest_ms from request_log
         where ($1::bigint is null or id < $1)
             and ($2::text is null or source = $2)
             and (not $3 or reason is not null or status >= 400)
         order by id desc limit $4",
    )
    .bind(filter.before)
    .bind(filter.source)
    .bind(filter.problems)
    .bind(PAGE)
    .fetch_all(&app.pool)
    .await?;
    Ok(Json(lines))
}
