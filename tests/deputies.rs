//! Who can set Deputy VPs, and for whom. Everyone here is made up.

use chrono::NaiveDate;
use lscs_core::auth::Actor;
use lscs_core::deputies::{appoint, dismiss};
use lscs_core::{MIGRATIONS, officers, years};
use sqlx::PgPool;
use uuid::Uuid;

const OFFICERS: &str = "Name,Email,Position,Division
Paolo Reyes,pres@dlsu.edu.ph,President,N/A
Ella Tan,evp-tech@dlsu.edu.ph,EVP,Technology
Omar Sy,evp-ops@dlsu.edu.ph,EVP,Operations
Vic Santos,vp-si@dlsu.edu.ph,VP,Systems and Infrastructure
Dina Go,vp-di@dlsu.edu.ph,VP,Design and Interface
Ana Lee,avp1@dlsu.edu.ph,AVP,Systems and Infrastructure
Ben Uy,avp2@dlsu.edu.ph,AVP,Systems and Infrastructure
Cai Ang,trainee@dlsu.edu.ph,CT,Systems and Infrastructure
Dom Co,avp-di@dlsu.edu.ph,AVP,Design and Interface
";

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

async fn import(pool: &PgPool, file: &str, today: &str) {
    let outcome = officers::import(pool, file.as_bytes(), None, day(today), true).await;
    assert!(
        matches!(outcome, Ok(officers::Outcome::Ready { .. })),
        "{outcome:?}"
    );
}

async fn set_up(pool: &PgPool) {
    years::add(pool, "Y1", day("2026-08-01"), day("2027-07-31"))
        .await
        .expect("the year is added");
    import(pool, OFFICERS, "2026-08-01").await;
}

async fn id(pool: &PgPool, user: &str) -> Uuid {
    sqlx::query_scalar("select id from people where email = $1 || '@dlsu.edu.ph'")
        .bind(user)
        .fetch_one(pool)
        .await
        .expect("they exist")
}

/// Runs a change as someone, and returns the reason if it's refused.
async fn add(pool: &PgPool, actor: &str, committee: &str, user: &str, today: &str) -> String {
    let actor = Actor::load(pool, id(pool, actor).await, day(today)).await;
    let Ok(Some(actor)) = actor else {
        return "not an officer".to_owned();
    };
    match appoint(pool, &actor, committee, id(pool, user).await, day(today)).await {
        Ok(()) => "ok".to_owned(),
        Err(problem) => problem.message,
    }
}

async fn remove(pool: &PgPool, actor: &str, committee: &str, user: &str, today: &str) -> String {
    let actor = Actor::load(pool, id(pool, actor).await, day(today)).await;
    let actor = actor.expect("the query runs").expect("an officer");
    match dismiss(pool, &actor, committee, id(pool, user).await, day(today)).await {
        Ok(()) => "ok".to_owned(),
        Err(problem) => problem.message,
    }
}

async fn deputies(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "select concat_ws(' ', split_part(p.email, '@', 1), a.committee_code, a.starts_on, a.ends_on)
         from appointments a join people p on p.id = a.person_id
         where position_code = 'DVP' order by a.starts_on, p.email",
    )
    .fetch_all(pool)
    .await
    .expect("the query runs")
}

const REFUSED: &str = "You can't set deputies for this committee.";

