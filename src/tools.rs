//! What connected tools can ask, each with its own key. The addresses and the fields that the old
//! version had keep their names, so tools can move by changing their address and key.

use std::collections::HashMap;

use anyhow::Result;
use axum::Json;
use axum::extract::{FromRequestParts, Query, State};
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::{self, Held};
use crate::logs::Note;
use crate::years::today;

/// The committee that the old version gave the President and EVPs, who don't have one.
const CORE: (&str, &str) = ("CORE", "Core");
/// The position that the old version gave regular members.
const MEMBER: (&str, &str) = ("MEM", "Member");

/// The tool that's asking. Its key is checked on every request, so revoking one works right away.
pub struct Caller {
    app_id: Uuid,
    can_check_members: bool,
}

impl FromRequestParts<App> for Caller {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Problem> {
        let note = parts.extensions.get::<Note>().cloned().unwrap_or_default();
        let refused = |source: &str, reason: &str| {
            note.set(source, Some(reason));
            Problem::new(
                StatusCode::UNAUTHORIZED,
                "Send a working LSCS Core key, as: Authorization: Bearer <key>",
            )
        };
        let key = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok()?.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .map(|(_, key)| key.trim())
            .ok_or_else(|| refused("Unknown key", "No key was sent"))?;
        let found: Option<(Uuid, Uuid, String, bool, bool)> = sqlx::query_as(
            "select k.id, a.id, a.name, a.can_check_members, k.revoked_at is not null
             from app_keys k join apps a on a.id = k.app_id where k.key_hash = $1",
        )
        .bind(auth::hash(key))
        .fetch_optional(&app.pool)
        .await?;
        let (key_id, app_id, name, can_check_members, is_revoked) =
            found.ok_or_else(|| refused("Unknown key", "The key is wrong"))?;
        if is_revoked {
            return Err(refused(&name, "The key was revoked"));
        }
        note.set(&name, None);
        sqlx::query(
            "update app_keys set last_used_at = now()
             where id = $1 and (last_used_at is null or last_used_at < now() - interval '1 hour')",
        )
        .bind(key_id)
        .execute(&app.pool)
        .await?;
        Ok(Self {
            app_id,
            can_check_members,
        })
    }
}

/// A person, as the calling tool sees them.
#[derive(Debug, Serialize, ToSchema)]
pub struct ToolMember {
    /// Stays the same for as long as they're in LSCS Core. Not their student ID.
    id: Uuid,
    email: String,
    full_name: String,
    /// Their highest position. MEM for regular members.
    position_id: String,
    position_name: String,
    /// The committee of their highest position. CORE for the President and EVPs.
    committee_id: Option<String>,
    committee_name: Option<String>,
    division_id: Option<String>,
    division_name: Option<String>,
    /// Every position they hold today, highest first.
    positions: Vec<Held>,
    /// Their roles in the calling tool.
    roles: Vec<String>,
}

impl ToolMember {
    fn new(
        (id, email, full_name): (Uuid, String, String),
        positions: Vec<Held>,
        roles: Vec<String>,
    ) -> Self {
        let highest = positions.first();
        let (position_id, position_name) = highest.map_or(MEMBER, |held| {
            (held.position.as_str(), held.position_name.as_str())
        });
        let committee = highest.and_then(committee);
        Self {
            id,
            email,
            full_name,
            position_id: position_id.to_owned(),
            position_name: position_name.to_owned(),
            committee_id: committee.map(|(id, _)| id.to_owned()),
            committee_name: committee.map(|(_, name)| name.to_owned()),
            division_id: highest.and_then(|held| held.division.clone()),
            division_name: highest.and_then(|held| held.division_name.clone()),
            positions,
            roles,
        }
    }
}

/// The code and name of the committee that tools see for a position.
fn committee(held: &Held) -> Option<(&str, &str)> {
    match (&held.committee, &held.committee_name) {
        (Some(code), Some(name)) => Some((code, name)),
        _ if ["PRES", "EVP"].contains(&held.position.as_str()) => Some(CORE),
        _ => None,
    }
}

/// Each one can list several codes, separated by commas.
#[derive(Debug, Default, IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code, reason = "only describes the filters, which `Filter` reads")]
pub struct Filters {
    /// Such as VP or VP,AVP
    position: Option<String>,
    /// Such as SI
    committee: Option<String>,
    /// Such as TECH
    division: Option<String>,
}

/// The codes to keep. An empty list keeps everything.
#[derive(Default)]
struct Filter {
    positions: Vec<String>,
    committees: Vec<String>,
    divisions: Vec<String>,
}

impl Filter {
    fn read(query: Vec<(String, String)>) -> Self {
        let mut filter = Self::default();
        for (name, value) in query {
            let codes = match name.as_str() {
                "position" | "position_id" => &mut filter.positions,
                "committee" | "committee_id" => &mut filter.committees,
                "division" | "division_id" => &mut filter.divisions,
                _ => continue,
            };
            let listed = value.split(',').map(|code| code.trim().to_uppercase());
            codes.extend(listed.filter(|code| !code.is_empty()));
        }
        filter
    }

