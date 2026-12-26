//! Connected tools: their keys, their roles, and who gets each role. Only for directory admins.
//!
//! Core decides who has a role. The tool decides what the role can do.

use anyhow::Result;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, Days, NaiveDate, Utc};
use openidconnect::CsrfToken;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, Postgres, Transaction};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::{self, Actor};
use crate::roles::{Before, Effect, Options};
use crate::years::today;

/// Makes a leaked key easy to recognize.
const KEY_START: &str = "lscs_";

#[derive(Debug, Serialize, ToSchema)]
pub struct AppDetails {
    id: Uuid,
    name: String,
    /// Whether it may look up regular members, not only officers.
    can_check_members: bool,
    keys: Vec<Key>,
    roles: Vec<Role>,
    rules: Vec<Rule>,
    /// Roles given to one person that haven't ended.
    grants: Vec<Grant>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Key {
    id: Uuid,
    name: String,
    /// The last characters, to tell keys apart.
    ending: String,
    created_at: DateTime<Utc>,
    /// Accurate to the hour.
    last_used_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
    #[serde(skip)]
    app_id: Uuid,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Role {
    code: String,
    description: String,
    #[serde(skip)]
    app_id: Uuid,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Rule {
    id: Uuid,
    role: String,
    /// Empty means any position.
    position: Option<String>,
    division: Option<String>,
    committee: Option<String>,
    #[serde(skip)]
    app_id: Uuid,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Grant {
    id: Uuid,
    role: String,
    person_id: Uuid,
    full_name: String,
    reason: String,
    starts_on: NaiveDate,
    /// The last day they have it.
    ends_on: NaiveDate,
    #[serde(skip)]
    app_id: Uuid,
}

/// The new item's ID
#[derive(Debug, Serialize, ToSchema)]
pub struct Added {
    id: Uuid,
}

// --- Apps -----------------------------------------------------------------

/// Every connected tool, with its keys, roles, rules and exceptions
#[utoipa::path(
    get,
    path = "/apps",
    operation_id = "list_apps",
    tag = "Apps",
    security(("session" = [])),
    responses(
        (status = 200, body = Vec<AppDetails>),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
    ),
)]
pub async fn list(State(app): State<App>, actor: Actor) -> Result<Json<Vec<AppDetails>>, Problem> {
    actor.require_admin("manage connected tools")?;
    let apps: Vec<(Uuid, String, bool)> =
        sqlx::query_as("select id, name, can_check_members from apps order by name")
            .fetch_all(&app.pool)
            .await?;
    let mut keys: Vec<Key> = sqlx::query_as(
        "select id, name, ending, created_at, last_used_at, revoked_at, app_id
         from app_keys order by created_at desc",
    )
    .fetch_all(&app.pool)
    .await?;
    let mut roles: Vec<Role> =
        sqlx::query_as("select code, description, app_id from app_roles order by code")
            .fetch_all(&app.pool)
            .await?;
    let mut rules: Vec<Rule> = sqlx::query_as(
        "select r.id, r.role_code as role, r.position_code as position,
                r.division_code as division, r.committee_code as committee, r.app_id
         from role_rules r left join positions p on p.code = r.position_code
         order by r.role_code, p.rank, r.division_code, r.committee_code",
    )
    .fetch_all(&app.pool)
    .await?;
    let mut grants: Vec<Grant> = sqlx::query_as(
        "select g.id, g.role_code as role, g.person_id, p.full_name, g.reason, g.starts_on,
                g.ends_on, g.app_id
         from role_grants g join people p on p.id = g.person_id
         where g.ends_on >= $1 order by g.role_code, p.full_name",
    )
    .bind(today())
    .fetch_all(&app.pool)
    .await?;
    let details = apps
        .into_iter()
        .map(|(id, name, can_check_members)| AppDetails {
            id,
            name,
            can_check_members,
            keys: keys.extract_if(.., |k| k.app_id == id).collect(),
            roles: roles.extract_if(.., |r| r.app_id == id).collect(),
            rules: rules.extract_if(.., |r| r.app_id == id).collect(),
            grants: grants.extract_if(.., |g| g.app_id == id).collect(),
        });
    Ok(Json(details.collect()))
}

#[derive(Deserialize, ToSchema)]
pub struct AppSettings {
    #[schema(example = "LSCS Docs")]
    name: String,
    /// Whether it may look up regular members, not only officers.
    #[serde(default)]
    can_check_members: bool,
}

impl AppSettings {
    fn detail(&self) -> &'static str {
        if self.can_check_members {
            "Can check regular members"
        } else {
            "Officers only"
        }
    }
}

/// Add a tool
#[utoipa::path(
    post,
    path = "/apps",
    operation_id = "add_app",
    tag = "Apps",
    security(("session" = [])),
    request_body = AppSettings,
    responses(
        (status = 201, body = Added),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 409, description = "The name is taken", body = ErrorAnswer),
        (status = 422, description = "The name is empty or too long", body = ErrorAnswer),
    ),
)]
pub async fn add(
    State(app): State<App>,
    actor: Actor,
    Json(new): Json<AppSettings>,
) -> Result<(StatusCode, Json<Added>), Problem> {
    actor.require_admin("manage connected tools")?;
    let mut tx = app.pool.begin().await?;
    let id = sqlx::query_scalar(
        "insert into apps (name, can_check_members) values ($1, $2) returning id",
    )
    .bind(new.name.trim())
    .bind(new.can_check_members)
    .fetch_one(&mut *tx)
    .await
    .map_err(explain)?;
    let log = Log::new(&actor, new.name.trim());
    log.record(tx, "app_added", new.detail(), None).await?;
    Ok((StatusCode::CREATED, Json(Added { id })))
}

