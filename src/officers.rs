//! The officer import. The file is the whole list, so anyone missing from it is removed.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::io::Read;

use anyhow::{Result, bail};
use chrono::{Days, NaiveDate};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::catalog::{Catalog, find};
use crate::sheet::{self, Line};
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
    /// Without one, a current officer keeps the date they have.
    has_start_date: bool,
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

impl Change {
    /// What kind of change it is, and the details.
    pub fn parts(&self) -> (&'static str, String) {
        match self {
            Self::AddPerson { email, full_name } => {
                ("New person", format!("{full_name} <{email}>"))
            }
            Self::Rename { email, from, to } => ("New name", format!("{email}: {from} -> {to}")),
            Self::Start { post, on } => ("Starts", format!("{post}, from {on}")),
            Self::Reschedule { post, from, to } => {
                ("Start date", format!("{post}, {from} -> {to}"))
            }
            Self::End { post } => ("Ends today", post.to_string()),
        }
    }

    /// The email of the person whose position this changes. A new name isn't a change of position.
    fn position_of(&self) -> Option<&str> {
        match self {
            Self::Start { post, .. } | Self::Reschedule { post, .. } | Self::End { post } => {
                Some(&post.email)
            }
            Self::AddPerson { .. } | Self::Rename { .. } => None,
        }
    }
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (what, detail) = self.parts();
        write!(f, "{what:<13}{detail}")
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
pub async fn import(
    pool: &PgPool,
    file: impl Read,
    year: Option<&str>,
    today: NaiveDate,
    confirm: bool,
) -> Result<Outcome> {
    let mut tx = pool.begin().await?;
    let year = years::find(&mut tx, year, today).await?;
    let applied = match apply(&mut tx, file, &year, today, None).await? {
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
        changes: applied.changes,
        warnings: applied.warnings,
        saved: confirm,
    })
}

pub struct Applied {
    pub changes: Vec<Change>,
    pub warnings: Vec<String>,
}

/// Makes every change, or lists the file's mistakes. The caller keeps or undoes the changes.
/// `importer` is the email of the signed-in person, if there is one.
pub async fn apply(
    db: &mut PgConnection,
    file: impl Read,
    year: &OfficerYear,
    today: NaiveDate,
    importer: Option<&str>,
) -> Result<std::result::Result<Applied, Vec<String>>> {
    lock(&mut *db).await?;
    let catalog = Catalog::load(&mut *db).await?;
    let existing = appointments(&mut *db, year).await?;
    // The first list of the year is for the whole year. Later ones add people from that day.
    // The importer doesn't count, because someone has to be added before anyone can import.
    let is_first = existing
        .iter()
        .all(|a| Some(a.post.email.as_str()) == importer);
    let default_start = if is_first {
        year.starts_on
    } else {
        today.max(year.starts_on)
    };
    let (rows, mut problems) = read(file, &catalog, year, default_start)?;

    let (open, ended): (Vec<_>, Vec<_>) = existing.into_iter().partition(|a| a.ends_on >= today);
    for row in &rows {
        let clash = ended
            .iter()
            .find(|a| a.post == row.post && a.starts_on.max(row.starts_on) <= a.ends_on);
        if let Some(earlier) = clash {
            problems.push(format!(
                "Row {}: they already held this position until {}. Use a later start date.",
                row.line, earlier.ends_on
            ));
        }
    }
    if !problems.is_empty() {
        return Ok(Err(problems));
    }

    let mut changes = save_people(&mut *db, &rows).await?;
    changes.extend(save_appointments(&mut *db, &rows, &open, year, today).await?);
    let is_this_year = year.starts_on <= today;
    if is_this_year && importer.is_some() && changes.iter().any(|c| c.position_of() == importer) {
        bail!(
            "This list changes your own position, or leaves you out. Fix your row, or ask another \
             directory admin to import it."
        );
    }
    Ok(Ok(Applied {
        changes,
        warnings: warnings(&rows, &catalog),
    }))
}

