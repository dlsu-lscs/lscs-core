//! Connected tools: keys, roles, and what each tool can see. Everyone here is made up.

mod common;

use axum::http::StatusCode;
use chrono::{Days, NaiveDate};
use lscs_core::{MIGRATIONS, officers, years};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{OFFICERS, WEB, World, id, send, session};

// --- What tools see -------------------------------------------------------

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_tool_lists_the_officers(pool: PgPool) {
    let world = World::new(pool).await;
    let (_, key) = world.tool("Docs").await;
    let everyone = ["ana", "eli", "pia", "sam", "tom", "vic"];
    assert_eq!(
        world.list(&key, "").await,
        everyone,
        "without regular members"
    );
    for (query, expected) in [
        ("?position=VP", vec!["tom", "vic"]),
        ("?position_id=vp,evp", vec!["eli", "tom", "vic"]),
        ("?position=VP&position=PRES", vec!["pia", "tom", "vic"]),
        ("?committee=FIN", vec!["ana", "vic"]),
        ("?committee=ACADS", vec!["ana"]),
        ("?committee_id=CORE", vec!["eli", "pia"]),
        ("?division=TECH", vec!["eli", "sam", "tom"]),
        ("?committee=ACADS&position=AVP", vec![]),
        ("?committee=RND", vec![]),
        ("?position=", everyone.to_vec()),
    ] {
        assert_eq!(world.list(&key, query).await, expected, "{query}");
    }
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn old_field_names_still_work(pool: PgPool) {
    let world = World::new(pool).await;
    let (_, key) = world.tool("Docs").await;
    // Spaces around it and capital letters don't matter.
    let ana = world.find(&key, " ANA").await.body;
    assert_eq!(ana["id"], json!(id(&world.pool, "ana").await));
    assert_eq!(ana["full_name"], "Ana Lee");
    assert_eq!(
        (&ana["position_id"], &ana["committee_id"]),
        (&json!("AVP"), &json!("FIN"))
    );
    assert_eq!(ana["committee_name"], "Finance");
    assert_eq!(
        (&ana["division_id"], &ana["division_name"]),
        (&json!("OPS"), &json!("Operations"))
    );
    assert_eq!(ana["positions"].as_array().map(Vec::len), Some(2));
    assert_eq!(ana["positions"][1]["committee"], "ACADS");
    assert_eq!(ana["roles"], json!([]));

    let pia = world.find(&key, "pia").await.body;
    assert_eq!(
        (&pia["position_id"], &pia["committee_id"]),
        (&json!("PRES"), &json!("CORE"))
    );

    let committees = world.ask(&key, "GET", "/committees", None).await.body;
    let committees = committees["committees"].as_array().expect("a list").clone();
    assert_eq!(committees.len(), 13);
    let finance =
        json!({ "committee_id": "FIN", "committee_name": "Finance", "division_id": "OPS" });
    assert!(committees.contains(&finance));
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn regular_members_need_permission(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Links").await;
    let hidden = world.find(&key, "mia").await;
    assert_eq!(hidden.status, StatusCode::NOT_FOUND);
    assert_eq!(
        hidden.body,
        json!({ "error": "Not an LSCS member", "state": "absent" })
    );
    let stranger = world.find(&key, "nobody").await;
    assert_eq!(
        stranger.body, hidden.body,
        "the answer doesn't say who is a member"
    );

    world
        .done(
            "PUT",
            &path,
            json!({ "name": "Links", "can_check_members": true }),
        )
        .await;
    let mia = world.find(&key, "mia").await;
    assert_eq!(mia.status, StatusCode::OK);
    assert_eq!(
        (&mia.body["position_id"], &mia.body["committee_id"]),
        (&json!("MEM"), &Value::Null)
    );
    assert!(!world.list(&key, "").await.contains(&"mia".to_owned()));
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn revoking_a_key_works_right_away(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    assert!(key.starts_with("lscs_") && key.len() > 40);
    assert_eq!(world.find(&key, "ana").await.status, StatusCode::OK);

    let shown = world.as_admin("GET", "/apps", json!({})).await.body[0]["keys"][0].clone();
    assert!(shown["last_used_at"].is_string());
    assert_eq!(shown["ending"], json!(key[key.len() - 4..]));
    assert!(
        !shown.to_string().contains(&key),
        "the key is only shown once"
    );
    let hash = lscs_core::auth::hash(&key);
    let stored: Vec<u8> = sqlx::query_scalar("select key_hash from app_keys")
        .fetch_one(&world.pool)
        .await
        .expect("a key");
    assert_eq!(stored, hash);

    let revoke = format!("{path}/keys/{}", shown["id"].as_str().expect("an ID"));
    world.done("DELETE", &revoke, json!({})).await;
    assert_eq!(
        world.find(&key, "ana").await.status,
        StatusCode::UNAUTHORIZED
    );
    world
        .refused("DELETE", &revoke, json!({}), StatusCode::NOT_FOUND)
        .await;
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn keys_and_sign_ins_are_not_interchangeable(pool: PgPool) {
    let world = World::new(pool).await;
    let (_, key) = world.tool("Docs").await;
    let manage = world.ask(&key, "GET", "/apps", None).await;
    assert_eq!(manage.status, StatusCode::UNAUTHORIZED);
    let members = world.as_admin("GET", "/members", json!({})).await;
    assert_eq!(members.status, StatusCode::UNAUTHORIZED);
}

// --- Roles ----------------------------------------------------------------

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_rule_covers_everyone_it_describes(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let rules = format!("{path}/rules");
    let roles = async |user: &str| world.find(&key, user).await.body["roles"].clone();

    let tech_vps = json!({ "role": "head", "position": "VP", "division": "TECH" });
    let rule = world.done("POST", &rules, tech_vps.clone()).await;
    assert_eq!(roles("tom").await, json!(["head"]));
    assert_eq!(roles("vic").await, json!([]), "another division");
    assert_eq!(roles("sam").await, json!([]), "another position");

    world
        .done(
            "POST",
            &rules,
            json!({ "role": "admin", "committee": "SI" }),
        )
        .await;
    assert_eq!(roles("tom").await, json!(["admin", "head"]));
    assert_eq!(roles("sam").await, json!(["admin"]));
    assert_eq!(roles("eli").await, json!([]), "an EVP isn't in a committee");

    let twice = world
        .refused("POST", &rules, tech_vps, StatusCode::CONFLICT)
        .await;
    assert!(twice.contains("already has that rule"));
    world
        .done("DELETE", &format!("{rules}/{rule}"), json!({}))
        .await;
    assert_eq!(roles("tom").await, json!(["admin"]));
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_rule_follows_the_position(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let rule = json!({ "role": "head", "position": "VP", "committee": "SI" });
    world.done("POST", &format!("{path}/rules"), rule).await;

    // Sam replaces Tom today.
    let changed = OFFICERS
        .replace(
            "Tom Chua,tom@dlsu.edu.ph,VP,Systems and Infrastructure\n",
            "",
        )
        .replace("sam@dlsu.edu.ph,AVP", "sam@dlsu.edu.ph,VP");
    let today = years::today();
    officers::import(&world.pool, changed.as_bytes(), None, today, true)
        .await
        .expect("the import runs");
    assert_eq!(world.find(&key, "sam").await.body["roles"], json!(["head"]));
    assert_eq!(world.find(&key, "tom").await.status, StatusCode::NOT_FOUND);

    // Next year's VP gets it too, with no new rule.
    let next = today + Days::new(301);
    years::add(&world.pool, "Next", next, next + Days::new(300))
        .await
        .expect("a year");
    let list =
        "Name,Email,Position,Division\nNoa Yu,noa@dlsu.edu.ph,VP,Systems and Infrastructure\n";
    officers::import(&world.pool, list.as_bytes(), Some("Next"), today, true)
        .await
        .expect("the import runs");
    let holders = async |day: NaiveDate| -> Vec<String> {
        sqlx::query_scalar("select p.email from roles_on($1) r join people p on p.id = r.person_id")
            .bind(day)
            .fetch_all(&world.pool)
            .await
            .expect("the query runs")
    };
    assert_eq!(holders(today).await, ["sam@dlsu.edu.ph"]);
    assert_eq!(holders(next).await, ["noa@dlsu.edu.ph"]);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn rules_that_make_no_sense_are_refused(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, _) = world.tool("Docs").await;
    for (rule, reason) in [
        (
            json!({ "role": "owner", "position": "VP" }),
            "doesn't have that role",
        ),
        (json!({ "role": "head", "position": "BOSS" }), "no position"),
        (json!({ "role": "head", "division": "LAG" }), "no division"),
        (
            json!({ "role": "head", "committee": "RND" }),
            "no committee",
        ),
        (
            json!({ "role": "head", "division": "TECH", "committee": "SI" }),
            "not both",
        ),
        (
            json!({ "role": "head", "position": "EVP", "committee": "SI" }),
            "isn't in a committee",
        ),
        (
            json!({ "role": "head", "position": "PRES", "division": "INT" }),
            "leave both out",
        ),
    ] {
        let status = StatusCode::UNPROCESSABLE_ENTITY;
        let message = world
            .refused("POST", &format!("{path}/rules"), rule, status)
            .await;
        assert!(message.contains(reason), "{message}");
    }
    assert_eq!(world.count("role_rules").await, 0);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_role_is_given_to_one_person_and_taken_back(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let grants = format!("{path}/grants");
    let mia = json!({
        "role": "admin", "person_id": id(&world.pool, "mia").await, "reason": "Writes the guides"
    });
    let grant = world.done("POST", &grants, mia.clone()).await;
    // A role is enough to be found, even for a regular member.
    assert_eq!(
        world.find(&key, "mia").await.body["roles"],
        json!(["admin"])
    );
    assert!(world.list(&key, "").await.contains(&"mia".to_owned()));
    assert_eq!(world.list(&key, "?position=MEM").await, ["mia"]);

    let twice = world
        .refused("POST", &grants, mia, StatusCode::CONFLICT)
        .await;
    assert!(twice.contains("already have that role"));

    let access = world
        .as_admin("GET", &format!("{path}/access"), json!({}))
        .await
        .body;
    assert_eq!(access[0]["reason"], "Writes the guides");
    assert_eq!(access[0]["ends_on"], json!(years::today() + Days::new(300)));

    world
        .done("DELETE", &format!("{grants}/{grant}"), json!({}))
        .await;
    assert_eq!(world.find(&key, "mia").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_given_role_ends_with_its_date_or_the_membership(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let sam = id(&world.pool, "sam").await;
    let grant = json!({ "role": "admin", "person_id": sam, "reason": "Covers for Tom" });
    let grant = world.done("POST", &format!("{path}/grants"), grant).await;
    let set = async |sql: &str| {
        sqlx::query(sql)
            .execute(&world.pool)
            .await
            .expect("the update runs");
    };

    // Given last week and taken back today keeps the record, but not the role.
    set("update role_grants set starts_on = starts_on - 7").await;
    world
        .done("DELETE", &format!("{path}/grants/{grant}"), json!({}))
        .await;
    assert_eq!(world.find(&key, "sam").await.body["roles"], json!([]));
    assert_eq!(world.count("role_grants").await, 1);
    let again = format!("{path}/grants/{grant}");
    world
        .refused("DELETE", &again, json!({}), StatusCode::NOT_FOUND)
        .await;

    // Someone who is no longer an officer or member loses it early.
    set("update role_grants set ends_on = ends_on + 100").await;
    assert_eq!(
        world.find(&key, "sam").await.body["roles"],
        json!(["admin"])
    );
    set(
        "update appointments set ends_on = starts_on where person_id in
         (select id from people where email = 'sam@dlsu.edu.ph')",
    )
    .await;
    assert_eq!(world.count("roles_on(current_date)").await, 0);
    assert_eq!(world.find(&key, "sam").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn bad_grants_are_refused(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, _) = world.tool("Docs").await;
    let grants = format!("{path}/grants");
    let today = years::today();
    let ana = id(&world.pool, "ana").await;
    let eli = id(&world.pool, "eli").await;
    sqlx::query("insert into people (email, full_name) values ('old@dlsu.edu.ph', 'Old Timer')")
        .execute(&world.pool)
        .await
        .expect("they're added");
    let old = id(&world.pool, "old").await;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    for (grant, status, reason) in [
        (
            json!({ "role": "admin", "person_id": eli, "reason": "Me" }),
            StatusCode::FORBIDDEN,
            "your own",
        ),
        (
            json!({ "role": "admin", "person_id": old, "reason": "x" }),
            status,
            "aren't a member",
        ),
        (
            json!({ "role": "owner", "person_id": ana, "reason": "x" }),
            status,
            "doesn't have that role",
        ),
        (
            json!({ "role": "admin", "person_id": ana, "reason": " " }),
            status,
            "Write a reason",
        ),
        (
            json!({ "role": "admin", "person_id": ana, "reason": "x", "ends_on": today - Days::new(1) }),
            status,
            "end date",
        ),
        (
            json!({ "role": "admin", "person_id": ana, "reason": "x", "ends_on": today + Days::new(301) }),
            status,
            "end date",
        ),
    ] {
        let message = world.refused("POST", &grants, grant, status).await;
        assert!(message.contains(reason), "{message}");
    }
    assert_eq!(world.count("role_grants").await, 0);

    // Another admin gave Eli a role. Eli can't take it back either.
    sqlx::query(
        "insert into role_grants (app_id, role_code, person_id, reason, starts_on, ends_on)
         select id, 'admin', $1, 'x', $2, $2 from apps",
    )
    .bind(eli)
    .bind(today)
    .execute(&world.pool)
    .await
    .expect("it's added");
    let grant = world.as_admin("GET", "/apps", json!({})).await.body[0]["grants"][0]["id"].clone();
    let own = format!("{grants}/{}", grant.as_str().expect("an ID"));
    world
        .refused("DELETE", &own, json!({}), StatusCode::FORBIDDEN)
        .await;
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn access_says_why(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, _) = world.tool("Docs").await;
    let rules = format!("{path}/rules");
    world
        .done("POST", &rules, json!({ "role": "head", "position": "VP" }))
        .await;
    world
        .done(
            "POST",
            &rules,
            json!({ "role": "admin", "position": "PRES" }),
        )
        .await;
    // Two rules that both cover Tom are still one reason: being VP.
    world
        .done(
            "POST",
            &rules,
            json!({ "role": "head", "division": "TECH", "position": "VP" }),
        )
        .await;
    let access = world
        .as_admin("GET", &format!("{path}/access"), json!({}))
        .await
        .body;
    let found: Vec<_> = access
        .as_array()
        .expect("a list")
        .iter()
        .map(|a| [&a["full_name"], &a["role"], &a["position"]].map(|v| v.as_str().unwrap_or("")))
        .collect();
    assert_eq!(
        found,
        [
            ["Pia Reyes", "admin", "President"],
            [
                "Tom Chua",
                "head",
                "Vice President, Systems and Infrastructure"
            ],
            ["Vic Santos", "head", "Vice President, Finance"],
        ]
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn an_app_only_sees_and_changes_its_own(pool: PgPool) {
    let world = World::new(pool).await;
    let (docs, docs_key) = world.tool("Docs").await;
    let (links, links_key) = world.tool("Links").await;
    let rule = json!({ "role": "head", "position": "VP" });
    let rule = world.done("POST", &format!("{docs}/rules"), rule).await;
    let ana = json!({ "role": "admin", "person_id": id(&world.pool, "ana").await, "reason": "x" });
    let grant = world.done("POST", &format!("{docs}/grants"), ana).await;
    assert_eq!(
        world.find(&docs_key, "tom").await.body["roles"],
        json!(["head"])
    );
    assert_eq!(world.find(&links_key, "tom").await.body["roles"], json!([]));
    assert_eq!(world.find(&links_key, "ana").await.body["roles"], json!([]));

    for wrong in [
        format!("{links}/rules/{rule}"),
        format!("{links}/grants/{grant}"),
    ] {
        world
            .refused("DELETE", &wrong, json!({}), StatusCode::NOT_FOUND)
            .await;
    }
    assert_eq!(
        world.count("role_rules").await + world.count("role_grants").await,
        2
    );
}

// --- Managing apps --------------------------------------------------------

#[sqlx::test(migrator = "MIGRATIONS")]
async fn only_directory_admins_manage_apps(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, _) = world.tool("Docs").await;
    let some = id(&world.pool, "ana").await;
    let before = world.count("audit_log").await;
    // The VP for Finance, an AVP, a Technology AVP and a regular member.
    for user in ["vic", "ana", "sam", "mia"] {
        let cookie = session(&world.pool, user).await;
        let headers = [("cookie", cookie.as_str()), ("origin", WEB)];
        for (method, path, body) in [
            ("GET", "/apps".to_owned(), json!({})),
            ("POST", "/apps".to_owned(), json!({ "name": "Mine" })),
            ("PUT", path.clone(), json!({ "name": "Mine" })),
            ("DELETE", path.clone(), json!({})),
            ("POST", format!("{path}/keys"), json!({ "name": "mine" })),
            ("DELETE", format!("{path}/keys/{some}"), json!({})),
            ("POST", format!("{path}/roles"), json!({ "code": "mine" })),
            ("DELETE", format!("{path}/roles/head"), json!({})),
            ("POST", format!("{path}/rules"), json!({ "role": "admin" })),
            ("DELETE", format!("{path}/rules/{some}"), json!({})),
            (
                "POST",
                format!("{path}/grants"),
                json!({ "role": "admin", "person_id": some, "reason": "x" }),
            ),
            ("DELETE", format!("{path}/grants/{some}"), json!({})),
            ("GET", format!("{path}/access"), json!({})),
            ("GET", "/people?search=ana".to_owned(), json!({})),
            ("GET", format!("/people/{some}"), json!({})),
            (
                "POST",
                "/positions".to_owned(),
                json!({ "email": "mia@dlsu.edu.ph", "position": "PRES" }),
            ),
            ("DELETE", format!("/positions/{some}"), json!({})),
            ("GET", "/history".to_owned(), json!({})),
            ("GET", "/logs".to_owned(), json!({})),
        ] {
            let answer = send(&world.app, method, &path, &headers, Some(body)).await;
            assert_eq!(
                answer.status,
                StatusCode::FORBIDDEN,
                "{user}: {method} {path}"
            );
        }
    }
    assert_eq!(world.count("audit_log").await, before, "nothing changed");

    // Another site can't use an admin's sign-in.
    let headers = [
        ("cookie", world.admin.as_str()),
        ("origin", "https://evil.example"),
    ];
    let new = Some(json!({ "name": "Evil" }));
    let answer = send(&world.app, "POST", "/apps", &headers, new).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn names_and_codes_are_checked(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, _) = world.tool("Docs").await;
    let (taken, wrong) = (StatusCode::CONFLICT, StatusCode::UNPROCESSABLE_ENTITY);
    let roles = format!("{path}/roles");
    world
        .refused("POST", "/apps", json!({ "name": " Docs " }), taken)
        .await;
    world
        .refused("POST", "/apps", json!({ "name": " " }), wrong)
        .await;
    world
        .refused(
            "POST",
            &format!("{path}/keys"),
            json!({ "name": "" }),
            wrong,
        )
        .await;
    world
        .refused("POST", &roles, json!({ "code": "head" }), taken)
        .await;
    for code in ["", "Head", "two words", "9lives"] {
        world
            .refused("POST", &roles, json!({ "code": code }), wrong)
            .await;
    }
    let nowhere = format!("/apps/{}/roles", id(&world.pool, "ana").await);
    world
        .refused(
            "POST",
            &nowhere,
            json!({ "code": "x" }),
            StatusCode::NOT_FOUND,
        )
        .await;
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn things_in_use_cannot_be_removed(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let role = format!("{path}/roles/head");
    let rule = json!({ "role": "head", "position": "VP" });
    let rule = world.done("POST", &format!("{path}/rules"), rule).await;
    let message = world
        .refused("DELETE", &role, json!({}), StatusCode::CONFLICT)
        .await;
    assert!(message.contains("still in use"));
    world
        .done("DELETE", &format!("{path}/rules/{rule}"), json!({}))
        .await;
    world.done("DELETE", &role, json!({})).await;
    world
        .refused("DELETE", &role, json!({}), StatusCode::NOT_FOUND)
        .await;

    let message = world
        .refused("DELETE", &path, json!({}), StatusCode::CONFLICT)
        .await;
    assert!(message.contains("Revoke its keys first"));
    assert_eq!(world.find(&key, "ana").await.status, StatusCode::OK);

    let keys = world.as_admin("GET", "/apps", json!({})).await.body[0]["keys"].clone();
    let revoke = format!("{path}/keys/{}", keys[0]["id"].as_str().expect("an ID"));
    world.done("DELETE", &revoke, json!({})).await;
    world
        .done("POST", &format!("{path}/rules"), json!({ "role": "admin" }))
        .await;
    world.done("DELETE", &path, json!({})).await;
    assert_eq!(
        world.count("apps").await + world.count("role_rules").await,
        0
    );
    let kept = world
        .count("audit_log where app_name = 'Docs' and actor_id is not null")
        .await;
    assert_eq!(kept, 10, "the history outlasts the app");
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_rule_can_be_previewed(pool: PgPool) {
    let world = World::new(pool).await;
    let (path, key) = world.tool("Docs").await;
    let rules = format!("{path}/rules");
    let history = world.count("audit_log").await;
    let names = |list: &Value| -> Vec<String> {
        let list = list.as_array().expect("a list").iter();
        list.filter_map(|r| r["full_name"].as_str().map(str::to_owned))
            .collect()
    };
    let vps = json!({ "role": "head", "position": "VP" });

    let preview = world
        .as_admin("POST", &format!("{rules}?preview=true"), vps.clone())
        .await;
    assert_eq!(preview.status, StatusCode::OK);
    assert_eq!(names(&preview.body["gained"]), ["Tom Chua", "Vic Santos"]);
    assert_eq!(
        (&preview.body["saved"], &preview.body["id"]),
        (&json!(false), &Value::Null)
    );
    assert_eq!(world.count("role_rules").await, 0);
    assert_eq!(world.count("audit_log").await, history);

    let rule = world.done("POST", &rules, vps).await;
    // Tom is already covered, so a second rule for him gives nothing new.
    let si = json!({ "role": "head", "committee": "SI" });
    let saved = world.as_admin("POST", &rules, si).await;
    assert_eq!(names(&saved.body["gained"]), ["Sam Go"]);

    let remove = format!("{rules}/{rule}");
    let preview = world
        .as_admin("DELETE", &format!("{remove}?preview=true"), json!({}))
        .await;
    assert_eq!(names(&preview.body["lost"]), ["Vic Santos"]);
    assert_eq!(world.find(&key, "vic").await.body["roles"], json!(["head"]));
    let removed = world.as_admin("DELETE", &remove, json!({})).await;
    assert_eq!(
        (&removed.body["saved"], names(&removed.body["lost"])),
        (&json!(true), vec!["Vic Santos".to_owned()])
    );
    assert_eq!(world.find(&key, "vic").await.body["roles"], json!([]));
}
