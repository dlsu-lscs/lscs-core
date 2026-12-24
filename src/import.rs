//! The yearly officer import. The file is the whole list, so anyone missing from it is removed.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::io::Read;

use anyhow::{Result, bail};
use chrono::{Days, NaiveDate};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::catalog::{Catalog, find, simplify};
use crate::years::{self, OfficerYear};

/// What someone holds: a position, and where.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, sqlx::FromRow)]
pub struct Post {
    pub email: String,
    #[sqlx(rename = "position_code")]
    pub position: String,
    #[sqlx(rename = "division_code")]
    pub division: Option<String>,
    #[sqlx(rename = "committee_code")]
    pub committee: Option<String>,
    #[sqlx(rename = "area_code")]
    pub area: Option<String>,
}

impl fmt::Display for Post {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let place = [&self.committee, &self.area];
        let place: Vec<&str> = place.into_iter().flatten().map(String::as_str).collect();
        write!(f, "{}: {}", self.email, self.position)?;
        match (place.is_empty(), &self.division) {
            (false, _) => write!(f, " {}", place.join(" ")),
            (true, Some(division)) => write!(f, " {division}"),
            (true, None) => Ok(()),
        }
    }
}

#[derive(Debug, Clone)]
struct Row {
    line: u64,
    full_name: String,
    post: Post,
    starts_on: NaiveDate,
}

#[derive(Debug, sqlx::FromRow)]
struct Appointment {
    id: Uuid,
    #[sqlx(flatten)]
    post: Post,
    starts_on: NaiveDate,
    ends_on: NaiveDate,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    AddPerson {
        email: String,
        full_name: String,
    },
    Rename {
        email: String,
        from: String,
        to: String,
    },
    Start {
        post: Post,
        on: NaiveDate,
    },
    Reschedule {
        post: Post,
        from: NaiveDate,
        to: NaiveDate,
    },
    End {
        post: Post,
    },
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::AddPerson { email, full_name } => write!(f, "New person   {full_name} <{email}>"),
            Self::Rename { email, from, to } => write!(f, "New name     {email}: {from} -> {to}"),
            Self::Start { post, on } => write!(f, "Starts       {post}, from {on}"),
            Self::Reschedule { post, from, to } => {
                write!(f, "Start date   {post}, {from} -> {to}")
            }
            Self::End { post } => write!(f, "Ends today   {post}"),
        }
    }
}

#[derive(Debug)]
pub enum Outcome {
    /// Nothing was saved because the file has mistakes.
    Rejected(Vec<String>),
    Ready {
        year: OfficerYear,
        changes: Vec<Change>,
        warnings: Vec<String>,
        saved: bool,
    },
}

/// Works out every change and tries it in the database, then keeps it only if `confirm` is set.
pub async fn run(
    pool: &PgPool,
    file: impl Read,
    year: Option<&str>,
    today: NaiveDate,
    confirm: bool,
) -> Result<Outcome> {
    let mut tx = pool.begin().await?;
    // Two imports at once would each miss the other's changes.
    sqlx::query("lock table appointments, people in share row exclusive mode")
        .execute(&mut *tx)
        .await?;
    let year = years::find(&mut tx, year, today).await?;
    let catalog = Catalog::load(&mut tx).await?;
    let (rows, mut problems) = read(file, &catalog, &year)?;

    let (open, ended): (Vec<_>, Vec<_>) = appointments(&mut tx, &year)
        .await?
        .into_iter()
        .partition(|a| a.ends_on >= today);
    for row in &rows {
        let clash = ended
            .iter()
            .find(|a| a.post == row.post && a.starts_on.max(row.starts_on) <= a.ends_on);
        if let Some(earlier) = clash {
            problems.push(format!(
                "Line {}: they already held this position until {}. Use a later start date.",
                row.line, earlier.ends_on
            ));
        }
    }
    if !problems.is_empty() {
        return Ok(Outcome::Rejected(problems));
    }

    let mut changes = save_people(&mut tx, &rows).await?;
    changes.extend(save_appointments(&mut tx, &rows, &open, &year, today).await?);
    if confirm {
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }
    Ok(Outcome::Ready {
        year,
        changes,
        warnings: warnings(&rows, &catalog),
        saved: confirm,
    })
}

const REQUIRED: [&str; 6] = [
    "Full name",
    "Email",
    "Position",
    "Division",
    "Committee",
    "Start date",
];