/// Two changes to the officers at once would each miss the other's, so the second one waits.
pub async fn lock(db: &mut PgConnection) -> Result<()> {
    sqlx::query("lock table appointments, people in share row exclusive mode")
        .execute(db)
        .await?;
    Ok(())
}

/// One officer who isn't in a file. Empty text means they have none.
pub struct NewOfficer<'a> {
    /// Only used for someone who isn't in LSCS Core yet.
    pub full_name: &'a str,
    pub email: &'a str,
    pub position: &'a str,
    pub division: &'a str,
    pub committee: &'a str,
    pub area: &'a str,
}

/// Gives one person a position from today, with the same checks as the import. Returns the new
/// appointment and the person, or what's wrong.
pub async fn start(
    db: &mut PgConnection,
    new: NewOfficer<'_>,
    year: &OfficerYear,
    today: NaiveDate,
) -> Result<std::result::Result<(Uuid, Uuid), Vec<String>>> {
    let known: Option<String> = sqlx::query_scalar("select full_name from people where email = $1")
        .bind(new.email)
        .fetch_optional(&mut *db)
        .await?;
    let full_name = known.as_deref().unwrap_or(new.full_name);
    let headings = [
        "Full name",
        "Email",
        "Position",
        "Division",
        "Committee",
        "Area",
    ];
    let headings = headings.map(crate::catalog::simplify);
    let cells = [
        full_name,
        new.email,
        new.position,
        new.division,
        new.committee,
        new.area,
    ];
    let record = csv::StringRecord::from(cells.map(str::trim).to_vec());
    let catalog = Catalog::load(&mut *db).await?;
    let row = match read_row(&Line::single(&headings, &record), &catalog, year, today) {
        Err(problems) => return Ok(Err(problems)),
        Ok(row) => row,
    };
    let has_it: bool = sqlx::query_scalar(
        "select exists (select 1 from appointments a join people p on p.id = a.person_id
         where p.email = $1 and a.position_code = $2 and a.committee_code is not distinct from $3
             and a.division_code is not distinct from $4 and a.area_code is not distinct from $5
             and a.officer_year_id = $6 and a.ends_on >= $7)",
    )
    .bind(&row.post.email)
    .bind(&row.post.position)
    .bind(&row.post.committee)
    .bind(&row.post.division)
    .bind(&row.post.area)
    .bind(year.id)
    .bind(today)
    .fetch_one(&mut *db)
    .await?;
    if has_it {
        return Ok(Err(vec!["they already have that position.".to_owned()]));
    }
    save_people(&mut *db, std::slice::from_ref(&row)).await?;
    Ok(Ok(insert(db, &row, year).await?))
}

/// Reads every officer in the file, and every mistake.
fn read(
    file: impl Read,
    catalog: &Catalog,
    year: &OfficerYear,
    default_start: NaiveDate,
) -> Result<(Vec<Row>, Vec<String>)> {
    let mut posts = HashSet::new();
    let mut names: HashMap<String, String> = HashMap::new();
    let required = ["Full name", "Email", "Position"];
    sheet::read(file, &required, |line| {
        let row = read_row(line, catalog, year, default_start)?;
        let mut problems = Vec::new();
        if !posts.insert(row.post.clone()) {
            problems.push("this is listed twice.".to_owned());
        }
        let name = names
            .entry(row.post.email.clone())
            .or_insert_with(|| row.full_name.clone());
        if *name != row.full_name {
            problems.push(format!("this email is also listed as \"{name}\"."));
        }
        if problems.is_empty() {
            Ok(row)
        } else {
            Err(problems)
        }
    })
}

