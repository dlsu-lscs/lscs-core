//! The officer and member lists, to look at. For the President, EVPs, VPs, and directory admins.

use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::Actor;
use crate::catalog::Catalog;
use crate::years::today;

fn can_see(actor: &Actor) -> bool {
    let leads = |position: &str| ["PRES", "EVP", "VP"].contains(&position);
    actor.is_directory_admin() || actor.positions.iter().any(|held| leads(&held.position))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Choice {
    /// The ID of an officer year. The latest one if left out
    year: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Directory {
    year: DirectoryYear,
    /// Every officer year that has started, newest first.
    years: Vec<DirectoryYear>,
    /// One for each position. For a year that's over, the ones held on its last day.
    officers: Vec<DirectoryOfficer>,
    /// Everyone on the year's member list. Officers aren't added to it.
    members: Vec<DirectoryMember>,
    /// Positions that need one person but have nobody, such as "Vice President, Finance".
    vacancies: Vec<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct DirectoryYear {
    id: Uuid,
    name: String,
    #[serde(skip)]
    ends_on: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct DirectoryOfficer {
    appointment_id: Uuid,
    person_id: Uuid,
    full_name: String,
    email: String,
    position: String,
    position_name: String,
    division: Option<String>,
    division_name: Option<String>,
    committee: Option<String>,
    committee_name: Option<String>,
    area: Option<String>,
    area_name: Option<String>,
    starts_on: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct DirectoryMember {
    person_id: Uuid,
    full_name: String,
    email: String,
}

/// The officers and members of an officer year
#[utoipa::path(
    get,
    path = "/directory",
    operation_id = "get_directory",
    tag = "People",
    security(("session" = [])),
    params(Choice),
    responses(
        (status = 200, body = Directory),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not the President, an EVP, a VP or a directory admin", body = ErrorAnswer),
        (status = 404, description = "No officer year like that has started", body = ErrorAnswer),
    ),
)]
pub async fn show(
    State(app): State<App>,
    actor: Actor,
    Query(choice): Query<Choice>,
) -> Result<Json<Directory>, Problem> {
    if !can_see(&actor) {
        return Err(Problem::new(
            StatusCode::FORBIDDEN,
            "Only the President, EVPs and VPs can see the officer and member lists.",
        ));
    }
    // Next year's officers stay hidden until their year starts.
    let years: Vec<DirectoryYear> = sqlx::query_as(
        "select id, name, ends_on from officer_years where starts_on <= $1 order by starts_on desc",
    )
    .bind(today())
    .fetch_all(&app.pool)
    .await?;
    let year = match choice.year {
        Some(id) => years.iter().find(|year| year.id == id),
        None => years.first(),
    };
    let Some(year) = year.cloned() else {
        return Err(Problem::new(
            StatusCode::NOT_FOUND,
            "No officer year like that has started.",
        ));
    };
    let day = today().min(year.ends_on);

    let officers = sqlx::query_as(
        "select a.id as appointment_id, a.person_id, p.full_name, p.email,
                a.position_code as position, o.name as position_name, a.division_code as division,
                d.name as division_name, a.committee_code as committee, c.name as committee_name,
                a.area_code as area, r.name as area_name, a.starts_on
         from appointments a
         join people p on p.id = a.person_id
         join positions o on o.code = a.position_code
         left join divisions d on d.code = a.division_code
         left join committees c on c.code = a.committee_code
         left join areas r on r.code = a.area_code
         where $1 between a.starts_on and a.ends_on
         order by o.rank, d.name, c.name, p.full_name",
    )
    .bind(day)
    .fetch_all(&app.pool)
    .await?;
    let members = sqlx::query_as(
        "select p.id as person_id, p.full_name, p.email
         from memberships m join people p on p.id = m.person_id
         where m.officer_year_id = $1 order by p.full_name, p.email",
    )
    .bind(year.id)
    .fetch_all(&app.pool)
    .await?;
    let vacancies = sqlx::query_scalar(
        "with places as (
             select o.name as title, o.code, null as division, null as committee, o.rank
             from positions o where o.belongs_to = 'society' and o.usual_holders = 1
             union all
             select o.name || ', ' || d.name, o.code, d.code, null, o.rank
             from positions o cross join divisions d
             where o.belongs_to = 'division' and o.usual_holders = 1
             union all
             select o.name || ', ' || c.name, o.code, c.division_code, c.code, o.rank
             from positions o cross join committees c
             where o.belongs_to = 'committee' and o.usual_holders = 1
         )
         select title from places
         where not exists (
             select 1 from appointments a
             where a.position_code = places.code and $1 between a.starts_on and a.ends_on
                 and a.division_code is not distinct from places.division
                 and a.committee_code is not distinct from places.committee)
         order by rank, title",
    )
    .bind(day)
    .fetch_all(&app.pool)
    .await?;
    Ok(Json(Directory {
        year,
        years,
        officers,
        members,
        vacancies,
    }))
}

/// Every division, committee, area and position
#[utoipa::path(
    get,
    path = "/catalog",
    operation_id = "get_catalog",
    tag = "People",
    security(("session" = [])),
    responses(
        (status = 200, body = Catalog),
        (status = 401, body = ErrorAnswer),
    ),
)]
pub async fn catalog(State(app): State<App>, _actor: Actor) -> Result<Json<Catalog>, Problem> {
    let mut db = app.pool.acquire().await?;
    Ok(Json(Catalog::load(&mut db).await?))
}
