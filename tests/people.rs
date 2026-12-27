//! Changing one officer during the year, and the history. Everyone here is made up.

mod common;

use axum::http::StatusCode;
use chrono::Days;
use lscs_core::{MIGRATIONS, years};
use serde_json::json;
use sqlx::PgPool;

use common::{WEB, World, id, send, session};

#[sqlx::test(migrator = "MIGRATIONS")]
async fn admins_find_people(pool: PgPool) {
    let world = World::new(pool).await;
    let found = async |search: &str| -> Vec<String> {
        let path = format!("/people?search={search}");
        let answer = world.as_admin("GET", &path, json!({})).await;
        let people = answer.body.as_array().expect("a list").clone();
        people
            .iter()
            .filter_map(|p| p["full_name"].as_str().map(str::to_owned))
            .collect()
    };
    assert_eq!(found("ana").await, ["Ana Lee"]);
    assert_eq!(found("MIA@").await, ["Mia Dee"]);
    assert_eq!(found("%25%25").await.len(), 0, "% isn't a wildcard");
    assert_eq!(found("a").await.len(), 0, "too short");
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn an_officer_is_replaced(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let rule = json!({ "role": "head", "position": "VP" });
    world.done("POST", &format!("{path}/rules"), rule).await;
    let toms = world.position("tom", "VP").await;
    let sams = world.position("sam", "AVP").await;
    let history = world.count("audit_log").await;
    let sam = json!({
        "email": "Sam@dlsu.edu.ph", "position": "VP", "committee": "SI", "ends": [toms, sams]
    });

    let preview = world
        .as_admin("POST", "/positions?preview=true", sam.clone())
        .await;
    assert_eq!(preview.status, StatusCode::OK, "{}", preview.body);
    assert_eq!(preview.body["gained"][0]["full_name"], "Sam Go");
    assert_eq!(preview.body["lost"][0]["full_name"], "Tom Chua");
    let warning = preview.body["warnings"].to_string();
    assert!(
        warning.contains("Tom Chua isn't in this year's member list"),
        "{warning}"
    );
    assert_eq!(world.find(&key, "tom").await.body["roles"], json!(["head"]));
    assert_eq!(
        world.count("audit_log").await,
        history,
        "a preview saves nothing"
    );

    let saved = world.as_admin("POST", "/positions", sam).await;
    assert_eq!(
        (saved.status, &saved.body["saved"]),
        (StatusCode::CREATED, &json!(true))
    );
    assert_eq!(world.find(&key, "tom").await.status, StatusCode::NOT_FOUND);
    let found = world.find(&key, "sam").await.body;
    assert_eq!(
        (&found["position_id"], &found["roles"]),
        (&json!("VP"), &json!(["head"]))
    );
    assert_eq!(world.count("audit_log").await, history + 3);

    // Sam's old position ended too.
    let found = world.find(&key, "sam").await.body;
    assert_eq!(found["positions"].as_array().map(Vec::len), Some(1));
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn an_officer_is_promoted(pool: PgPool) {
    let world = World::new(pool).await;
    let old = world.position("ana", "CT").await;
    let new = json!({
        "email": "ana@dlsu.edu.ph", "position": "AVP", "committee": "ACADS", "ends": [old]
    });
    let saved = world.as_admin("POST", "/positions", new.clone()).await;
    assert_eq!(saved.status, StatusCode::CREATED, "{}", saved.body);
    assert_eq!(saved.body["warnings"], json!([]));
    let ana = id(&world.pool, "ana").await;
    let ana = world
        .as_admin("GET", &format!("/people/{ana}"), json!({}))
        .await
        .body;
    let mut positions: Vec<_> = ana["positions"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|p| [&p["position"], &p["committee"]].map(|v| v.as_str().unwrap_or("")))
        .collect();
    positions.sort_unstable();
    // The old one is kept, as ended.
    let expected = [["AVP", "ACADS"], ["AVP", "FIN"], ["CT", "ACADS"]];
    assert_eq!(positions, expected);
    assert_eq!(ana["is_current"], true);

    let mut again = new;
    again["ends"] = json!([]);
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    let message = world.refused("POST", "/positions", again, status).await;
    assert_eq!(message, "They already have that position.");
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn someone_new_can_become_an_officer(pool: PgPool) {
    let world = World::new(pool).await;
    let mut noa = json!({ "email": "noa@dlsu.edu.ph", "position": "VP", "committee": "FIN" });
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    let message = world
        .refused("POST", "/positions", noa.clone(), status)
        .await;
    assert_eq!(message, "The name is missing.");
    noa["full_name"] = json!("Noa  Yu");
    let saved = world.as_admin("POST", "/positions", noa).await;
    assert_eq!(saved.status, StatusCode::CREATED);
    let warning = saved.body["warnings"].to_string();
    assert!(
        warning.contains("2 people are now Vice President, Finance"),
        "{warning}"
    );
    let noa = id(&world.pool, "noa").await;
    let noa = world
        .as_admin("GET", &format!("/people/{noa}"), json!({}))
        .await
        .body;
    assert_eq!(noa["full_name"], "Noa Yu");
    assert_eq!(noa["positions"][0]["starts_on"], json!(years::today()));
    assert_eq!(
        noa["positions"][0]["ends_on"],
        json!(years::today() + Days::new(300))
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_deputy_stops_with_their_position(pool: PgPool) {
    let world = World::new(pool).await;
    let sam = id(&world.pool, "sam").await;
    let deputy = json!({ "committee": "SI", "person_id": sam });
    world.done("POST", "/deputies", deputy).await;
    let deputy = world.position("sam", "DVP").await;
    let refused = StatusCode::UNPROCESSABLE_ENTITY;
    world
        .refused(
            "DELETE",
            &format!("/positions/{deputy}"),
            json!({}),
            refused,
        )
        .await;

    // As a trainee of the same committee, Sam can stay a deputy.
    let avp = world.position("sam", "AVP").await;
    let trainee = json!({
        "email": "sam@dlsu.edu.ph", "position": "CT", "committee": "SI", "ends": [avp]
    });
    world.done("POST", "/positions", trainee).await;
    assert_eq!(
        world
            .count("appointments where position_code = 'DVP'")
            .await,
        1
    );

    let trainee = world.position("sam", "CT").await;
    world
        .done("DELETE", &format!("/positions/{trainee}"), json!({}))
        .await;
    assert_eq!(
        world
            .count("appointments where position_code = 'DVP'")
            .await,
        0
    );
    assert_eq!(
        world
            .count("audit_log where action = 'deputy_removed'")
            .await,
        1
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn wrong_changes_are_refused(pool: PgPool) {
    let world = World::new(pool).await;
    let officers = world.count("appointments").await;
    let eli = world.position("eli", "EVP").await;
    let vic = world.position("vic", "VP").await;
    let (own, wrong) = (StatusCode::FORBIDDEN, StatusCode::UNPROCESSABLE_ENTITY);
    for (new, status, reason) in [
        (
            json!({ "email": "eli@dlsu.edu.ph", "position": "PRES" }),
            own,
            "your own position",
        ),
        (
            json!({ "email": "ana@dlsu.edu.ph", "position": "EVP", "division": "TECH", "ends": [eli] }),
            own,
            "your own position",
        ),
        (
            json!({ "email": "ana@dlsu.edu.ph", "position": "VP" }),
            wrong,
            "needs a committee",
        ),
        (
            json!({ "email": "new@gmail.com", "full_name": "New One", "position": "JO" }),
            wrong,
            "has to end in @dlsu.edu.ph",
        ),
        (
            json!({ "email": "ana@dlsu.edu.ph", "position": "VP", "committee": "RND" }),
            wrong,
            "There's no committee",
        ),
        (
            json!({ "email": "ana@dlsu.edu.ph", "position": "BOSS" }),
            wrong,
            "There's no position",
        ),
        (
            json!({ "email": "ana@dlsu.edu.ph", "position": "DVP", "committee": "FIN" }),
            wrong,
            "Deputy VPs",
        ),
        (
            json!({ "email": "ana@gmail.com", "full_name": "Ana", "position": "JO" }),
            wrong,
            "@dlsu.edu.ph",
        ),
        // The replacement isn't valid, so Vic has to keep the position.
        (
            json!({ "email": "ana@dlsu.edu.ph", "position": "VP", "committee": "SI", "division": "OPS", "ends": [vic] }),
            wrong,
            "isn't part of that division",
        ),
    ] {
        let message = world.refused("POST", "/positions", new, status).await;
        assert!(message.contains(reason), "{message}");
    }
    let nothing = format!("/positions/{}", id(&world.pool, "ana").await);
    world
        .refused("DELETE", &nothing, json!({}), StatusCode::NOT_FOUND)
        .await;
    world
        .refused("DELETE", &format!("/positions/{eli}"), json!({}), own)
        .await;
    assert_eq!(
        world.count("appointments").await,
        officers,
        "nothing changed"
    );
    assert_eq!(world.position("vic", "VP").await, vic);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn the_history_says_who_did_what(pool: PgPool) {
    let world = World::new(pool).await;
    world.tool("Docs").await;
    let vic = world.position("vic", "VP").await;
    world
        .done("DELETE", &format!("/positions/{vic}"), json!({}))
        .await;
    let history = async |query: &str| {
        let answer = world
            .as_admin("GET", &format!("/history{query}"), json!({}))
            .await;
        assert_eq!(answer.status, StatusCode::OK);
        answer.body.as_array().expect("a list").clone()
    };

    let all = history("").await;
    let actions: Vec<_> = all.iter().filter_map(|e| e["action"].as_str()).collect();
    assert_eq!(
        actions,
        [
            "officer_removed",
            "key_added",
            "role_added",
            "role_added",
            "app_added"
        ]
    );
    assert_eq!(all[0]["actor_name"], "Eli Ty");
    assert_eq!(all[0]["person_name"], "Vic Santos");
    assert_eq!(all[0]["detail"], "Vice President, Finance");

    let older = history(&format!("?before={}", all[3]["id"])).await;
    assert_eq!(older, all[4..]);
    let vic = id(&world.pool, "vic").await;
    assert_eq!(history(&format!("?person_id={vic}")).await, all[..1]);
    assert_eq!(history("?app=Docs").await, all[1..]);
    assert_eq!(history("?app=Other").await.len(), 0);

    let cookie = session(&world.pool, "tom").await;
    let headers = [("cookie", cookie.as_str()), ("origin", WEB)];
    let tom = send(&world.app, "GET", "/history", &headers, None).await;
    assert_eq!(
        tom.status,
        StatusCode::OK,
        "a Technology VP is a directory admin"
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn an_email_is_corrected(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let rule = json!({ "role": "head", "position": "VP" });
    world.done("POST", &format!("{path}/rules"), rule).await;
    let before = world.find(&key, "tom").await.body;
    let tom = session(&world.pool, "tom").await;
    let vic = session(&world.pool, "vic").await;

    let address = format!("/people/{}/email", id(&world.pool, "tom").await);
    let new = json!({ "email": " Thomas@dlsu.edu.ph " });
    world.done("PUT", &address, new).await;

    let mut expected = before.clone();
    expected["email"] = json!("thomas@dlsu.edu.ph");
    assert_eq!(
        world.find(&key, "thomas").await.body,
        expected,
        "only the email changes, not the id, positions or roles"
    );
    assert_eq!(world.find(&key, "tom").await.status, StatusCode::NOT_FOUND);
    let me = async |cookie: &str| {
        let headers = [("cookie", cookie)];
        send(&world.app, "GET", "/auth/me", &headers, None)
            .await
            .status
    };
    assert_eq!(me(&tom).await, StatusCode::UNAUTHORIZED, "signed out");
    assert_eq!(me(&vic).await, StatusCode::OK, "nobody else is");
    let history = world.as_admin("GET", "/history", json!({})).await.body;
    assert_eq!(
        (
            &history[0]["action"],
            &history[0]["person_name"],
            &history[0]["detail"]
        ),
        (
            &json!("email_corrected"),
            &json!("Tom Chua"),
            &json!("tom@dlsu.edu.ph to thomas@dlsu.edu.ph")
        )
    );

    // A corrected list finds the same person.
    let people = world.count("people").await;
    let list = common::OFFICERS.replace("tom@", "thomas@");
    lscs_core::officers::import(&world.pool, list.as_bytes(), None, years::today(), true)
        .await
        .expect("the import runs");
    assert_eq!(world.count("people").await, people);
    assert_eq!(world.find(&key, "thomas").await.body["id"], before["id"]);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn wrong_email_corrections_are_refused(pool: PgPool) {
    let world = World::new(pool).await;
    let history = world.count("audit_log").await;
    let address = async |user: &str| format!("/people/{}/email", id(&world.pool, user).await);
    let (tom, own) = (address("tom").await, address("eli").await);
    let nobody = format!("/people/{}/email", uuid::Uuid::nil());
    for (path, email, status, reason) in [
        (&own, "eli2@dlsu.edu.ph", StatusCode::FORBIDDEN, "your own"),
        (
            &tom,
            "ANA@dlsu.edu.ph",
            StatusCode::CONFLICT,
            "Someone else",
        ),
        (
            &tom,
            "tom@dlsu.edu.ph",
            StatusCode::UNPROCESSABLE_ENTITY,
            "already",
        ),
        (
            &tom,
            "tom@gmail.com",
            StatusCode::UNPROCESSABLE_ENTITY,
            "has to end in",
        ),
        (&tom, "", StatusCode::UNPROCESSABLE_ENTITY, "has to end in"),
        (&nobody, "x@dlsu.edu.ph", StatusCode::NOT_FOUND, "no person"),
    ] {
        let message = world
            .refused("PUT", path, json!({ "email": email }), status)
            .await;
        assert!(message.contains(reason), "{email}: {message}");
    }
    let new = json!({ "email": "thomas@dlsu.edu.ph" });
    for user in ["vic", "ana", "mia"] {
        let cookie = session(&world.pool, user).await;
        let headers = [("cookie", cookie.as_str()), ("origin", WEB)];
        let answer = send(&world.app, "PUT", &tom, &headers, Some(new.clone())).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{user}");
    }
    let signed_out = send(&world.app, "PUT", &tom, &[("origin", WEB)], Some(new)).await;
    assert_eq!(signed_out.status, StatusCode::UNAUTHORIZED);
    id(&world.pool, "tom").await;
    assert_eq!(world.count("audit_log").await, history, "nothing changed");
}