/// Rename a tool, or change whether it can look up regular members
#[utoipa::path(
    put,
    path = "/apps/{app}",
    operation_id = "change_app",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path)),
    request_body = AppSettings,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 409, description = "The name is taken", body = ErrorAnswer),
        (status = 422, description = "The name is empty or too long", body = ErrorAnswer),
    ),
)]
pub async fn change(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(new): Json<AppSettings>,
) -> Result<StatusCode, Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    sqlx::query("update apps set name = $2, can_check_members = $3 where id = $1")
        .bind(id)
        .bind(new.name.trim())
        .bind(new.can_check_members)
        .execute(&mut *tx)
        .await
        .map_err(explain)?;
    let detail = format!("{}. {}", new.name.trim(), new.detail());
    log.record(tx, "app_changed", &detail, None).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove a tool, with its roles, rules and exceptions
///
/// Its keys have to be revoked first.
#[utoipa::path(
    delete,
    path = "/apps/{app}",
    operation_id = "remove_app",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path)),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 409, description = "It still has a working key", body = ErrorAnswer),
    ),
)]
pub async fn remove(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    let has_keys: bool = sqlx::query_scalar(
        "select exists (select 1 from app_keys where app_id = $1 and revoked_at is null)",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if has_keys {
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "This tool still has a working key. Revoke its keys first.",
        ));
    }
    // The rules and grants point at roles too, so they go before the roles do.
    for query in [
        "delete from role_rules where app_id = $1",
        "delete from role_grants where app_id = $1",
        "delete from apps where id = $1",
    ] {
        sqlx::query(query).bind(id).execute(&mut *tx).await?;
    }
    log.record(tx, "app_removed", "", None).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Keys -----------------------------------------------------------------

#[derive(Deserialize, ToSchema)]
pub struct NewKey {
    /// Where it's used
    #[schema(example = "production")]
    name: String,
}

#[derive(Serialize, ToSchema)]
pub struct AddedKey {
    id: Uuid,
    /// Shown only once.
    key: String,
}

/// Make a key. It's shown only once
#[utoipa::path(
    post,
    path = "/apps/{app}/keys",
    operation_id = "add_key",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path)),
    request_body = NewKey,
    responses(
        (status = 201, body = AddedKey),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 422, description = "The name is empty or too long", body = ErrorAnswer),
    ),
)]
pub async fn add_key(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(new): Json<NewKey>,
) -> Result<(StatusCode, Json<AddedKey>), Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    let key = KEY_START.to_owned() + CsrfToken::new_random_len(32).secret();
    let ending = &key[key.len() - 4..];
    let key_id = sqlx::query_scalar(
        "insert into app_keys (app_id, name, key_hash, ending) values ($1, $2, $3, $4) returning id",
    )
    .bind(id)
    .bind(new.name.trim())
    .bind(auth::hash(&key))
    .bind(ending)
    .fetch_one(&mut *tx)
    .await
    .map_err(explain)?;
    let detail = format!("{}, ending in {ending}", new.name.trim());
    log.record(tx, "key_added", &detail, None).await?;
    Ok((StatusCode::CREATED, Json(AddedKey { id: key_id, key })))
}

