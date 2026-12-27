//! Finding people, correcting an email, and changing one officer's position during the year. Only
//! for directory admins.
//!
//! The next import still goes by its file, so the file needs these changes too.

use std::collections::BTreeSet;

use anyhow::Result;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::Actor;
use crate::deputies;
use crate::officers::{self, NewOfficer, end_appointment};
use crate::roles::{Before, Effect, Options};
use crate::sheet::is_dlsu;
use crate::years::{self, today};

const MOST_FOUND: i64 = 20;

// --- Finding people -------------------------------------------------------

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Search {
    /// Part of a name or email, at least 2 characters
    search: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Person {
    id: Uuid,
    full_name: String,
    email: String,
    /// The name of their highest position. Empty for regular members.
    position_name: Option<String>,
}

/// Find current members and officers by name or email
///
/// Returns 20 at most.
#[utoipa::path(
    get,
    path = "/people",
    operation_id = "find_people",
    tag = "People",
    security(("session" = [])),
    params(Search),
    responses(
        (status = 200, body = Vec<Person>),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
    ),
)]
pub async fn find(
    State(app): State<App>,
    actor: Actor,
    Query(Search { search }): Query<Search>,
) -> Result<Json<Vec<Person>>, Problem> {
    actor.require_admin("search for people")?;
    let search = search.trim().to_lowercase();
    if search.chars().count() < 2 {
        return Ok(Json(Vec::new()));
    }
    // strpos, so % and _ in a search are ordinary characters.
    let people = sqlx::query_as(
        "select p.id, p.full_name, p.email,
                (select o.name from appointments a join positions o on o.code = a.position_code
                 where a.person_id = p.id and $2 between a.starts_on and a.ends_on
                 order by o.rank limit 1) as position_name
         from people p
         where (strpos(lower(p.full_name), $1) > 0 or strpos(p.email, $1) > 0)
             and p.id in (select person_id from people_on($2))
         order by p.full_name limit $3",
    )
    .bind(search)
    .bind(today())
    .bind(MOST_FOUND)
    .fetch_all(&app.pool)
    .await?;
    Ok(Json(people))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PersonDetails {
    id: Uuid,
    full_name: String,
    email: String,
    /// Whether they're a member or officer today.
    is_current: bool,
    /// Every position they've had, newest first.
    positions: Vec<Appointment>,
    /// Their roles today, in every tool.
    roles: Vec<ToolRole>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Appointment {
    id: Uuid,
    position: String,
    position_name: String,
    division: Option<String>,
    committee: Option<String>,
    committee_name: Option<String>,
    area_name: Option<String>,
    officer_year: String,
    starts_on: NaiveDate,
    /// The last day they hold it.
    ends_on: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct ToolRole {
    app: String,
    role: String,
}

/// One person's positions, and their roles in every tool
#[utoipa::path(
    get,
    path = "/people/{person}",
    operation_id = "get_person",
    tag = "People",
    security(("session" = [])),
    params(("person" = Uuid, Path)),
    responses(
        (status = 200, body = PersonDetails),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
    ),
)]
pub async fn details(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<Json<PersonDetails>, Problem> {
    actor.require_admin("see other people")?;
    let person: Option<(String, String, bool)> = sqlx::query_as(
        "select full_name, email, id in (select person_id from people_on($2))
         from people where id = $1",
    )
    .bind(id)
    .bind(today())
    .fetch_optional(&app.pool)
    .await?;
    let Some((full_name, email, is_current)) = person else {
        return Err(nobody());
    };
    let positions = sqlx::query_as(
        "select a.id, a.position_code as position, o.name as position_name,
                a.division_code as division, a.committee_code as committee,
                c.name as committee_name, r.name as area_name, y.name as officer_year,
                a.starts_on, a.ends_on
         from appointments a
         join positions o on o.code = a.position_code
         join officer_years y on y.id = a.officer_year_id
         left join committees c on c.code = a.committee_code
         left join areas r on r.code = a.area_code
         where a.person_id = $1 order by a.ends_on desc, o.rank",
    )
    .bind(id)
    .fetch_all(&app.pool)
    .await?;
    let roles = sqlx::query_as(
        "select distinct a.name as app, r.role_code as role
         from roles_on($2) r join apps a on a.id = r.app_id
         where r.person_id = $1 order by a.name, r.role_code",
    )
    .bind(id)
    .bind(today())
    .fetch_all(&app.pool)
    .await?;
    Ok(Json(PersonDetails {
        id,
        full_name,
        email,
        is_current,
        positions,
        roles,
    }))
}

// --- Correcting an email --------------------------------------------------

#[derive(Deserialize, ToSchema)]
pub struct NewEmail {
    #[schema(example = "ana_lee@dlsu.edu.ph")]
    email: String,
}

/// Correct someone's email
///
/// They keep their `id`, positions and roles, and sign in with the new email. This signs them out
/// everywhere, because the old one could belong to someone else.
#[utoipa::path(
    put,
    path = "/people/{person}/email",
    operation_id = "correct_email",
    tag = "People",
    security(("session" = [])),
    params(("person" = Uuid, Path)),
    request_body = NewEmail,
    responses(
        (status = 204, description = "Corrected"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin, or themselves", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 409, description = "Someone else has that email", body = ErrorAnswer),
        (status = 422, description = "Not a DLSU email, or it's the same", body = ErrorAnswer),
    ),
)]
pub async fn correct_email(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(new): Json<NewEmail>,
) -> Result<StatusCode, Problem> {
    actor.require_admin("correct an email")?;
    if id == actor.id {
        return Err(Problem::new(
            StatusCode::FORBIDDEN,
            "You can't correct your own email. Ask another directory admin.",
        ));
    }
    let email = new.email.trim().to_lowercase();
    let refused = |message| Problem::new(StatusCode::UNPROCESSABLE_ENTITY, message);
    if !is_dlsu(&email) {
        return Err(refused("The email has to end in @dlsu.edu.ph."));
    }
    let mut tx = app.pool.begin().await?;
    let old: Option<String> =
        sqlx::query_scalar("select email from people where id = $1 for update")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let old = old.ok_or_else(nobody)?;
    if old == email {
        return Err(refused("That's already their email."));
    }
    sqlx::query("update people set email = $2 where id = $1")
        .bind(id)
        .bind(&email)
        .execute(&mut *tx)
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(e) if e.is_unique_violation() => Problem::new(
                StatusCode::CONFLICT,
                "Someone else in LSCS Core already has that email.",
            ),
            _ => error.into(),
        })?;
    sqlx::query("delete from sessions where person_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let detail = format!("{old} to {email}");
    record(&mut tx, &actor, "email_corrected", id, &detail).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

fn nobody() -> Problem {
    Problem::new(StatusCode::NOT_FOUND, "There's no person like that.")
}

// --- Changing one officer -------------------------------------------------

#[derive(Deserialize, ToSchema)]
pub struct NewPosition {
    email: String,
    /// Only needed for someone who isn't in LSCS Core yet
    full_name: Option<String>,
    #[schema(example = "VP")]
    position: String,
    /// Only EVPs need it
    division: Option<String>,
    #[schema(example = "SI")]
    committee: Option<String>,
    area: Option<String>,
    /// The IDs of positions that end when this one starts, such as the one they had before and the
    /// one of the person they're replacing
    #[serde(default)]
    ends: BTreeSet<Uuid>,
}

/// Give someone a position, starting today
///
/// Deputy VPs are set with `/deputies` instead.
#[utoipa::path(
    post,
    path = "/positions",
    operation_id = "add_position",
    tag = "People",
    security(("session" = [])),
    params(Options),
    request_body = NewPosition,
    responses(
        (status = 200, description = "A preview", body = Effect),
        (status = 201, body = Effect),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin, or themselves", body = ErrorAnswer),
        (status = 404, description = "A position to end isn't there", body = ErrorAnswer),
        (status = 422, description = "The position or place is wrong, or they already have it", body = ErrorAnswer),
    ),
)]
pub async fn add_position(
    State(app): State<App>,
    actor: Actor,
    Query(options): Query<Options>,
    Json(new): Json<NewPosition>,
) -> Result<(StatusCode, Json<Effect>), Problem> {
    actor.require_admin("change positions")?;
    let mut tx = app.pool.begin().await?;
    officers::lock(&mut tx).await?;
    let before = Before::load(&mut tx, today()).await?;

    let email = new.email.trim().to_lowercase();
    if email == actor.email {
        return Err(their_own());
    }
    let mut left = BTreeSet::new();
    for id in new.ends {
        left.insert(end(&mut tx, &actor, id).await?);
    }
    let year = years::find(&mut tx, None, today()).await?;
    let officer = NewOfficer {
        full_name: new.full_name.as_deref().unwrap_or_default(),
        email: &email,
        position: &new.position,
        division: new.division.as_deref().unwrap_or_default(),
        committee: new.committee.as_deref().unwrap_or_default(),
        area: new.area.as_deref().unwrap_or_default(),
    };
    let started = officers::start(&mut tx, officer, &year, today()).await?;
    let (id, person) = started.map_err(|problems| {
        let mut message = problems.join(" ");
        if let Some(first) = message.get(..1) {
            let first = first.to_uppercase();
            message.replace_range(..1, &first);
        }
        Problem::new(StatusCode::UNPROCESSABLE_ENTITY, message)
    })?;
    let (title, crowded) = describe(&mut tx, id).await?;
    for person in &left {
        deputies::end_without_base(&mut tx, &actor, *person, today()).await?;
    }
    record(&mut tx, &actor, "officer_added", person, &title).await?;

    let mut effect = before.compare(&mut tx, today()).await?;
    effect.warnings.extend(crowded);
    for person in left {
        effect.warnings.extend(leaving(&mut tx, person).await?);
    }
    if options.preview {
        tx.rollback().await?;
        return Ok((StatusCode::OK, Json(effect)));
    }
    tx.commit().await?;
    (effect.id, effect.saved) = (Some(id), true);
    Ok((StatusCode::CREATED, Json(effect)))
}

