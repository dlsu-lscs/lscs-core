//! Who changed what, and when. Every change is recorded here, and only directory admins see them.

use axum::Json;
use axum::extract::{Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::Actor;

const PAGE: i64 = 50;

/// What a change was about. The database checks that each action has what it needs.
#[derive(Default)]
pub struct About<'a> {
    pub person: Option<Uuid>,
    pub committee: Option<&'a str>,
    pub officer_year: Option<Uuid>,
    /// The tool's name, so this outlasts the tool.
    pub app: Option<&'a str>,
    pub detail: Option<&'a str>,
}

/// Records a change. Use the same transaction as the change, so there's never one without the other.
///
/// A new action also needs a migration for `audit_log_action_check`, and words in the web app's
/// `describeChange.ts`.
pub async fn record(
    db: &mut PgConnection,
    actor: &Actor,
    action: &str,
    about: About<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into audit_log
            (actor_id, action, person_id, committee_code, officer_year_id, app_name, detail)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(actor.id)
    .bind(action)
    .bind(about.person)
    .bind(about.committee)
    .bind(about.officer_year)
    .bind(about.app)
    .bind(about.detail)
    .execute(db)
    .await?;
    Ok(())
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Filter {
    /// For the next page: the `id` of the last change you have
    before: Option<i64>,
    /// Only changes about this person
    person_id: Option<Uuid>,
    /// Only changes to the app with this name
    app: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Event {
    id: i64,
    at: DateTime<Utc>,
    /// Who did it.
    actor_name: String,
    /// Such as deputy_added, email_corrected or role_given.
    action: String,
    /// Who it was about.
    person_name: Option<String>,
    app_name: Option<String>,
    committee_name: Option<String>,
    officer_year: Option<String>,
    detail: Option<String>,
}

/// The changes made in LSCS Core, newest first
///
/// Returns 50 at a time.
#[utoipa::path(
    get,
    path = "/history",
    operation_id = "list_history",
    tag = "History",
    security(("session" = [])),
    params(Filter),
    responses(
        (status = 200, body = Vec<Event>),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
    ),
)]
pub async fn list(
    State(app): State<App>,
    actor: Actor,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Event>>, Problem> {
    actor.require_admin("see the history")?;
    let events = sqlx::query_as(
        "select l.id, l.at, a.full_name as actor_name, l.action, p.full_name as person_name,
                l.app_name, c.name as committee_name, y.name as officer_year, l.detail
         from audit_log l
         join people a on a.id = l.actor_id
         left join people p on p.id = l.person_id
         left join committees c on c.code = l.committee_code
         left join officer_years y on y.id = l.officer_year_id
         where ($1::bigint is null or l.id < $1)
             and ($2::uuid is null or l.person_id = $2)
             and ($3::text is null or l.app_name = $3)
         order by l.id desc limit $4",
    )
    .bind(filter.before)
    .bind(filter.person_id)
    .bind(filter.app)
    .bind(PAGE)
    .fetch_all(&app.pool)
    .await?;
    Ok(Json(events))
}