/// Revoke a key. It stops working right away
#[utoipa::path(
    delete,
    path = "/apps/{app}/keys/{key}",
    operation_id = "revoke_key",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path), ("key" = Uuid, Path)),
    responses(
        (status = 204, description = "Revoked"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, description = "No working key like that", body = ErrorAnswer),
    ),
)]
pub async fn revoke_key(
    State(app): State<App>,
    actor: Actor,
    Path((id, key)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    let revoked: Option<String> = sqlx::query_scalar(
        "update app_keys set revoked_at = now() where id = $1 and app_id = $2 and revoked_at is null
         returning name || ', ending in ' || ending",
    )
    .bind(key)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let detail = revoked.ok_or_else(|| missing("working key"))?;
    log.record(tx, "key_revoked", &detail, None).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Roles ----------------------------------------------------------------

#[derive(Deserialize, ToSchema)]
pub struct NewRole {
    /// What the tool checks for. Lowercase letters, numbers and _
    #[schema(example = "head")]
    code: String,
    #[serde(default)]
    description: String,
}

/// Add a role that the tool has
#[utoipa::path(
    post,
    path = "/apps/{app}/roles",
    operation_id = "add_role",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path)),
    request_body = NewRole,
    responses(
        (status = 201, description = "Added"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 409, description = "The app already has it", body = ErrorAnswer),
        (status = 422, description = "The code has other characters", body = ErrorAnswer),
    ),
)]
pub async fn add_role(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(new): Json<NewRole>,
) -> Result<StatusCode, Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    sqlx::query("insert into app_roles (app_id, code, description) values ($1, $2, $3)")
        .bind(id)
        .bind(&new.code)
        .bind(new.description.trim())
        .execute(&mut *tx)
        .await
        .map_err(explain)?;
    log.record(tx, "role_added", &new.code, None).await?;
    Ok(StatusCode::CREATED)
}

/// Remove a role that nobody gets anymore
#[utoipa::path(
    delete,
    path = "/apps/{app}/roles/{role}",
    operation_id = "remove_role",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path), ("role" = String, Path)),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 409, description = "A rule or a person still has it", body = ErrorAnswer),
    ),
)]
pub async fn remove_role(
    State(app): State<App>,
    actor: Actor,
    Path((id, role)): Path<(Uuid, String)>,
) -> Result<StatusCode, Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    // Roles that have ended shouldn't keep it here. The history still has them.
    sqlx::query("delete from role_grants where app_id = $1 and role_code = $2 and ends_on < $3")
        .bind(id)
        .bind(&role)
        .bind(today())
        .execute(&mut *tx)
        .await?;
    let removed = sqlx::query("delete from app_roles where app_id = $1 and code = $2")
        .bind(id)
        .bind(&role)
        .execute(&mut *tx)
        .await
        .map_err(|error| match constraint(&error) {
            Some("role_rules_role" | "role_grants_role") => Problem::new(
                StatusCode::CONFLICT,
                "This role is still in use. Remove its rules and the people who have it first.",
            ),
            _ => error.into(),
        })?;
    if removed.rows_affected() == 0 {
        return Err(missing("role"));
    }
    log.record(tx, "role_removed", &role, None).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Rules ----------------------------------------------------------------

#[derive(Deserialize, ToSchema)]
pub struct NewRule {
    #[schema(example = "head")]
    role: String,
    /// Leave out for any position
    #[schema(example = "VP")]
    position: Option<String>,
    /// Leave out for every division
    #[schema(example = "TECH")]
    division: Option<String>,
    /// Instead of a division
    committee: Option<String>,
}

