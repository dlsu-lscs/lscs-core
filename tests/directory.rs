//! The officer and member lists. Everyone here is made up.

mod common;

use axum::http::StatusCode;
use chrono::Days;
use lscs_core::{MIGRATIONS, members, officers, years};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Answer, World, id, send, session};

async fn directory(world: &World, user: &str, query: &str) -> Answer {
    let cookie = session(&world.pool, user).await;
    let path = format!("/directory{query}");
    send(&world.app, "GET", &path, &[("cookie", &cookie)], None).await
}

fn names(list: &Value) -> Vec<&str> {
    let list = list.as_array().expect("a list").iter();
    list.filter_map(|item| item["full_name"].as_str().or(item["name"].as_str()))
        .collect()
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn only_leaders_see_the_lists(pool: PgPool) {
    let world = World::new(pool).await;
    // The President, an EVP, a Technology VP and another VP.
    for user in ["pia", "eli", "tom", "vic"] {
        let answer = directory(&world, user, "").await;
        assert_eq!(answer.status, StatusCode::OK, "{user}");
    }
    // An AVP, a Technology AVP and a regular member.
    for user in ["ana", "sam", "mia"] {
        let answer = directory(&world, user, "").await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{user}");
        assert!(answer.body["officers"].is_null() && answer.body["members"].is_null());
    }

    // Ana and Sam become deputies. Only Sam's makes them a directory admin.
    let pia = session(&world.pool, "pia").await;
    let headers = [("cookie", pia.as_str()), ("origin", common::WEB)];
    for (committee, user) in [("FIN", "ana"), ("SI", "sam")] {
        let person = id(&world.pool, user).await;
        let deputy = json!({ "committee": committee, "person_id": person });
        let added = send(&world.app, "POST", "/deputies", &headers, Some(deputy)).await;
        assert_eq!(added.status, StatusCode::CREATED);
    }
    assert_eq!(directory(&world, "sam", "").await.status, StatusCode::OK);
    assert_eq!(
        directory(&world, "ana", "").await.status,
        StatusCode::FORBIDDEN
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn lists_officers_members_and_vacancies(pool: PgPool) {
    let world = World::new(pool).await;
    let body = directory(&world, "vic", "").await.body;
    assert_eq!(
        names(&body["officers"]),
        [
            "Pia Reyes",
            "Eli Ty",
            "Vic Santos",
            "Tom Chua",
            "Ana Lee",
            "Sam Go",
            "Ana Lee"
        ],
        "highest first, and once for each position"
    );
    let vic = &body["officers"][2];
    assert_eq!(vic["email"], "vic@dlsu.edu.ph");
    assert_eq!(vic["position_name"], "Vice President");
    assert_eq!(vic["committee_name"], "Finance");
    assert_eq!(vic["division_name"], "Operations");
    assert_eq!(names(&body["members"]), ["Mia Dee"]);

    let vacancies = body["vacancies"].as_array().expect("a list");
    // 4 EVPs and 12 VPs are needed. One EVP and two VPs are there, and so is the President.
    assert_eq!(vacancies.len(), 3 + 10, "{vacancies:?}");
    assert_eq!(vacancies[0], "Executive Vice President, Externals");
    assert!(vacancies.contains(&json!("Vice President, Academics")));
    assert!(!vacancies.contains(&json!("Vice President, Finance")));

    // Someone whose position ended isn't listed anymore.
    let vic = world.position("vic", "VP").await;
    world
        .done("DELETE", &format!("/positions/{vic}"), json!({}))
        .await;
    let body = directory(&world, "eli", "").await.body;
    assert!(!names(&body["officers"]).contains(&"Vic Santos"));
    assert!(
        body["vacancies"]
            .to_string()
            .contains("Vice President, Finance")
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn earlier_years_are_kept_and_next_year_is_hidden(pool: PgPool) {
    let world = World::new(pool).await;
    let today = years::today();
    let past = today - Days::new(100);
    let next = today + Days::new(301);
    for (name, start, end) in [
        ("Before", today - Days::new(400), today - Days::new(31)),
        ("Next", next, next + Days::new(300)),
    ] {
        years::add(&world.pool, name, start, end)
            .await
            .expect("a year");
    }
    let row = |name: &str, user: &str| {
        format!("Name,Email,Position,Division\n{name},{user}@dlsu.edu.ph,VP,Finance\n")
    };
    for (list, year, day) in [
        (row("Old Timer", "old"), "Before", past),
        (row("Noa Yu", "noa"), "Next", today),
    ] {
        officers::import(&world.pool, list.as_bytes(), Some(year), day, true)
            .await
            .expect("the import runs");
    }
    let member = "Name,Email\nOda Sy,oda@dlsu.edu.ph\n";
    members::import(&world.pool, member.as_bytes(), Some("Before"), past, true)
        .await
        .expect("the import runs");

    let now = directory(&world, "vic", "").await.body;
    assert_eq!(now["year"]["name"], "Now");
    assert_eq!(names(&now["years"]), ["Now", "Before"]);
    let before = now["years"][1]["id"].as_str().expect("an ID");
    let before = directory(&world, "vic", &format!("?year={before}"))
        .await
        .body;
    assert_eq!(names(&before["officers"]), ["Old Timer"]);
    assert_eq!(names(&before["members"]), ["Oda Sy"]);

    let next: uuid::Uuid = sqlx::query_scalar("select id from officer_years where name = 'Next'")
        .fetch_one(&world.pool)
        .await
        .expect("the year");
    let next = directory(&world, "eli", &format!("?year={next}")).await;
    assert_eq!(next.status, StatusCode::NOT_FOUND);
    assert!(!next.body.to_string().contains("Noa"));

    // Holding a position only in an earlier year isn't enough to get in.
    let old = directory(&world, "old", "").await;
    assert_eq!(old.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn the_catalog_has_everything_to_choose_from(pool: PgPool) {
    let world = World::new(pool).await;
    let catalog = world.as_admin("GET", "/catalog", json!({})).await.body;
    let count = |name: &str| catalog[name].as_array().map(Vec::len);
    assert_eq!(count("positions"), Some(7));
    assert_eq!(
        (count("divisions"), count("committees"), count("areas")),
        (Some(4), Some(12), Some(4))
    );
    assert_eq!(catalog["positions"][0]["code"], "PRES");
    let finance = json!({ "code": "FIN", "name": "Finance", "parent": "OPS" });
    assert!(
        catalog["committees"]
            .as_array()
            .expect("a list")
            .contains(&finance)
    );
}