/// End someone's position today
///
/// If they were also a deputy because of it, that ends too.
#[utoipa::path(
    delete,
    path = "/positions/{position}",
    operation_id = "end_position",
    tag = "People",
    security(("session" = [])),
    params(("position" = Uuid, Path), Options),
    responses(
        (status = 200, body = Effect),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin, or themselves", body = ErrorAnswer),
        (status = 404, description = "Not found, or it already ended", body = ErrorAnswer),
        (status = 422, description = "It's a Deputy VP position", body = ErrorAnswer),
    ),
)]
pub async fn end_position(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Query(options): Query<Options>,
) -> Result<Json<Effect>, Problem> {
    actor.require_admin("change positions")?;
    let mut tx = app.pool.begin().await?;
    officers::lock(&mut tx).await?;
    let before = Before::load(&mut tx, today()).await?;
    let person = end(&mut tx, &actor, id).await?;
    deputies::end_without_base(&mut tx, &actor, person, today()).await?;

    let mut effect = before.compare(&mut tx, today()).await?;
    effect.warnings.extend(leaving(&mut tx, person).await?);
    if options.preview {
        tx.rollback().await?;
    } else {
        tx.commit().await?;
        effect.saved = true;
    }
    Ok(Json(effect))
}

/// Ends and records one position, and returns whose it was.
async fn end(db: &mut PgConnection, actor: &Actor, id: Uuid) -> Result<Uuid, Problem> {
    let found: Option<(Uuid, String, NaiveDate)> = sqlx::query_as(
        "select person_id, position_code, starts_on from appointments
         where id = $1 and ends_on >= $2",
    )
    .bind(id)
    .bind(today())
    .fetch_optional(&mut *db)
    .await?;
    let Some((person, position, starts_on)) = found else {
        return Err(Problem::new(
            StatusCode::NOT_FOUND,
            "There's no position like that, or it already ended.",
        ));
    };
    if person == actor.id {
        return Err(their_own());
    }
    if position == "DVP" {
        return Err(Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Deputy VPs are changed on the Deputies page.",
        ));
    }
    let (title, _) = describe(db, id).await?;
    end_appointment(db, id, starts_on, today()).await?;
    record(db, actor, "officer_removed", person, &title).await?;
    Ok(person)
}

