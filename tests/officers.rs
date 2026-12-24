//! Each test gets its own new database, built by the real migrations. Everyone here is made up.

use chrono::NaiveDate;
use lscs_core::officers::{self, Outcome};
use lscs_core::{MIGRATIONS, years};
use sqlx::PgPool;

const HEADER: &str = "Full name,DLSU email,Position,Division,Committee,Area,Start date\n";
const PRESIDENT: &str = "Paolo Reyes,paolo@dlsu.edu.ph,President,,,,2026-08-24\n";
const EVP: &str = "Ella Tan,ella@dlsu.edu.ph,EVP,Technology,,,2026-08-24\n";
const VP: &str = "Vic Santos,vic@dlsu.edu.ph,VP,TECH,Systems & Infrastructure,,2026-08-24\n";
const TRAINEE: &str = "Dani Cruz,dani@dlsu.edu.ph,CT,Operations,FIN,,2026-08-24\n";
const AVP: &str = "Dani Cruz,dani@dlsu.edu.ph,AVP,,,Backend Engineering,2026-08-24\n";

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

async fn add_year(pool: &PgPool) {
    years::add(pool, "AY 2026-2027", day("2026-08-01"), day("2027-07-31"))
        .await
        .expect("the year is added");
}

async fn run(pool: &PgPool, rows: &[&str], today: &str, confirm: bool) -> Outcome {
    let file = HEADER.to_owned() + &rows.concat();
    officers::import(pool, file.as_bytes(), None, day(today), confirm)
        .await
        .expect("the import runs")
}

/// Saves the list and returns what changed.
async fn save(pool: &PgPool, rows: &[&str], today: &str) -> Vec<String> {
    match run(pool, rows, today, true).await {
        Outcome::Ready { changes, .. } => changes.iter().map(ToString::to_string).collect(),
        Outcome::Rejected(problems) => panic!("rejected: {problems:?}"),
    }
}

async fn problems(pool: &PgPool, rows: &[&str], today: &str) -> Vec<String> {
    match run(pool, rows, today, true).await {
        Outcome::Rejected(problems) => problems,
        Outcome::Ready { changes, .. } => panic!("accepted: {changes:?}"),
    }
}