fn read_row(
    line: &Line,
    catalog: &Catalog,
    year: &OfficerYear,
    default_start: NaiveDate,
) -> std::result::Result<Row, Vec<String>> {
    let cell = |heading: &str| line.cell(heading);
    let mut problems = Vec::new();
    let (full_name, email) = line.person(&mut problems);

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
    // The CSO database writes the committee under "Division", except for EVPs.
    let mut committee = if line.cell("Committee").is_empty() {
        find(&catalog.committees, line.cell("Division")).cloned()
    } else {
        lookup("Committee", &catalog.committees)
    };
    let mut division = match &committee {
        Some(c) if line.cell("Committee").is_empty() => c.parent.clone(),
        _ => lookup("Division", &catalog.divisions).map(|d| d.code),
    };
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
        Some(p) if p.code == "DVP" => problems
            .push("leave Deputy VPs out of this list. They're chosen in LSCS Core.".to_owned()),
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

    let written = cell("Start date");
    let starts_on = if written.is_empty() {
        Some(default_start)
    } else {
        NaiveDate::parse_from_str(written, "%Y-%m-%d").ok()
    };
    match starts_on {
        None => {
            problems.push("write the start date like 2026-08-24, or leave it blank.".to_owned())
        }
        Some(date) if date < year.starts_on || date > year.ends_on => problems.push(format!(
            "the start date has to be within {}, from {} to {}.",
            year.name, year.starts_on, year.ends_on
        )),
        Some(_) => {}
    }

    match (position, starts_on) {
        (Some(position), Some(starts_on)) if problems.is_empty() => Ok(Row {
            line: line.number,
            full_name,
            post: Post {
                email,
                position: position.code.clone(),
                division,
                committee: committee.map(|c| c.code),
                area: area.map(|a| a.code),
            },
            starts_on,
            has_start_date: !written.is_empty(),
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
    let no_area = match no_area.count() {
        0 => None,
        n => Some(format!("{n} Technology AVPs have no area.")),
    };
    crowded.chain(no_area).collect()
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
    for old in open.iter().filter(|a| !is_listed(a, rows)) {
        end_appointment(db, old.id, old.starts_on, today).await?;
        changes.push(Change::End {
            post: old.post.clone(),
        });
    }
    for row in rows {
        match open.iter().find(|a| a.post == row.post) {
            Some(old) if old.starts_on == row.starts_on || !row.has_start_date => {}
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
                insert(&mut *db, row, year).await?;
                changes.push(Change::Start {
                    post: row.post.clone(),
                    on: row.starts_on,
                });
            }
        }
    }
    Ok(changes)
}

/// Returns the new appointment and the person.
async fn insert(db: &mut PgConnection, row: &Row, year: &OfficerYear) -> Result<(Uuid, Uuid)> {
    Ok(sqlx::query_as(
        "insert into appointments (person_id, officer_year_id, position_code, division_code,
            committee_code, area_code, starts_on, ends_on)
         select id, $2, $3, $4, $5, $6, $7, $8 from people where email = $1
         returning id, person_id",
    )
    .bind(&row.post.email)
    .bind(year.id)
    .bind(&row.post.position)
    .bind(&row.post.division)
    .bind(&row.post.committee)
    .bind(&row.post.area)
    .bind(row.starts_on)
    .bind(year.ends_on)
    .fetch_one(db)
    .await?)
}

/// Deputies aren't in the file. They stay for as long as they're an AVP or trainee of the committee.
fn is_listed(old: &Appointment, rows: &[Row]) -> bool {
    rows.iter().any(|row| {
        if old.post.position == "DVP" {
            row.post.email == old.post.email
                && row.post.committee == old.post.committee
                && ["AVP", "CT"].contains(&row.post.position.as_str())
        } else {
            row.post == old.post
        }
    })
}

/// Makes yesterday their last day.
pub(crate) async fn end_appointment(
    db: &mut PgConnection,
    id: Uuid,
    starts_on: NaiveDate,
    today: NaiveDate,
) -> Result<()> {
    let query = if starts_on < today {
        sqlx::query("update appointments set ends_on = $2 where id = $1")
            .bind(id)
            .bind(today - Days::new(1))
    } else {
        // They held it for less than a day, or not yet.
        sqlx::query("delete from appointments where id = $1").bind(id)
    };
    query.execute(db).await?;
    Ok(())
}
