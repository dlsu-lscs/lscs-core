//! Each test gets its own new database, built by the real migrations. Everyone here is made up.

use chrono::NaiveDate;
use lscs_core::members::{self, Outcome};
use lscs_core::{MIGRATIONS, officers, years};
use sqlx::PgPool;

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

async fn add_year(pool: &PgPool, name: &str, starts_on: &str, ends_on: &str) {
    years::add(pool, name, day(starts_on), day(ends_on))
        .await
        .expect("the year is added");
}

async fn import(pool: &PgPool, rows: &str, today: &str, confirm: bool) -> Outcome {
    let file = format!("Full name,DLSU email,ID number\n{rows}");
    members::import(pool, file.as_bytes(), None, day(today), confirm)
        .await
        .expect("the import runs")
}

/// How many were added, and how many were already in it.
async fn save(pool: &PgPool, rows: &str, today: &str) -> (u64, u64) {
    match import(pool, rows, today, true).await {
        Outcome::Ready {
            added,
            already_members,
            ..
        } => (added, already_members),
        Outcome::Rejected(problems) => panic!("rejected: {problems:?}"),
    }
}

async fn saved(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "select concat_ws(' ', y.name, p.full_name, p.email) from memberships m
         join people p on p.id = m.person_id join officer_years y on y.id = m.officer_year_id
         order by 1",
    )
    .fetch_all(pool)
    .await
    .expect("the query runs")
}

const ANA: &str = "Ana Lee,ana@dlsu.edu.ph,1\n";
const BEN: &str = "Ben Uy,ben@dlsu.edu.ph,2\n";

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_preview_saves_nothing(pool: PgPool) {
    add_year(&pool, "Y1", "2026-08-01", "2027-07-31").await;
    let outcome = import(&pool, ANA, "2026-09-01", false).await;
    assert!(matches!(
        outcome,
        Outcome::Ready {
            added: 1,
            saved: false,
            ..
        }
    ));
    assert!(saved(&pool).await.is_empty());
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_later_list_adds_people_without_removing_anyone(pool: PgPool) {
    add_year(&pool, "Y1", "2026-08-01", "2027-07-31").await;
    assert_eq!(save(&pool, ANA, "2026-09-01").await, (1, 0));
    let signed_up_twice = format!("{BEN}{BEN}");
    assert_eq!(save(&pool, &signed_up_twice, "2026-10-01").await, (1, 0));
    assert_eq!(
        save(&pool, &format!("{ANA}{BEN}"), "2026-10-02").await,
        (0, 2)
    );
    assert_eq!(
        saved(&pool).await,
        ["Y1 Ana Lee ana@dlsu.edu.ph", "Y1 Ben Uy ben@dlsu.edu.ph"]
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_new_year_starts_with_an_empty_list(pool: PgPool) {
    add_year(&pool, "Y1", "2026-08-01", "2027-07-31").await;
    add_year(&pool, "Y2", "2027-08-01", "2028-07-31").await;
    save(&pool, &format!("{ANA}{BEN}"), "2026-09-01").await;
    assert_eq!(save(&pool, BEN, "2027-09-01").await, (1, 0));
    assert_eq!(saved(&pool).await.len(), 3, "last year's list is kept");
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn member_and_officer_lists_leave_each_other_alone(pool: PgPool) {
    add_year(&pool, "Y1", "2026-08-01", "2027-07-31").await;
    let officer = "Full name,Email,Position,Committee\nAna M. Lee,ana@dlsu.edu.ph,VP,Finance\n";
    let import_officers = async || {
        officers::import(&pool, officer.as_bytes(), None, day("2026-09-01"), true)
            .await
            .expect("the import runs")
    };
    import_officers().await;
    save(&pool, &format!("{ANA}{BEN}"), "2026-09-01").await;
    let again = import_officers().await;
    assert!(matches!(again, officers::Outcome::Ready { changes, .. } if changes.is_empty()));
    assert_eq!(
        saved(&pool).await,
        ["Y1 Ana M. Lee ana@dlsu.edu.ph", "Y1 Ben Uy ben@dlsu.edu.ph"],
        "the officer list decides the name"
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn reports_every_mistake_and_saves_nothing(pool: PgPool) {
    add_year(&pool, "Y1", "2026-08-01", "2027-07-31").await;
    let rows = format!("{ANA},cai@gmail.com,3\nSomeone Else,ana@dlsu.edu.ph,4\n");
    let Outcome::Rejected(problems) = import(&pool, &rows, "2026-09-01", true).await else {
        panic!("accepted");
    };
    assert_eq!(
        problems,
        [
            "Line 3: the name is missing.",
            "Line 3: the email has to end in @dlsu.edu.ph.",
            "Line 4: this email is also listed as \"Ana Lee\".",
        ]
    );
    assert!(saved(&pool).await.is_empty());
}