async fn saved(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "select concat_ws(' ', p.email, a.position_code, a.division_code, a.committee_code,
                a.area_code, a.starts_on, a.ends_on)
         from appointments a join people p on p.id = a.person_id
         join positions on positions.code = a.position_code
         order by rank, a.starts_on, p.email",
    )
    .fetch_all(pool)
    .await
    .expect("the query runs")
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_preview_saves_nothing(pool: PgPool) {
    add_year(&pool).await;
    let outcome = run(&pool, &[PRESIDENT, EVP], "2026-09-01", false).await;
    assert!(
        matches!(outcome, Outcome::Ready { changes, saved: false, .. } if changes.len() == 4),
        "two new people, each starting a position"
    );
    assert!(saved(&pool).await.is_empty());
    let people: i64 = sqlx::query_scalar("select count(*) from people")
        .fetch_one(&pool)
        .await
        .expect("the query runs");
    assert_eq!(people, 0);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn saves_the_list_from_names_or_codes(pool: PgPool) {
    add_year(&pool).await;
    save(&pool, &[PRESIDENT, EVP, VP, TRAINEE, AVP], "2026-09-01").await;
    assert_eq!(
        saved(&pool).await,
        [
            "paolo@dlsu.edu.ph PRES 2026-08-24 2027-07-31",
            "ella@dlsu.edu.ph EVP TECH 2026-08-24 2027-07-31",
            "vic@dlsu.edu.ph VP TECH SI 2026-08-24 2027-07-31",
            "dani@dlsu.edu.ph AVP TECH SI BACKEND 2026-08-24 2027-07-31",
            "dani@dlsu.edu.ph CT OPS FIN 2026-08-24 2027-07-31",
        ]
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn importing_the_same_list_again_changes_nothing(pool: PgPool) {
    add_year(&pool).await;
    let list = [PRESIDENT, EVP, VP, TRAINEE, AVP];
    save(&pool, &list, "2026-09-01").await;
    assert!(save(&pool, &list, "2026-10-01").await.is_empty());
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn replacing_someone_keeps_the_history(pool: PgPool) {
    add_year(&pool).await;
    save(&pool, &[VP, TRAINEE, AVP], "2026-09-01").await;
    let new = "Nico Lim,nico@dlsu.edu.ph,CT,Operations,FIN,,2027-01-05\n";
    let changes = save(&pool, &[VP, new, AVP], "2027-01-05").await;
    assert_eq!(
        changes,
        [
            "New person   Nico Lim <nico@dlsu.edu.ph>",
            "Ends today   dani@dlsu.edu.ph: CT FIN",
            "Starts       nico@dlsu.edu.ph: CT FIN, from 2027-01-05",
        ]
    );
    assert_eq!(
        saved(&pool).await[1..],
        [
            "dani@dlsu.edu.ph AVP TECH SI BACKEND 2026-08-24 2027-07-31",
            "dani@dlsu.edu.ph CT OPS FIN 2026-08-24 2027-01-04",
            "nico@dlsu.edu.ph CT OPS FIN 2027-01-05 2027-07-31",
        ]
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn someone_can_return_to_a_position_only_after_they_left_it(pool: PgPool) {
    add_year(&pool).await;
    save(&pool, &[PRESIDENT, VP], "2026-09-01").await;
    save(&pool, &[PRESIDENT], "2026-10-01").await;
    let found = problems(&pool, &[PRESIDENT, VP], "2026-11-01").await;
    assert_eq!(
        found,
        ["Row 3: they already held this position until 2026-09-30. Use a later start date."]
    );
    let back = VP.replace("2026-08-24", "2026-11-01");
    save(&pool, &[PRESIDENT, &back], "2026-11-01").await;
    assert_eq!(saved(&pool).await.len(), 3);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn removing_someone_who_has_not_started_leaves_no_trace(pool: PgPool) {
    add_year(&pool).await;
    let later = VP.replace("2026-08-24", "2027-01-05");
    save(&pool, &[PRESIDENT, &later], "2026-09-01").await;
    save(&pool, &[PRESIDENT], "2026-09-02").await;
    assert_eq!(saved(&pool).await.len(), 1);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn updates_names_and_start_dates(pool: PgPool) {
    add_year(&pool).await;
    save(&pool, &[PRESIDENT], "2026-09-01").await;
    let changes = save(
        &pool,
        &["Paolo M. Reyes,PAOLO@dlsu.edu.ph,PRES,,,,2026-08-25\n"],
        "2026-09-02",
    )
    .await;
    assert_eq!(
        changes,
        [
            "New name     paolo@dlsu.edu.ph: Paolo Reyes -> Paolo M. Reyes",
            "Start date   paolo@dlsu.edu.ph: PRES, 2026-08-24 -> 2026-08-25",
        ]
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn reports_every_mistake_and_saves_nothing(pool: PgPool) {
    add_year(&pool).await;
    let found = problems(
        &pool,
        &[
            PRESIDENT,
            ",ana@gmail.com,VP,Technology,Finance,,08/24/2026\n",
            "Bea Uy,bea@dlsu.edu.ph,Boss,Technology,RND,,2025-08-24\n",
            "Cai Go,cai@dlsu.edu.ph,EVP,,,,2026-08-24\n",
            "Dom Ang,dom@dlsu.edu.ph,EVP,Technology,DI,,2026-08-24\n",
            "Eli Co,eli@dlsu.edu.ph,AVP,Technology,DI,Backend Engineering,2026-08-24\n",
            "Fay Ong,fay@dlsu.edu.ph,VP,Technology,,,2026-08-24\n",
            "Gab Sy,gab@dlsu.edu.ph,President,Technology,,,2026-08-24\n",
            PRESIDENT,
            "Someone Else,paolo@dlsu.edu.ph,JO,,,,2026-08-24\n",
            "Hal Po,hal@dlsu.edu.ph,DVP,Technology,SI,,2026-08-24\n",
        ],
        "2026-09-01",
    )
    .await;
    assert_eq!(
        found,
        [
            "Row 3: the name is missing.",
            "Row 3: the email has to end in @dlsu.edu.ph.",
            "Row 3: Finance isn't part of that division.",
            "Row 3: write the start date like 2026-08-24, or leave it blank.",
            "Row 4: there's no committee called \"RND\".",
            "Row 4: there's no position called \"Boss\".",
            "Row 4: the start date has to be within AY 2026-2027, from 2026-08-01 to 2027-07-31.",
            "Row 5: an Executive Vice President needs a division.",
            "Row 6: an Executive Vice President leads a division, not a committee.",
            "Row 7: Backend Engineering isn't part of that committee.",
            "Row 8: the position Vice President needs a committee.",
            "Row 9: the President has no division or committee.",
            "Row 10: this is listed twice.",
            "Row 11: this email is also listed as \"Paolo Reyes\".",
            "Row 12: leave Deputy VPs out of this list. They're chosen in LSCS Core.",
        ]
    );
    assert!(saved(&pool).await.is_empty());
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn warns_about_unusual_lists_but_allows_them(pool: PgPool) {
    add_year(&pool).await;
    let second = PRESIDENT.replace("Paolo Reyes,paolo", "Pia Dee,pia");
    let no_area = "Ira Yu,ira@dlsu.edu.ph,AVP,Technology,DI,,2026-08-24\n";
    let Outcome::Ready { warnings, .. } =
        run(&pool, &[PRESIDENT, &second, no_area], "2026-09-01", false).await
    else {
        panic!("rejected");
    };
    assert_eq!(
        warnings,
        [
            "2 people are PRES of LSCS. The usual is 1.",
            "1 Technology AVPs have no area.",
        ]
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn handles_files_from_excel(pool: PgPool) {
    add_year(&pool).await;
    let import = async |bytes: Vec<u8>| {
        officers::import(&pool, bytes.as_slice(), None, day("2026-09-01"), true).await
    };
    let error = async |bytes: Vec<u8>| import(bytes).await.expect_err("refused").to_string();

    assert_eq!(
        error(b"Full name,Email\n".to_vec()).await,
        "The file is missing these columns: Position."
    );
    assert_eq!(error(HEADER.into()).await, "The file has no one in it.");
    let old_encoding = [
        HEADER.as_bytes(),
        b"Ni\xf1a Bay,nina@dlsu.edu.ph,JO,,,,2026-08-24\n",
    ];
    assert!(error(old_encoding.concat()).await.contains("CSV UTF-8"));

    let marked =
        format!("\u{feff}{HEADER}\"Bay,  Niña\",nina@dlsu.edu.ph,JO,,,,2026-08-24\r\n,,,,,,\r\n");
    assert!(import(marked.into()).await.is_ok());
    let name: String = sqlx::query_scalar("select full_name from people")
        .fetch_one(&pool)
        .await
        .expect("one person");
    assert_eq!(name, "Bay, Niña");
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn two_imports_at_once_do_not_repeat_anyone(pool: PgPool) {
    add_year(&pool).await;
    let list = [PRESIDENT, EVP, VP];
    tokio::join!(
        save(&pool, &list, "2026-09-01"),
        save(&pool, &list, "2026-09-01")
    );
    assert_eq!(saved(&pool).await.len(), 3);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn needs_an_officer_year_that_has_not_ended(pool: PgPool) {
    let import = async |year, today| {
        officers::import(&pool, HEADER.as_bytes(), year, day(today), true)
            .await
            .expect_err("refused")
            .to_string()
    };
    assert!(import(None, "2026-09-01").await.contains("No officer year"));
    add_year(&pool).await;
    assert!(
        import(Some("AY 2030"), "2026-09-01")
            .await
            .contains("no officer year called")
    );
    assert!(
        import(Some("AY 2026-2027"), "2027-08-01")
            .await
            .contains("already ended")
    );

    let overlap = years::add(&pool, "Again", day("2027-07-31"), day("2028-07-31")).await;
    assert!(
        overlap
            .expect_err("refused")
            .to_string()
            .contains("already covers")
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn the_database_refuses_a_committee_in_the_wrong_division(pool: PgPool) {
    add_year(&pool).await;
    save(&pool, &[VP], "2026-09-01").await;
    let result = sqlx::query("update appointments set division_code = 'OPS'")
        .execute(&pool)
        .await;
    assert!(result.is_err());
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn start_dates_are_optional(pool: PgPool) {
    add_year(&pool).await;
    let short = "Name,Email address,Position,Committee\n";
    let import = async |rows: &str, today| {
        let file = format!("{short}{rows}");
        let outcome = officers::import(&pool, file.as_bytes(), None, day(today), true).await;
        assert!(matches!(outcome, Ok(Outcome::Ready { .. })), "{outcome:?}");
    };
    let vic = "Vic Santos,vic@dlsu.edu.ph,VP,Finance\n";
    let new = "Nico Lim,nico@dlsu.edu.ph,AVP,Finance\n";
    import(vic, "2026-09-01").await;
    import(&format!("{vic}{new}"), "2026-10-01").await;
    assert_eq!(
        saved(&pool).await,
        [
            "vic@dlsu.edu.ph VP OPS FIN 2026-08-01 2027-07-31",
            "nico@dlsu.edu.ph AVP OPS FIN 2026-10-01 2027-07-31",
        ],
        "the first list starts with the year, and later officers start that day"
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn reads_the_cso_database_as_it_is(pool: PgPool) {
    add_year(&pool).await;
    let head = "Officer Count:,4,,,,,,,,,\n,,,,,,,,,,\n\
        I.D. NUMBER,SURNAME,FIRST NAME,MIDDLE NAME (MI),COLLEGE,COURSE,EMAIL,CONTACT NUMBER,\
        \"POSITION \n(AVP, VP, EVP, PRESIDENT)\",\"Division \n(Academics, HRD, etc)\",FACEBOOK LINK\n";
    let row = |who: &str, post: &str| {
        let (first, last) = who.split_once(' ').expect("two names");
        let user = first.to_lowercase();
        format!("120,{last},{first},M.,CCS,CS,{user}@dlsu.edu.ph,09,{post},link\n")
    };
    let good = [
        row("Paolo Reyes", "President,N/A"),
        row("Ella Tan", "EVP,Technology"),
        row("Vic Santos", "VP,Systems And Infrastructure"),
        row("Ana Lee", "AVP,Socio-Civic"),
    ];
    let import = async |rows: &str| {
        let file = format!("{head}{rows}");
        officers::import(&pool, file.as_bytes(), None, day("2026-09-01"), true)
            .await
            .expect("the import runs")
    };
    let Outcome::Rejected(problems) = import(&row("Ben Uy", "VP,Karaoke")).await else {
        panic!("accepted");
    };
    assert_eq!(
        problems,
        [
            "Row 4: there's no division called \"Karaoke\".",
            "Row 4: the position Vice President needs a committee.",
        ]
    );
    assert!(matches!(
        import(&good.concat()).await,
        Outcome::Ready { .. }
    ));
    assert_eq!(
        saved(&pool).await,
        [
            "paolo@dlsu.edu.ph PRES 2026-08-01 2027-07-31",
            "ella@dlsu.edu.ph EVP TECH 2026-08-01 2027-07-31",
            "vic@dlsu.edu.ph VP TECH SI 2026-08-01 2027-07-31",
            "ana@dlsu.edu.ph AVP EXT SOCIOCIVIC 2026-08-01 2027-07-31",
        ]
    );
    let name: String = sqlx::query_scalar("select full_name from people where email like 'ella%'")
        .fetch_one(&pool)
        .await
        .expect("one person");
    assert_eq!(name, "Ella Tan");
}