/// Give a role to everyone in a position, this year and every year after
#[utoipa::path(
    post,
    path = "/apps/{app}/rules",
    operation_id = "add_rule",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path), Options),
    request_body = NewRule,
    responses(
        (status = 200, description = "A preview", body = Effect),
        (status = 201, body = Effect),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 409, description = "The rule is already there", body = ErrorAnswer),
        (status = 422, description = "Nobody could match it, or a code is wrong", body = ErrorAnswer),
    ),
)]
pub async fn add_rule(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Query(options): Query<Options>,
    Json(new): Json<NewRule>,
) -> Result<(StatusCode, Json<Effect>), Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    let before = Before::load(&mut tx, today()).await?;
    if let Some(position) = &new.position {
        let belongs_to: Option<String> =
            sqlx::query_scalar("select belongs_to from positions where code = $1")
                .bind(position)
                .fetch_optional(&mut *tx)
                .await?;
        let reason = match belongs_to.as_deref() {
            Some("society") if new.division.is_some() || new.committee.is_some() => {
                "That position isn't in a division or committee, so leave both out."
            }
            Some("division") if new.committee.is_some() => {
                "That position isn't in a committee. Choose a division instead."
            }
            _ => "",
        };
        if !reason.is_empty() {
            return Err(Problem::new(StatusCode::UNPROCESSABLE_ENTITY, reason));
        }
    }
    let rule_id = sqlx::query_scalar(
        "insert into role_rules (app_id, role_code, position_code, division_code, committee_code)
         values ($1, $2, $3, $4, $5) returning id",
    )
    .bind(id)
    .bind(&new.role)
    .bind(&new.position)
    .bind(&new.division)
    .bind(&new.committee)
    .fetch_one(&mut *tx)
    .await
    .map_err(explain)?;
    let mut effect = before.compare(&mut tx, today()).await?;
    if options.preview {
        tx.rollback().await?;
        return Ok((StatusCode::OK, Json(effect)));
    }
    let place = new.committee.as_ref().or(new.division.as_ref());
    let detail = rule_detail(
        &new.role,
        new.position.as_deref(),
        place.map(String::as_str),
    );
    log.record(tx, "rule_added", &detail, None).await?;
    (effect.id, effect.saved) = (Some(rule_id), true);
    Ok((StatusCode::CREATED, Json(effect)))
}

/// Remove a rule
#[utoipa::path(
    delete,
    path = "/apps/{app}/rules/{rule}",
    operation_id = "remove_rule",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path), ("rule" = Uuid, Path), Options),
    responses(
        (status = 200, body = Effect),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
    ),
)]
pub async fn remove_rule(
    State(app): State<App>,
    actor: Actor,
    Path((id, rule)): Path<(Uuid, Uuid)>,
    Query(options): Query<Options>,
) -> Result<Json<Effect>, Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    let before = Before::load(&mut tx, today()).await?;
    let removed: Option<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "delete from role_rules where id = $1 and app_id = $2
         returning role_code, position_code, coalesce(committee_code, division_code)",
    )
    .bind(rule)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (role, position, place) = removed.ok_or_else(|| missing("rule"))?;
    let mut effect = before.compare(&mut tx, today()).await?;
    if options.preview {
        tx.rollback().await?;
        return Ok(Json(effect));
    }
    let detail = rule_detail(&role, position.as_deref(), place.as_deref());
    log.record(tx, "rule_removed", &detail, None).await?;
    effect.saved = true;
    Ok(Json(effect))
}

fn rule_detail(role: &str, position: Option<&str>, place: Option<&str>) -> String {
    let position = position.unwrap_or("any position");
    format!("{role}: {position}, {}", place.unwrap_or("anywhere"))
}

// --- Exceptions -----------------------------------------------------------

#[derive(Deserialize, ToSchema)]
pub struct NewGrant {
    #[schema(example = "admin")]
    role: String,
    person_id: Uuid,
    /// Why they need it
    #[schema(example = "Covers for the VP this term")]
    reason: String,
    /// The last day they have it. The end of the officer year if left out
    ends_on: Option<NaiveDate>,
}

