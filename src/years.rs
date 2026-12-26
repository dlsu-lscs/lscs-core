//! Officer years. Every appointment belongs to one and ends with it.

use anyhow::{Result, bail};
use chrono::{Days, FixedOffset, NaiveDate, Utc};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

/// Officer years run from September 1 to August 31.
pub const FIRST_MONTH: u32 = 9;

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
    db: impl PgExecutor<'_>,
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
            .execute(db)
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

/// The officer year that starts in this calendar year. It's added if it isn't there yet.
pub async fn find_or_add(db: &mut PgConnection, first_year: i32) -> Result<OfficerYear> {
    let first_day = |year| NaiveDate::from_ymd_opt(year, FIRST_MONTH, 1);
    let (Some(starts_on), Some(next)) = (first_day(first_year), first_day(first_year + 1)) else {
        bail!("{first_year} isn't a year.");
    };
    let covers = "select id, name, starts_on, ends_on from officer_years
                  where $1 between starts_on and ends_on";
    let year = sqlx::query_as(covers).bind(starts_on);
    if let Some(year) = year.fetch_optional(&mut *db).await? {
        return Ok(year);
    }
    let name = format!("AY {first_year}-{}", first_year + 1);
    add(&mut *db, &name, starts_on, next - Days::new(1)).await?;
    Ok(sqlx::query_as(covers).bind(starts_on).fetch_one(db).await?)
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
