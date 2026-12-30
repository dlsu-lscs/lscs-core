//! What each position may do. Everyone here is made up.

mod common;

use axum::http::StatusCode;
use lscs_core::MIGRATIONS;
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{WEB, World, id, send, session};

async fn can(world: &World, user: &str) -> Value {
    let cookie = session(&world.pool, user).await;
    let me = send(&world.app, "GET", "/auth/me", &[("cookie", &cookie)], None).await;
    assert_eq!(me.status, StatusCode::OK, "{user}");
    me.body["can"].clone()
}

fn only(manage_directory: bool, see_people: bool, set_deputies: bool) -> Value {
    json!({
        "manage_directory": manage_directory,
        "see_people": see_people,
        "set_deputies": set_deputies,
    })
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn the_web_app_is_told_what_each_person_may_do(pool: PgPool) {
    let world = World::new(pool).await;
    for (user, expected) in [
        ("pia", only(true, true, true)),    // President
        ("eli", only(true, true, true)),    // EVP
        ("tom", only(true, true, true)),    // Technology VP
        ("vic", only(false, true, true)),   // Another VP
        ("ana", only(false, false, false)), // AVP
        ("sam", only(false, false, false)), // Technology AVP
        ("mia", only(false, false, false)), // Regular member
    ] {
        assert_eq!(can(&world, user).await, expected, "{user}");
    }

    let pia = session(&world.pool, "pia").await;
    let headers = [("cookie", pia.as_str()), ("origin", WEB)];
    for (committee, user) in [("FIN", "ana"), ("SI", "sam")] {
        let deputy = json!({ "committee": committee, "person_id": id(&world.pool, user).await });
        let added = send(&world.app, "POST", "/deputies", &headers, Some(deputy)).await;
        assert_eq!(added.status, StatusCode::CREATED);
    }
    // A Technology deputy is a directory admin, but can't choose deputies.
    assert_eq!(can(&world, "sam").await, only(true, true, false));
    assert_eq!(can(&world, "ana").await, only(false, false, false));
}
