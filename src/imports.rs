//! Importing the officer and member lists from the web app. Only for directory admins.

use axum::Json;
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::Actor;
use crate::years::{self, today};
use crate::{members, officers};

/// The largest file accepted. The whole CSO database is well under this.
pub const LARGEST: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum List {
    Officers,
    Members,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Options {
    /// The calendar year that the officer year starts in, such as 2026.
    first_year: i32,
    /// Save the changes. Without it, this only shows what would change.
    #[serde(default)]
    confirm: bool,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct YearChoice {
    first_year: i32,
    name: String,
    /// How many people hold a position in it so far.
    officers: i64,
    members: i64,
}

#[derive(Debug, Default, Serialize, ToSchema)]
pub struct ImportResult {
    saved: bool,
    /// Mistakes to fix in the file. If there are any, nothing is saved.
    problems: Vec<String>,
    /// Allowed, but worth checking.
    warnings: Vec<String>,
    /// Officers only.
    changes: Vec<ImportChange>,
    /// Members only.
    new_members: u64,
    /// Members only.
    already_members: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportChange {
    /// Such as "Starts" or "Ends today".
    what: String,
    detail: String,
}

fn require_admin(actor: &Actor) -> Result<(), Problem> {
    if actor.is_directory_admin() {
        return Ok(());
    }
    Err(Problem::new(
        StatusCode::FORBIDDEN,
        "Only the President, EVPs, and the Technology VPs and their deputies can import lists.",
    ))
}

/// This officer year and the next one, by the calendar year they start in.
fn choices(today: NaiveDate) -> [i32; 2] {
    let this_year = today.year() - i32::from(today.month() < years::FIRST_MONTH);
    [this_year, this_year + 1]
}

/// The officer years that lists can be imported to
#[utoipa::path(
    get,
    path = "/imports",
    operation_id = "import_years",
    tag = "Imports",
    security(("session" = [])),
    responses(
        (status = 200, body = Vec<YearChoice>),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
    ),
)]
pub async fn list(State(app): State<App>, actor: Actor) -> Result<Json<Vec<YearChoice>>, Problem> {
    require_admin(&actor)?;
    let years = sqlx::query_as(
        "select first_year, coalesce(y.name, 'AY ' || first_year || '-' || first_year + 1) as name,
                (select count(distinct person_id) from appointments a
                 where a.officer_year_id = y.id and a.ends_on >= $2) as officers,
                (select count(*) from memberships m where m.officer_year_id = y.id) as members
         from unnest($1::int[]) as first_year
         left join officer_years y on make_date(first_year, $3, 1) between y.starts_on and y.ends_on
         order by first_year",
    )
    .bind(choices(today()).as_slice())
    .bind(today())
    .bind(years::FIRST_MONTH as i32)
    .fetch_all(&app.pool)
    .await?;
    Ok(Json(years))
}

/// Check a list, or save it
///
/// Officers: the file is the whole list, so anyone missing from it loses their position.
/// Members: this only adds people.
#[utoipa::path(
    post,
    path = "/imports/{list}",
    operation_id = "import_list",
    tag = "Imports",
    security(("session" = [])),
    params(("list" = List, Path), Options),
    request_body(content = String, content_type = "text/csv"),
    responses(
        (status = 200, body = ImportResult),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 413, description = "The file is too big", body = ErrorAnswer),
        (status = 422, description = "The file can't be used", body = ErrorAnswer),
    ),
)]
pub async fn import(
    State(app): State<App>,
    actor: Actor,
    Path(list): Path<List>,
    Query(options): Query<Options>,
    file: Result<Bytes, BytesRejection>,
) -> Result<Json<ImportResult>, Problem> {
    require_admin(&actor)?;
    let file = file.map_err(|rejection| match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => Problem::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "That file is too big. Export just the one tab as a CSV.",
        ),
        status => Problem::new(status, "The file didn't arrive. Please try again."),
    })?;
    if !choices(today()).contains(&options.first_year) {
        return Err(Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Choose this officer year or the next one.",
        ));
    }
    Ok(Json(
        run(&app, &actor, list, &options, &file)
            .await
            .map_err(explain)?,
    ))
}

/// Everything happens in one transaction, which is only kept if they confirmed.
async fn run(
    app: &App,
    actor: &Actor,
    list: List,
    options: &Options,
    file: &[u8],
) -> anyhow::Result<ImportResult> {
    let mut tx = app.pool.begin().await?;
    let year = years::find_or_add(&mut tx, options.first_year).await?;
    let mut result = ImportResult {
        saved: options.confirm,
        ..Default::default()
    };
    let action = match list {
        List::Officers => {
            match officers::apply(&mut tx, file, &year, today(), Some(&actor.email)).await? {
                Err(problems) => result.problems = problems,
                Ok(applied) => {
                    result.warnings = applied.warnings;
                    result.changes = applied.changes.iter().map(describe).collect();
                }
            }
            "officers_imported"
        }
        List::Members => {
            match members::apply(&mut tx, file, &year).await? {
                Err(problems) => result.problems = problems,
                Ok(applied) => {
                    result.new_members = applied.added;
                    result.already_members = applied.already_members;
                }
            }
            "members_imported"
        }
    };
    if !result.problems.is_empty() || !options.confirm {
        result.saved = false;
        tx.rollback().await?;
        return Ok(result);
    }
    if !result.changes.is_empty() || result.new_members > 0 {
        sqlx::query(
            "insert into audit_log (actor_id, action, officer_year_id) values ($1, $2, $3)",
        )
        .bind(actor.id)
        .bind(action)
        .bind(year.id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(result)
}

fn describe(change: &officers::Change) -> ImportChange {
    let (what, detail) = change.parts();
    ImportChange {
        what: what.to_owned(),
        detail,
    }
}

/// The imports explain what's wrong with a file. Only database errors are ours to look into.
fn explain(error: anyhow::Error) -> Problem {
    if error.is::<sqlx::Error>() {
        return error.into();
    }
    Problem::new(StatusCode::UNPROCESSABLE_ENTITY, error.to_string())
}
