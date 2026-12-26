//! The log of requests. Everyone here is made up.

mod common;

use std::io::Write;
use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use lscs_core::MIGRATIONS;
use serde_json::{Value, json};
use sqlx::PgPool;

use common::World;

/// Collects what the server would print.
#[derive(Clone, Default)]
struct Printed(Arc<Mutex<Vec<u8>>>);
impl Write for Printed {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("no panics").extend(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

async fn logs(world: &World, query: &str) -> Vec<Value> {
    let answer = world
        .as_admin("GET", &format!("/logs{query}"), json!({}))
        .await;
    assert_eq!(answer.status, StatusCode::OK);
    answer.body.as_array().expect("a list").clone()
}

fn short(line: &Value) -> String {
    let text = |name: &str| line[name].as_str().unwrap_or("-").to_owned();
    let (source, request, reason) = (text("source"), text("request"), text("reason"));
    format!("{source} | {request} | {} | {reason}", line["status"])
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn requests_are_logged_without_personal_data(pool: PgPool) {
    let printed = Printed::default();
    let writer = printed.clone();
    // For the whole program, like the real server, so the other test prints here too.
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .init();

    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs\nfake line").await;
    world.list(&key, "?position=VP").await;
    world.find(&key, "ana").await;
    world.find(&key, "nobody").await;
    world.ask("lscs_wrong-key", "GET", "/members", None).await;
    world
        .as_admin("GET", "/people?search=santos", json!({}))
        .await;
    world.ask(&key, "GET", "/no/ana@dlsu.edu.ph", None).await;
    let shown = world.as_admin("GET", "/apps", json!({})).await.body[0]["keys"][0]["id"].clone();
    let revoke = format!("{path}/keys/{}", shown.as_str().expect("an ID"));
    world.done("DELETE", &revoke, json!({})).await;
    world.ask(&key, "GET", "/committees", None).await;

    let lines = logs(&world, "").await;
    let found: Vec<_> = lines.iter().map(short).collect();
    assert_eq!(
        found,
        [
            "Docs\nfake line | GET /committees | 401 | The key was revoked",
            "Unknown key | GET /members | 401 | The key is wrong",
            "Docs\nfake line | POST /member | 404 | -",
            "Docs\nfake line | POST /member | 200 | -",
            "Docs\nfake line | GET /members | 200 | -",
        ]
    );
    let problems = logs(&world, "?problems=true").await;
    assert_eq!(problems, lines[..3]);
    assert_eq!(logs(&world, "?source=Unknown%20key").await, lines[1..2]);
    assert_eq!(
        logs(&world, &format!("?before={}", lines[3]["id"])).await,
        lines[4..]
    );

    let printed = String::from_utf8(printed.0.lock().expect("no panics").clone()).expect("text");
    assert!(printed.contains("Web GET /people 200"), "{printed}");
    assert!(printed.contains("Unknown key GET /members 401"));
    assert!(printed.lines().all(|line| !line.starts_with("fake line")));
    let saved = json!(lines).to_string();
    let cookie = world.admin.split('=').nth(1).expect("a session");
    for secret in [
        "@dlsu",
        "santos",
        "Santos",
        "Ana",
        &key,
        "wrong-key",
        cookie,
    ] {
        assert!(!printed.contains(secret), "{secret} was printed");
        assert!(!saved.contains(secret), "{secret} was saved");
    }
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn the_log_cannot_fill_the_database(pool: PgPool) {
    let world = World::new(pool).await;
    sqlx::query(
        "insert into request_log (minute, source, request, status, slowest_ms)
         values (now() - interval '31 days', 'Old', 'GET /members', 200, 1)",
    )
    .execute(&world.pool)
    .await
    .expect("it's added");
    for attempt in 0..30 {
        world
            .ask(&format!("guess-{attempt}"), "GET", "/members", None)
            .await;
    }
    // One row, or two if the clock moved on to the next minute.
    assert!(world.count("request_log").await <= 2);
    let times: i64 = sqlx::query_scalar("select sum(times) from request_log")
        .fetch_one(&world.pool)
        .await
        .expect("the query runs");
    assert_eq!(times, 30);
}
