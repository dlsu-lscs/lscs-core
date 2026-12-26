//! Deputy VPs. The President, EVPs and VPs choose them here, so the officer list doesn't have them.

use anyhow::Result;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::app::{App, ErrorAnswer, Problem};
use crate::auth::Actor;
use crate::officers::end_appointment;
use crate::years::today;

/// From the constitution: "one or two" for each committee.
const MOST: usize = 2;

/// The President sets deputies anywhere, an EVP in their division, and a VP in their committee.
fn can_set(actor: &Actor, committee: &str, division: &str) -> bool {
    actor
        .positions
        .iter()
        .any(|held| match held.position.as_str() {
            "PRES" => true,
            "EVP" => held.division.as_deref() == Some(division),
            "VP" => held.committee.as_deref() == Some(committee),
            _ => false,
        })
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CommitteeDeputies {
    pub committee: String,
    pub committee_name: String,
    pub deputies: Vec<Officer>,
    /// The AVPs and trainees who could be chosen.
    pub candidates: Vec<Officer>,
}

#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct Officer {
    pub person_id: Uuid,
    pub full_name: String,
    pub position_name: String,
    pub starts_on: NaiveDate,
    #[serde(skip)]
    committee_code: String,
    #[serde(skip)]
    position_code: String,
}

/// The committees the signed-in person can set deputies for
///
/// Empty if there are none.
#[utoipa::path(
    get,
    path = "/deputies",
    operation_id = "list_deputies",
    tag = "Deputies",
    security(("session" = [])),
    responses(
        (status = 200, body = Vec<CommitteeDeputies>),
        (status = 401, body = ErrorAnswer),
    ),
)]
pub async fn list(
    State(app): State<App>,
    actor: Actor,
) -> Result<Json<Vec<CommitteeDeputies>>, Problem> {
    let committees: Vec<(String, String, String)> =
        sqlx::query_as("select code, name, division_code from committees order by name")
            .fetch_all(&app.pool)
            .await?;
    let officers: Vec<Officer> = sqlx::query_as(
        "select a.person_id, p.full_name, o.name as position_name, a.starts_on,
                a.committee_code, a.position_code
         from appointments a
         join people p on p.id = a.person_id
         join positions o on o.code = a.position_code
         where a.position_code in ('DVP', 'AVP', 'CT') and $1 between a.starts_on and a.ends_on
         order by o.rank, p.full_name",
    )
    .bind(today())
    .fetch_all(&app.pool)
    .await?;

    let answer = committees
        .into_iter()
        .filter(|(code, _, division)| can_set(&actor, code, division))
        .map(|(committee, committee_name, _)| {
            let (deputies, others): (Vec<_>, Vec<_>) = officers
                .iter()
                .filter(|o| o.committee_code == committee)
                .cloned()
                .partition(|o| o.position_code == "DVP");
            let mut candidates: Vec<Officer> = Vec::new();
            for other in others {
                let is_listed =
                    |list: &[Officer]| list.iter().any(|o| o.person_id == other.person_id);
                let is_me = other.person_id == actor.id;
                if !is_me && !is_listed(&deputies) && !is_listed(&candidates) {
                    candidates.push(other);
                }
            }
            CommitteeDeputies {
                committee,
                committee_name,
                deputies,
                candidates,
            }
        });
    Ok(Json(answer.collect()))
}

#[derive(Deserialize, ToSchema)]
pub struct NewDeputy {
    committee: String,
    person_id: Uuid,
}

/// Add a deputy, starting today
#[utoipa::path(
    post,
    path = "/deputies",
    operation_id = "add_deputy",
    tag = "Deputies",
    security(("session" = [])),
    request_body = NewDeputy,
    responses(
        (status = 201, description = "Added"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not their committee, or themselves", body = ErrorAnswer),
        (status = 409, description = "Already a deputy, or there are already two", body = ErrorAnswer),
        (status = 422, description = "Not an AVP or trainee of the committee", body = ErrorAnswer),
    ),
)]
pub async fn add(
    State(app): State<App>,
    actor: Actor,
    Json(new): Json<NewDeputy>,
) -> Result<StatusCode, Problem> {
    appoint(&app.pool, &actor, &new.committee, new.person_id, today()).await?;
    Ok(StatusCode::CREATED)
}