#[sqlx::test(migrator = "MIGRATIONS")]
async fn only_the_right_officers_can_set_deputies(pool: PgPool) {
    set_up(&pool).await;
    for actor in ["pres", "evp-tech", "vp-si"] {
        assert_eq!(add(&pool, actor, "SI", "avp1", "2026-09-01").await, "ok");
        assert_eq!(remove(&pool, actor, "SI", "avp1", "2026-09-01").await, "ok");
    }
    for actor in ["evp-ops", "vp-di", "avp1", "avp2", "trainee"] {
        assert_eq!(add(&pool, actor, "SI", "avp1", "2026-09-01").await, REFUSED);
    }
    assert_eq!(
        add(&pool, "pres", "NOPE", "avp1", "2026-09-01").await,
        REFUSED
    );
    assert!(deputies(&pool).await.is_empty());
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_deputy_cannot_set_deputies(pool: PgPool) {
    set_up(&pool).await;
    assert_eq!(add(&pool, "vp-si", "SI", "avp1", "2026-09-01").await, "ok");
    assert_eq!(
        add(&pool, "avp1", "SI", "avp2", "2026-09-02").await,
        REFUSED
    );
    assert_eq!(
        remove(&pool, "vp-di", "SI", "avp1", "2026-09-02").await,
        REFUSED
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn deputies_come_from_the_committee(pool: PgPool) {
    set_up(&pool).await;
    let not_theirs = "A deputy has to be an AVP or trainee of this committee.";
    for person in ["avp-di", "vp-si", "evp-tech"] {
        assert_eq!(
            add(&pool, "pres", "SI", person, "2026-09-01").await,
            not_theirs
        );
    }
    assert_eq!(
        add(&pool, "vp-si", "SI", "trainee", "2026-09-01").await,
        "ok"
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_committee_has_two_deputies_at_most(pool: PgPool) {
    set_up(&pool).await;
    assert_eq!(add(&pool, "vp-si", "SI", "avp1", "2026-09-01").await, "ok");
    assert_eq!(
        add(&pool, "vp-si", "SI", "avp1", "2026-09-01").await,
        "They're already a deputy."
    );
    // Two people choosing the last deputy at the same moment.
    let (a, b) = tokio::join!(
        add(&pool, "vp-si", "SI", "avp2", "2026-09-01"),
        add(&pool, "evp-tech", "SI", "trainee", "2026-09-01"),
    );
    let full = "A committee can have two deputies at most. Remove one first.";
    assert!(
        [(&*a, &*b), (&*b, &*a)].contains(&("ok", full)),
        "{a} / {b}"
    );
    assert_eq!(deputies(&pool).await.len(), 2);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn changing_a_deputy_keeps_the_history(pool: PgPool) {
    set_up(&pool).await;
    add(&pool, "vp-si", "SI", "avp1", "2026-09-01").await;
    assert_eq!(
        remove(&pool, "evp-tech", "SI", "avp1", "2027-01-05").await,
        "ok"
    );
    assert_eq!(add(&pool, "vp-si", "SI", "avp2", "2027-01-05").await, "ok");
    assert_eq!(
        deputies(&pool).await,
        [
            "avp1 SI 2026-09-01 2027-01-04",
            "avp2 SI 2027-01-05 2027-07-31"
        ]
    );
    let log: Vec<String> = sqlx::query_scalar(
        "select concat_ws(' ', split_part(a.email, '@', 1), action, split_part(p.email, '@', 1))
         from audit_log l join people a on a.id = actor_id join people p on p.id = person_id
         order by l.id",
    )
    .fetch_all(&pool)
    .await
    .expect("the query runs");
    assert_eq!(
        log,
        [
            "vp-si deputy_added avp1",
            "evp-tech deputy_removed avp1",
            "vp-si deputy_added avp2",
        ]
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn importing_the_officer_list_again_keeps_deputies(pool: PgPool) {
    set_up(&pool).await;
    add(&pool, "vp-si", "SI", "avp1", "2026-09-01").await;
    add(&pool, "vp-si", "SI", "avp2", "2026-09-01").await;
    import(&pool, OFFICERS, "2026-10-01").await;
    assert_eq!(deputies(&pool).await.len(), 2);

    let without_ana = OFFICERS.replace(
        "Ana Lee,avp1@dlsu.edu.ph,AVP,Systems and Infrastructure\n",
        "Ana Lee,avp1@dlsu.edu.ph,AVP,Finance\n",
    );
    import(&pool, &without_ana, "2026-11-01").await;
    assert_eq!(
        deputies(&pool).await,
        [
            "avp1 SI 2026-09-01 2026-10-31",
            "avp2 SI 2026-09-01 2027-07-31"
        ],
        "someone who left the committee is no longer its deputy"
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_deputy_who_becomes_vp_is_no_longer_a_deputy(pool: PgPool) {
    set_up(&pool).await;
    add(&pool, "vp-si", "SI", "avp1", "2026-09-01").await;
    let promoted = OFFICERS
        .replace(
            "Vic Santos,vp-si@dlsu.edu.ph,VP,Systems and Infrastructure\n",
            "",
        )
        .replace("avp1@dlsu.edu.ph,AVP", "avp1@dlsu.edu.ph,VP");
    import(&pool, &promoted, "2026-11-01").await;
    assert_eq!(deputies(&pool).await, ["avp1 SI 2026-09-01 2026-10-31"]);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn nobody_can_make_themselves_a_deputy(pool: PgPool) {
    set_up(&pool).await;
    let two_positions =
        format!("{OFFICERS}Ella Tan,evp-tech@dlsu.edu.ph,AVP,Systems and Infrastructure\n");
    import(&pool, &two_positions, "2026-08-01").await;
    let own = "You can't change your own position.";
    assert_eq!(
        add(&pool, "evp-tech", "SI", "evp-tech", "2026-09-01").await,
        own
    );
    assert_eq!(
        add(&pool, "vp-si", "SI", "evp-tech", "2026-09-01").await,
        "ok"
    );
    assert_eq!(
        remove(&pool, "evp-tech", "SI", "evp-tech", "2026-09-02").await,
        own
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn nobody_can_set_deputies_after_their_year(pool: PgPool) {
    set_up(&pool).await;
    let answer = add(&pool, "vp-si", "SI", "avp1", "2027-08-01").await;
    assert_eq!(answer, "not an officer");
}