/// Give a role to one person, starting today
#[utoipa::path(
    post,
    path = "/apps/{app}/grants",
    operation_id = "give_role",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path)),
    request_body = NewGrant,
    responses(
        (status = 201, body = Added),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin, or themselves", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
        (status = 409, description = "They already have it", body = ErrorAnswer),
        (status = 422, description = "Not a current member, or the date is wrong", body = ErrorAnswer),
    ),
)]
pub async fn give_role(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(new): Json<NewGrant>,
) -> Result<(StatusCode, Json<Added>), Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    not_themselves(&actor, new.person_id)?;
    let is_current: bool = sqlx::query_scalar("select $1 in (select person_id from people_on($2))")
        .bind(new.person_id)
        .bind(today())
        .fetch_one(&mut *tx)
        .await?;
    let refused = |message: String| Problem::new(StatusCode::UNPROCESSABLE_ENTITY, message);
    if !is_current {
        return Err(refused("They aren't a member or officer this year.".into()));
    }
    let last_day: NaiveDate = sqlx::query_scalar(
        "select ends_on from officer_years where $1 between starts_on and ends_on",
    )
    .bind(today())
    .fetch_one(&mut *tx)
    .await?;
    let ends_on = new.ends_on.unwrap_or(last_day);
    if ends_on < today() || ends_on > last_day {
        return Err(refused(format!(
            "Choose an end date from today to {last_day}, when the officer year ends."
        )));
    }
    let grant_id = sqlx::query_scalar(
        "insert into role_grants (app_id, role_code, person_id, reason, starts_on, ends_on)
         values ($1, $2, $3, $4, $5, $6) returning id",
    )
    .bind(id)
    .bind(&new.role)
    .bind(new.person_id)
    .bind(new.reason.trim())
    .bind(today())
    .bind(ends_on)
    .fetch_one(&mut *tx)
    .await
    .map_err(explain)?;
    let detail = format!("{} until {ends_on}: {}", new.role, new.reason.trim());
    log.record(tx, "role_given", &detail, Some(new.person_id))
        .await?;
    Ok((StatusCode::CREATED, Json(Added { id: grant_id })))
}

/// Take back a role that was given to one person
#[utoipa::path(
    delete,
    path = "/apps/{app}/grants/{grant}",
    operation_id = "take_role",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path), ("grant" = Uuid, Path)),
    responses(
        (status = 204, description = "Taken back"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin, or themselves", body = ErrorAnswer),
        (status = 404, description = "Not found, or it already ended", body = ErrorAnswer),
    ),
)]
pub async fn take_role(
    State(app): State<App>,
    actor: Actor,
    Path((id, grant)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, Problem> {
    let (mut tx, log) = open(&app, &actor, id).await?;
    let found: Option<(String, Uuid, NaiveDate)> = sqlx::query_as(
        "select role_code, person_id, starts_on from role_grants
         where id = $1 and app_id = $2 and ends_on >= $3",
    )
    .bind(grant)
    .bind(id)
    .bind(today())
    .fetch_optional(&mut *tx)
    .await?;
    let (role, person, starts_on) = found.ok_or_else(|| missing("role given to someone"))?;
    not_themselves(&actor, person)?;
    let query = if starts_on < today() {
        sqlx::query("update role_grants set ends_on = $2 where id = $1")
            .bind(grant)
            .bind(today() - Days::new(1))
    } else {
        sqlx::query("delete from role_grants where id = $1").bind(grant)
    };
    query.execute(&mut *tx).await?;
    log.record(tx, "role_taken", &role, Some(person)).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn not_themselves(actor: &Actor, person: Uuid) -> Result<(), Problem> {
    if actor.id == person {
        return Err(Problem::new(
            StatusCode::FORBIDDEN,
            "You can't change your own roles. Ask another directory admin.",
        ));
    }
    Ok(())
}

// --- Who has access -------------------------------------------------------

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Access {
    person_id: Uuid,
    full_name: String,
    email: String,
    role: String,
    /// The position it comes with, such as "Vice President, Finance". Empty if it was given to them.
    position: Option<String>,
    /// Why it was given to them. Empty if it comes with a position.
    reason: Option<String>,
    /// The last day, unless something changes first.
    ends_on: NaiveDate,
}

/// Who has each role today, and why
///
/// Someone is listed once for each reason they have a role.
#[utoipa::path(
    get,
    path = "/apps/{app}/access",
    operation_id = "list_access",
    tag = "Apps",
    security(("session" = [])),
    params(("app" = Uuid, Path)),
    responses(
        (status = 200, body = Vec<Access>),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not a directory admin", body = ErrorAnswer),
        (status = 404, body = ErrorAnswer),
    ),
)]
pub async fn access(
    State(app): State<App>,
    actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<Access>>, Problem> {
    let (mut tx, _) = open(&app, &actor, id).await?;
    let access = sqlx::query_as(
        "select distinct p.full_name, r.role_code as role, r.person_id, p.email,
                o.name || coalesce(', ' || coalesce(c.name, d.name), '') as position,
                g.reason, coalesce(a.ends_on, g.ends_on) as ends_on
         from roles_on($1) r
         join people p on p.id = r.person_id
         left join role_grants g on g.id = r.grant_id
         left join appointments a on a.id = r.appointment_id
         left join positions o on o.code = a.position_code
         left join divisions d on d.code = a.division_code
         left join committees c on c.code = a.committee_code
         where r.app_id = $2
         order by p.full_name, r.role_code",
    )
    .bind(today())
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    Ok(Json(access))
}

// --- Shared ---------------------------------------------------------------

/// Checks permission, finds the app, and makes changes to one app wait for each other.
async fn open<'a>(
    app: &App,
    actor: &'a Actor,
    id: Uuid,
) -> Result<(Transaction<'static, Postgres>, Log<'a>), Problem> {
    actor.require_admin("manage connected tools")?;
    let mut tx = app.pool.begin().await?;
    let name: Option<String> = sqlx::query_scalar("select name from apps where id = $1 for update")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let name = name.ok_or_else(|| missing("tool"))?;
    Ok((tx, Log::new(actor, &name)))
}

struct Log<'a> {
    actor: &'a Actor,
    app_name: String,
}

