//! The member import. It only adds people, because a paid membership lasts the whole year.

use std::collections::BTreeMap;
use std::io::Read;

use anyhow::Result;
use chrono::NaiveDate;
use sqlx::{PgConnection, PgPool};

use crate::sheet;
use crate::years::{self, OfficerYear};

#[derive(Debug)]
pub enum Outcome {
    /// Nothing was saved because the file has mistakes.
    Rejected(Vec<String>),
    Ready {
        year: OfficerYear,
        added: u64,
        already_members: u64,
        saved: bool,
    },
}

/// Adds everyone in the file to the year, then keeps it only if `confirm` is set.
pub async fn import(
    pool: &PgPool,
    file: impl Read,
    year: Option<&str>,
    today: NaiveDate,
    confirm: bool,
) -> Result<Outcome> {
    let mut tx = pool.begin().await?;
    let year = years::find(&mut tx, year, today).await?;
    let applied = match apply(&mut tx, file, &year).await? {
        Err(problems) => return Ok(Outcome::Rejected(problems)),
        Ok(applied) => applied,
    };
    if confirm {
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }
    Ok(Outcome::Ready {
        year,
        added: applied.added,
        already_members: applied.already_members,
        saved: confirm,
    })
}

pub struct Applied {
    pub added: u64,
    pub already_members: u64,
}

/// Adds everyone in the file, or lists its mistakes. The caller keeps or undoes the changes.
pub async fn apply(
    db: &mut PgConnection,
    file: impl Read,
    year: &OfficerYear,
) -> Result<std::result::Result<Applied, Vec<String>>> {
    let mut members: BTreeMap<String, String> = BTreeMap::new();
    let (_, problems) = sheet::read(file, &["Full name", "Email"], |line| {
        let mut problems = Vec::new();
        let (full_name, email) = line.person(&mut problems);
        // People often sign up twice, so only a different name is a mistake.
        match members.get(&email) {
            Some(other) if problems.is_empty() && *other != full_name => {
                problems.push(format!("this email is also listed as \"{other}\"."));
            }
            _ => {}
        }
        if !problems.is_empty() {
            return Err(problems);
        }
        members.insert(email, full_name);
        Ok(())
    })?;
    if !problems.is_empty() {
        return Ok(Err(problems));
    }

    let (emails, names): (Vec<String>, Vec<String>) = members.into_iter().unzip();
    // Known people keep their name, so this can't undo a correction in the officer list.
    sqlx::query(
        "insert into people (email, full_name) select * from unnest($1::text[], $2::text[])
         on conflict (email) do nothing",
    )
    .bind(&emails)
    .bind(&names)
    .execute(&mut *db)
    .await?;
    let added = sqlx::query(
        "insert into memberships (person_id, officer_year_id)
         select id, $2 from people where email = any($1)
         on conflict do nothing",
    )
    .bind(&emails)
    .bind(year.id)
    .execute(db)
    .await?
    .rows_affected();
    Ok(Ok(Applied {
        added,
        already_members: emails.len() as u64 - added,
    }))
}