/// Reads every row and reports every mistake at once, so the list is fixed in one go.
fn read(file: impl Read, catalog: &Catalog, year: &OfficerYear) -> Result<(Vec<Row>, Vec<String>)> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(file);
    // Excel marks the start of the file with an invisible character, which `simplify` drops.
    let headers: Vec<String> = reader
        .headers()
        .map_err(unreadable)?
        .iter()
        .map(|h| match simplify(h).as_str() {
            "dlsuemail" => "email".to_owned(),
            other => other.to_owned(),
        })
        .collect();
    let missing: Vec<&str> = REQUIRED
        .into_iter()
        .filter(|name| !headers.contains(&simplify(name)))
        .collect();
    if !missing.is_empty() {
        bail!("The file is missing these columns: {}.", missing.join(", "));
    }

    let (mut rows, mut problems) = (Vec::<Row>::new(), Vec::new());
    let mut names: HashMap<String, String> = HashMap::new();
    for record in reader.records() {
        let record = record.map_err(unreadable)?;
        if record.iter().all(str::is_empty) {
            continue;
        }
        let line = record.position().map_or(0, |p| p.line());
        let cell = |name: &str| {
            let column = headers.iter().position(|h| *h == simplify(name));
            column.and_then(|i| record.get(i)).unwrap_or("")
        };
        match read_row(line, cell, catalog, year) {
            Ok(row) => {
                if rows.iter().any(|r| r.post == row.post) {
                    problems.push(format!("Line {line}: this is listed twice."));
                }
                let name = names
                    .entry(row.post.email.clone())
                    .or_insert_with(|| row.full_name.clone());
                if *name != row.full_name {
                    problems.push(format!(
                        "Line {line}: this email is also listed as \"{name}\"."
                    ));
                }
                rows.push(row);
            }
            Err(found) => {
                problems.extend(found.into_iter().map(|p| format!("Line {line}: {p}")));
            }
        }
    }
    if rows.is_empty() && problems.is_empty() {
        bail!("The file has no officers in it.");
    }
    Ok((rows, problems))
}

fn unreadable(error: csv::Error) -> anyhow::Error {
    match error.kind() {
        csv::ErrorKind::Utf8 { .. } => {
            anyhow::anyhow!("Save the file as \"CSV UTF-8\", so names with ñ are read correctly.")
        }
        _ => anyhow::anyhow!("Couldn't read the file as CSV: {error}"),
    }
}

fn read_row<'a>(
    line: u64,
    cell: impl Fn(&str) -> &'a str,
    catalog: &Catalog,
    year: &OfficerYear,
) -> std::result::Result<Row, Vec<String>> {
    let mut problems = Vec::new();

    let full_name = cell("Full name")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if full_name.is_empty() {
        problems.push("the name is missing.".to_owned());
    }
    let email = cell("Email").to_lowercase();
    let is_dlsu = email
        .strip_suffix("@dlsu.edu.ph")
        .is_some_and(|user| !user.is_empty() && !user.contains([' ', '@', '<', ',']));
    if !is_dlsu {
        problems.push("the email has to end in @dlsu.edu.ph.".to_owned());
    }

    let mut lookup = |what: &str, entries: &[crate::catalog::Entry]| {
        let text = cell(what);
        let entry = find(entries, text).cloned();
        if entry.is_none() && !text.is_empty() {
            problems.push(format!(
                "there's no {} called \"{text}\".",
                what.to_lowercase()
            ));
        }
        entry
    };
    let mut division = lookup("Division", &catalog.divisions).map(|d| d.code);
    let mut committee = lookup("Committee", &catalog.committees);
    let area = lookup("Area", &catalog.areas);

    if let Some(area) = &area {
        let parent = find(&catalog.committees, area.parent.as_deref().unwrap_or(""));
        if committee.is_none() && cell("Committee").is_empty() {
            committee = parent.cloned();
        } else if committee.is_some() && committee.as_ref().map(|c| &c.code) != area.parent.as_ref()
        {
            problems.push(format!("{} isn't part of that committee.", area.name));
        }
    }
    if let Some(committee) = &committee {
        if division.is_none() && cell("Division").is_empty() {
            division = committee.parent.clone();
        } else if division.is_some() && division != committee.parent {
            problems.push(format!("{} isn't part of that division.", committee.name));
        }
    }

    let position = catalog.position(cell("Position"));
    match position {
        None => problems.push(format!(
            "there's no position called \"{}\".",
            cell("Position")
        )),
        Some(p) => match p.belongs_to.as_str() {
            "society" if division.is_some() => {
                problems.push(format!("the {} has no division or committee.", p.name));
            }
            "division" if committee.is_some() => {
                problems.push(format!("an {} leads a division, not a committee.", p.name));
            }
            "division" if cell("Division").is_empty() => {
                problems.push(format!("an {} needs a division.", p.name));
            }
            "committee" if cell("Committee").is_empty() && committee.is_none() => {
                problems.push(format!("the position {} needs a committee.", p.name));
            }
            _ => {}
        },
    }

    let starts_on = NaiveDate::parse_from_str(cell("Start date"), "%Y-%m-%d").ok();
    match starts_on {
        None => problems.push("write the start date like 2026-08-24.".to_owned()),
        Some(date) if date < year.starts_on || date > year.ends_on => problems.push(format!(
            "the start date has to be within {}, from {} to {}.",
            year.name, year.starts_on, year.ends_on
        )),
        Some(_) => {}
    }

    match (position, starts_on) {
        (Some(position), Some(starts_on)) if problems.is_empty() => Ok(Row {
            line,
            full_name,
            post: Post {
                email,
                position: position.code.clone(),
                division,
                committee: committee.map(|c| c.code),
                area: area.map(|a| a.code),
            },
            starts_on,
        }),
        _ => Err(problems),
    }
}