impl<'a> Log<'a> {
    fn new(actor: &'a Actor, app_name: &str) -> Self {
        Self {
            actor,
            app_name: app_name.to_owned(),
        }
    }

    /// Records the change and saves it, so there's no change without a record.
    async fn record(
        &self,
        mut tx: Transaction<'static, Postgres>,
        action: &str,
        detail: &str,
        person: Option<Uuid>,
    ) -> Result<(), sqlx::Error> {
        let db: &mut PgConnection = &mut tx;
        sqlx::query(
            "insert into audit_log (actor_id, action, app_name, detail, person_id)
             values ($1, $2, $3, $4, $5)",
        )
        .bind(self.actor.id)
        .bind(action)
        .bind(&self.app_name)
        .bind(detail)
        .bind(person)
        .execute(db)
        .await?;
        tx.commit().await
    }
}

fn missing(what: &str) -> Problem {
    Problem::new(
        StatusCode::NOT_FOUND,
        format!("There's no {what} like that."),
    )
}

fn constraint(error: &sqlx::Error) -> Option<&str> {
    match error {
        sqlx::Error::Database(e) => e.constraint(),
        _ => None,
    }
}

/// The database enforces these. This says what to fix.
fn explain(error: sqlx::Error) -> Problem {
    let (status, message) = match constraint(&error) {
        Some("apps_name_unique") => (
            StatusCode::CONFLICT,
            "There's already a tool with that name.",
        ),
        Some("app_roles_unique") => (StatusCode::CONFLICT, "This tool already has that role."),
        Some("role_rules_unique") => (StatusCode::CONFLICT, "This tool already has that rule."),
        Some("role_grants_overlap") => (StatusCode::CONFLICT, "They already have that role."),
        Some("apps_name_length" | "app_keys_name_length") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "Write a name of up to 60 characters.",
        ),
        Some("app_roles_code_format") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "Start the role with a lowercase letter, and use only lowercase letters, numbers and _.",
        ),
        Some("role_grants_reason") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "Write a reason of up to 300 characters.",
        ),
        Some("role_rules_role" | "role_grants_role") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "This tool doesn't have that role. Add the role first.",
        ),
        Some("role_rules_position") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "There's no position with that code.",
        ),
        Some("role_rules_division") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "There's no division with that code.",
        ),
        Some("role_rules_committee") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "There's no committee with that code.",
        ),
        Some("role_rules_one_place") => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "Choose a division or a committee, not both.",
        ),
        _ => return error.into(),
    };
    Problem::new(status, message)
}
