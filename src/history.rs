//! Who changed what, and when. Only for directory admins.

use axum::Json;
use axum::extract::{Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::Actor;

const PAGE: i64 = 50;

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
    /// Such as deputy_added, officers_imported or role_given.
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