/// Things that are allowed but unusual.
fn warnings(rows: &[Row], catalog: &Catalog) -> Vec<String> {
    let mut holders: BTreeMap<(&str, &str), i16> = BTreeMap::new();
    for Row { post, .. } in rows {
        let place = post.committee.as_deref().or(post.division.as_deref());
        *holders
            .entry((&post.position, place.unwrap_or("LSCS")))
            .or_default() += 1;
    }
    let crowded = holders
        .into_iter()
        .filter_map(|((position, place), count)| {
            let usual = catalog.position(position)?.usual_holders?;
            (count > usual)
                .then(|| format!("{count} people are {position} of {place}. The usual is {usual}."))
        });
    let no_area = rows.iter().filter(|r| {
        r.post.position == "AVP"
            && r.post.area.is_none()
            && catalog.areas.iter().any(|a| a.parent == r.post.committee)
    });
    crowded
        .chain(no_area.map(|r| format!("Line {}: this Technology AVP has no area.", r.line)))
        .collect()
}

async fn appointments(db: &mut PgConnection, year: &OfficerYear) -> Result<Vec<Appointment>> {
    Ok(sqlx::query_as(
        "select a.id, p.email, a.position_code, a.division_code, a.committee_code, a.area_code,
                a.starts_on, a.ends_on
         from appointments a join people p on p.id = a.person_id
         where a.officer_year_id = $1
         order by p.email, a.position_code",
    )
    .bind(year.id)
    .fetch_all(db)
    .await?)
}

async fn save_people(db: &mut PgConnection, rows: &[Row]) -> Result<Vec<Change>> {
    let known: HashMap<String, String> = sqlx::query_as("select email, full_name from people")
        .fetch_all(&mut *db)
        .await?
        .into_iter()
        .collect();
    let listed: BTreeMap<&String, &String> =
        rows.iter().map(|r| (&r.post.email, &r.full_name)).collect();

    let mut changes = Vec::new();
    for (email, full_name) in listed {
        let change = match known.get(email) {
            None => Change::AddPerson {
                email: email.clone(),
                full_name: full_name.clone(),
            },
            Some(from) if from != full_name => Change::Rename {
                email: email.clone(),
                from: from.clone(),
                to: full_name.clone(),
            },
            Some(_) => continue,
        };
        sqlx::query(
            "insert into people (email, full_name) values ($1, $2)
             on conflict (email) do update set full_name = excluded.full_name",
        )
        .bind(email)
        .bind(full_name)
        .execute(&mut *db)
        .await?;
        changes.push(change);
    }
    Ok(changes)
}

async fn save_appointments(
    db: &mut PgConnection,
    rows: &[Row],
    open: &[Appointment],
    year: &OfficerYear,
    today: NaiveDate,
) -> Result<Vec<Change>> {
    let mut changes = Vec::new();
    for old in open
        .iter()
        .filter(|a| rows.iter().all(|r| r.post != a.post))
    {
        if old.starts_on < today {
            sqlx::query("update appointments set ends_on = $2 where id = $1")
                .bind(old.id)
                .bind(today - Days::new(1))
                .execute(&mut *db)
                .await?;
        } else {
            // They never held it, so there's nothing to keep.
            sqlx::query("delete from appointments where id = $1")
                .bind(old.id)
                .execute(&mut *db)
                .await?;
        }
        changes.push(Change::End {
            post: old.post.clone(),
        });
    }
    for row in rows {
        match open.iter().find(|a| a.post == row.post) {
            Some(old) if old.starts_on == row.starts_on => {}
            Some(old) => {
                sqlx::query("update appointments set starts_on = $2 where id = $1")
                    .bind(old.id)
                    .bind(row.starts_on)
                    .execute(&mut *db)
                    .await?;
                changes.push(Change::Reschedule {
                    post: row.post.clone(),
                    from: old.starts_on,
                    to: row.starts_on,
                });
            }
            None => {
                sqlx::query(
                    "insert into appointments (person_id, officer_year_id, position_code,
                        division_code, committee_code, area_code, starts_on, ends_on)
                     select id, $2, $3, $4, $5, $6, $7, $8 from people where email = $1",
                )
                .bind(&row.post.email)
                .bind(year.id)
                .bind(&row.post.position)
                .bind(&row.post.division)
                .bind(&row.post.committee)
                .bind(&row.post.area)
                .bind(row.starts_on)
                .bind(year.ends_on)
                .execute(&mut *db)
                .await?;
                changes.push(Change::Start {
                    post: row.post.clone(),
                    on: row.starts_on,
                });
            }
        }
    }
    Ok(changes)
}