/// Remove a deputy
#[utoipa::path(
    delete,
    path = "/deputies/{committee}/{person_id}",
    operation_id = "remove_deputy",
    tag = "Deputies",
    security(("session" = [])),
    params(("committee" = String, Path), ("person_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = ErrorAnswer),
        (status = 403, description = "Not their committee, or themselves", body = ErrorAnswer),
        (status = 404, description = "Not a deputy of the committee", body = ErrorAnswer),
    ),
)]
pub async fn remove(
    State(app): State<App>,
    actor: Actor,
    Path((committee, person_id)): Path<(String, Uuid)>,
) -> Result<StatusCode, Problem> {
    dismiss(&app.pool, &actor, &committee, person_id, today()).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn appoint(
    pool: &PgPool,
    actor: &Actor,
    committee: &str,
    person: Uuid,
    today: NaiveDate,
) -> Result<(), Problem> {
    let mut tx = pool.begin().await?;
    lock(&mut tx, actor, committee, person).await?;

    // They keep their own position too, and stop being a deputy when it ends.
    let base: Option<(Uuid, String, NaiveDate)> = sqlx::query_as(
        "select officer_year_id, division_code, ends_on from appointments
         where person_id = $1 and committee_code = $2 and position_code in ('AVP', 'CT')
           and $3 between starts_on and ends_on
         order by ends_on desc limit 1",
    )
    .bind(person)
    .bind(committee)
    .bind(today)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((year, division, ends_on)) = base else {
        return Err(Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "A deputy has to be an AVP or trainee of this committee.",
        ));
    };

    let deputies = current(&mut tx, committee, today).await?;
    if deputies.iter().any(|(_, id, _)| *id == person) {
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "They're already a deputy.",
        ));
    }
    if deputies.len() >= MOST {
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "A committee can have two deputies at most. Remove one first.",
        ));
    }
    sqlx::query(
        "insert into appointments (person_id, officer_year_id, position_code, division_code,
            committee_code, starts_on, ends_on) values ($1, $2, 'DVP', $3, $4, $5, $6)",
    )
    .bind(person)
    .bind(year)
    .bind(division)
    .bind(committee)
    .bind(today)
    .bind(ends_on)
    .execute(&mut *tx)
    .await?;
    record(&mut tx, actor, "deputy_added", person, committee).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn dismiss(
    pool: &PgPool,
    actor: &Actor,
    committee: &str,
    person: Uuid,
    today: NaiveDate,
) -> Result<(), Problem> {
    let mut tx = pool.begin().await?;
    lock(&mut tx, actor, committee, person).await?;
    let deputies = current(&mut tx, committee, today).await?;
    let Some((id, _, starts_on)) = deputies.into_iter().find(|(_, id, _)| *id == person) else {
        return Err(Problem::new(
            StatusCode::NOT_FOUND,
            "They aren't a deputy of this committee.",
        ));
    };
    end_appointment(&mut tx, id, starts_on, today).await?;
    record(&mut tx, actor, "deputy_removed", person, committee).await?;
    tx.commit().await?;
    Ok(())
}

/// Ends this person's deputy positions in committees where they're no longer an AVP or trainee.
pub async fn end_without_base(
    db: &mut PgConnection,
    actor: &Actor,
    person: Uuid,
    today: NaiveDate,
) -> Result<()> {
    let ending: Vec<(Uuid, String, NaiveDate)> = sqlx::query_as(
        "select d.id, d.committee_code, d.starts_on from appointments d
         where d.person_id = $1 and d.position_code = 'DVP' and d.ends_on >= $2 and not exists (
             select 1 from appointments b
             where b.person_id = d.person_id and b.committee_code = d.committee_code
                 and b.position_code in ('AVP', 'CT') and b.ends_on >= $2)",
    )
    .bind(person)
    .bind(today)
    .fetch_all(&mut *db)
    .await?;
    for (id, committee, starts_on) in ending {
        end_appointment(&mut *db, id, starts_on, today).await?;
        record(&mut *db, actor, "deputy_removed", person, &committee).await?;
    }
    Ok(())
}

/// Checks permission, and makes two changes to one committee wait for each other.
async fn lock(
    db: &mut PgConnection,
    actor: &Actor,
    committee: &str,
    person: Uuid,
) -> Result<(), Problem> {
    let division: Option<String> = sqlx::query_scalar(
        "select division_code from committees where code = $1 for no key update",
    )
    .bind(committee)
    .fetch_optional(db)
    .await?;
    match division {
        Some(division) if can_set(actor, committee, &division) => {
            if actor.id == person {
                return Err(Problem::new(
                    StatusCode::FORBIDDEN,
                    "You can't change your own position.",
                ));
            }
            Ok(())
        }
        _ => Err(Problem::new(
            StatusCode::FORBIDDEN,
            "You can't set deputies for this committee.",
        )),
    }
}

/// The appointment, person and start date of each deputy.
async fn current(
    db: &mut PgConnection,
    committee: &str,
    today: NaiveDate,
) -> Result<Vec<(Uuid, Uuid, NaiveDate)>> {
    Ok(sqlx::query_as(
        "select id, person_id, starts_on from appointments
         where committee_code = $1 and position_code = 'DVP' and ends_on >= $2",
    )
    .bind(committee)
    .bind(today)
    .fetch_all(db)
    .await?)
}

async fn record(
    db: &mut PgConnection,
    actor: &Actor,
    action: &str,
    person: Uuid,
    committee: &str,
) -> Result<()> {
    sqlx::query(
        "insert into audit_log (actor_id, action, person_id, committee_code) values ($1, $2, $3, $4)",
    )
    .bind(actor.id)
    .bind(action)
    .bind(person)
    .bind(committee)
    .execute(db)
    .await?;
    Ok(())
}