    /// One position has to match every filter, so "VP of Finance" doesn't find an AVP of Finance
    /// who is a VP somewhere else.
    fn keeps(&self, member: &ToolMember) -> bool {
        let matches = |position: &str, committee: Option<&str>, division: Option<&str>| {
            let is_in = |codes: &[String], code: Option<&str>| {
                codes.is_empty() || code.is_some_and(|code| codes.iter().any(|c| c == code))
            };
            is_in(&self.positions, Some(position))
                && is_in(&self.committees, committee)
                && is_in(&self.divisions, division)
        };
        if member.positions.is_empty() {
            return matches(MEMBER.0, None, None);
        }
        member.positions.iter().any(|held| {
            let committee = committee(held).map(|(code, _)| code);
            matches(&held.position, committee, held.division.as_deref())
        })
    }
}

/// The current officers, and anyone else with a role in the calling tool
#[utoipa::path(
    get,
    path = "/members",
    operation_id = "list_members",
    tag = "For tools",
    security(("key" = [])),
    params(Filters),
    responses(
        (status = 200, body = Vec<ToolMember>),
        (status = 401, description = "The key is missing, wrong or revoked", body = ErrorAnswer),
    ),
)]
pub async fn members(
    State(app): State<App>,
    caller: Caller,
    Query(query): Query<Vec<(String, String)>>,
) -> Result<Json<Vec<ToolMember>>, Problem> {
    let people = sqlx::query_as(
        "select id, email, full_name from people where id in (
            select person_id from appointments where $1 between starts_on and ends_on
            union select person_id from roles_on($1) where app_id = $2)
         order by email",
    )
    .bind(today())
    .bind(caller.app_id)
    .fetch_all(&app.pool)
    .await?;
    let filter = Filter::read(query);
    let mut members = describe(&app.pool, &caller, people).await?;
    members.retain(|member| filter.keeps(member));
    Ok(Json(members))
}

#[derive(Deserialize, ToSchema)]
pub struct Lookup {
    email: String,
}

#[derive(Serialize, ToSchema)]
pub struct Absent {
    #[schema(example = "Not an LSCS member")]
    error: &'static str,
    #[schema(example = "absent")]
    state: &'static str,
}

/// Look up one person by email
///
/// Regular members are found only if the tool is allowed to check them.
#[utoipa::path(
    post,
    path = "/member",
    operation_id = "find_member",
    tag = "For tools",
    security(("key" = [])),
    request_body = Lookup,
    responses(
        (status = 200, body = ToolMember),
        (status = 401, description = "The key is missing, wrong or revoked", body = ErrorAnswer),
        (status = 404, description = "Not a member or officer today", body = Absent),
    ),
)]
pub async fn member(
    State(app): State<App>,
    caller: Caller,
    Json(lookup): Json<Lookup>,
) -> Result<Response, Problem> {
    let person = sqlx::query_as(
        "select id, email, full_name from people
         where email = lower(trim($1)) and id in (select person_id from people_on($2))",
    )
    .bind(&lookup.email)
    .bind(today())
    .fetch_all(&app.pool)
    .await?;
    let found = describe(&app.pool, &caller, person).await?.pop();
    let allowed = found.filter(|member| {
        caller.can_check_members || !member.positions.is_empty() || !member.roles.is_empty()
    });
    Ok(match allowed {
        Some(member) => Json(member).into_response(),
        None => {
            let absent = Absent {
                error: "Not an LSCS member",
                state: "absent",
            };
            (StatusCode::NOT_FOUND, Json(absent)).into_response()
        }
    })
}

/// Adds everyone's positions, and their roles in the calling tool.
async fn describe(
    pool: &PgPool,
    caller: &Caller,
    people: Vec<(Uuid, String, String)>,
) -> Result<Vec<ToolMember>> {
    let ids: Vec<Uuid> = people.iter().map(|(id, ..)| *id).collect();
    let mut positions = auth::held(pool, &ids, today()).await?;
    let mut roles: HashMap<Uuid, Vec<String>> = HashMap::new();
    let found: Vec<(Uuid, String)> = sqlx::query_as(
        "select distinct person_id, role_code from roles_on($1)
         where app_id = $2 and person_id = any($3) order by role_code",
    )
    .bind(today())
    .bind(caller.app_id)
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    for (person, role) in found {
        roles.entry(person).or_default().push(role);
    }
    let members = people.into_iter().map(|person| {
        let held = positions.remove(&person.0).unwrap_or_default();
        let roles = roles.remove(&person.0).unwrap_or_default();
        ToolMember::new(person, held, roles)
    });
    Ok(members.collect())
}

#[derive(Serialize, ToSchema)]
pub struct Committees {
    committees: Vec<ToolCommittee>,
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct ToolCommittee {
    committee_id: String,
    committee_name: String,
    /// Empty only for CORE, the President and EVPs.
    division_id: Option<String>,
}

/// Every committee
#[utoipa::path(
    get,
    path = "/committees",
    operation_id = "list_committees",
    tag = "For tools",
    security(("key" = [])),
    responses(
        (status = 200, body = Committees),
        (status = 401, description = "The key is missing, wrong or revoked", body = ErrorAnswer),
    ),
)]
pub async fn committees(
    State(app): State<App>,
    _caller: Caller,
) -> Result<Json<Committees>, Problem> {
    let mut committees = vec![ToolCommittee {
        committee_id: CORE.0.to_owned(),
        committee_name: CORE.1.to_owned(),
        division_id: None,
    }];
    let real: Vec<ToolCommittee> = sqlx::query_as(
        "select code as committee_id, name as committee_name, division_code as division_id
         from committees order by name",
    )
    .fetch_all(&app.pool)
    .await?;
    committees.extend(real);
    Ok(Json(Committees { committees }))
}