fn their_own() -> Problem {
    Problem::new(
        StatusCode::FORBIDDEN,
        "You can't change your own position. Ask another directory admin.",
    )
}

/// The position in words, and a warning if more people have it than usual.
async fn describe(db: &mut PgConnection, id: Uuid) -> Result<(String, Option<String>)> {
    let (title, usual, holders): (String, Option<i16>, i64) = sqlx::query_as(
        "select o.name || coalesce(', ' || coalesce(c.name, d.name), ''), o.usual_holders,
                (select count(*) from appointments b
                 where b.position_code = a.position_code and $2 between b.starts_on and b.ends_on
                     and b.division_code is not distinct from a.division_code
                     and b.committee_code is not distinct from a.committee_code)
         from appointments a
         join positions o on o.code = a.position_code
         left join divisions d on d.code = a.division_code
         left join committees c on c.code = a.committee_code
         where a.id = $1",
    )
    .bind(id)
    .bind(today())
    .fetch_one(db)
    .await?;
    let warning = usual
        .filter(|usual| holders > i64::from(*usual))
        .map(|usual| format!("{holders} people are now {title}. The usual is {usual}."));
    Ok((title, warning))
}

/// Holding a position makes someone a member, so ending their only one can end that too.
async fn leaving(db: &mut PgConnection, person: Uuid) -> Result<Option<String>> {
    let gone: Option<String> = sqlx::query_scalar(
        "select full_name from people
         where id = $1 and id not in (select person_id from people_on($2))",
    )
    .bind(person)
    .bind(today())
    .fetch_optional(db)
    .await?;
    Ok(gone.map(|name| {
        format!("{name} isn't in this year's member list, so tools will no longer count them as part of LSCS.")
    }))
}

async fn record(
    db: &mut PgConnection,
    actor: &Actor,
    action: &str,
    person: Uuid,
    detail: &str,
) -> Result<()> {
    sqlx::query(
        "insert into audit_log (actor_id, action, person_id, detail) values ($1, $2, $3, $4)",
    )
    .bind(actor.id)
    .bind(action)
    .bind(person)
    .bind(detail)
    .execute(db)
    .await?;
    Ok(())
}
