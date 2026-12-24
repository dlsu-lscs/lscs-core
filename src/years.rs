//! Officer years. Every appointment belongs to one and ends with it.

use anyhow::{Result, bail};
use chrono::{FixedOffset, NaiveDate, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct OfficerYear {
    pub id: Uuid,
    pub name: String,
    pub starts_on: NaiveDate,
    pub ends_on: NaiveDate,
}

/// Today in Manila, which is always UTC+8.
pub fn today() -> NaiveDate {
    let manila = FixedOffset::east_opt(8 * 3600).expect("a valid offset");
    Utc::now().with_timezone(&manila).date_naive()
}

pub async fn add(
    pool: &PgPool,
    name: &str,
    starts_on: NaiveDate,
    ends_on: NaiveDate,
) -> Result<()> {
    if starts_on >= ends_on {
        bail!("The year has to end after it starts.");
    }
    let added =
        sqlx::query("insert into officer_years (name, starts_on, ends_on) values ($1, $2, $3)")
            .bind(name.trim())
            .bind(starts_on)
            .bind(ends_on)
            .execute(pool)
            .await;
    match added {
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("officer_years_overlap") => {
            bail!("Another officer year already covers some of those dates.")
        }
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            bail!("There's already an officer year called {name}.")
        }
        result => {
            result?;
            Ok(())
        }
    }
}

/// The named year, or the one that covers today.
pub async fn find(
    db: &mut PgConnection,
    name: Option<&str>,
    today: NaiveDate,
) -> Result<OfficerYear> {
    let year: Option<OfficerYear> = sqlx::query_as(
        "select id, name, starts_on, ends_on from officer_years
         where case when $1::text is null then $2 between starts_on and ends_on else name = $1 end",
    )
    .bind(name)
    .bind(today)
    .fetch_optional(db)
    .await?;
    match (year, name) {
        (Some(year), _) if year.ends_on < today => bail!("{} has already ended.", year.name),
        (Some(year), _) => Ok(year),
        (None, Some(name)) => bail!("There's no officer year called {name}."),
        (None, None) => bail!("No officer year covers today. Add one, or name one with --year."),
    }
}
