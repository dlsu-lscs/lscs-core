//! What the tests of the web server share. Everyone here is made up.
#![allow(dead_code, reason = "each test file uses only some of these")]

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, header};
use chrono::{Days, NaiveDate};
use lscs_core::app::{self, App, Config};
use lscs_core::{auth, members, officers, years};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use url::Url;
use uuid::Uuid;

pub const WEB: &str = "https://core.example";

/// A year that covers today, with three officers and a regular member.
pub async fn set_up(pool: &PgPool) {
    let today: NaiveDate = years::today();
    years::add(pool, "Now", today - Days::new(30), today + Days::new(300))
        .await
        .expect("the year is added");
    let officers = "Name,Email,Position,Division
Vic Santos,vic@dlsu.edu.ph,VP,Finance
Ana Lee,ana@dlsu.edu.ph,AVP,Finance
Dom Co,dom@dlsu.edu.ph,AVP,Academics
";
    officers::import(pool, officers.as_bytes(), None, today, true)
        .await
        .expect("the import runs");
    let member = "Name,Email\nMia Dee,mia@dlsu.edu.ph\n";
    members::import(pool, member.as_bytes(), None, today, true)
        .await
        .expect("the import runs");
}

pub fn router(pool: &PgPool, issuer: &str) -> Router {
    app::router(App {
        pool: pool.clone(),
        config: Arc::new(Config {
            google_client_id: "core".to_owned(),
            google_client_secret: "secret".to_owned(),
            google_issuer: issuer.to_owned(),
            api_url: Url::parse("https://api.core.example").expect("a URL"),
            web_url: Url::parse(WEB).expect("a URL"),
        }),
    })
}

pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

pub async fn send(
    app: &Router,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Answer {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let body = match body {
        Some(json) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let request = request.body(body).expect("a request");
    answer(app.clone().oneshot(request).await.expect("an answer")).await
}

pub async fn answer(response: axum::response::Response) -> Answer {
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, usize::MAX).await.expect("a body");
    Answer {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

pub async fn id(pool: &PgPool, user: &str) -> Uuid {
    sqlx::query_scalar("select id from people where email = $1 || '@dlsu.edu.ph'")
        .bind(user)
        .fetch_one(pool)
        .await
        .expect("they exist")
}

pub async fn session(pool: &PgPool, user: &str) -> String {
    let token = auth::start_session(pool, id(pool, user).await).await;
    format!("lscs_core_session={}", token.expect("a session"))
}

pub const OFFICERS: &str = "Name,Email,Position,Division
Pia Reyes,pia@dlsu.edu.ph,PRES,
Eli Ty,eli@dlsu.edu.ph,EVP,Technology
Tom Chua,tom@dlsu.edu.ph,VP,Systems and Infrastructure
Vic Santos,vic@dlsu.edu.ph,VP,Finance
Ana Lee,ana@dlsu.edu.ph,AVP,Finance
Ana Lee,ana@dlsu.edu.ph,CT,Academics
Sam Go,sam@dlsu.edu.ph,AVP,Systems and Infrastructure
";

/// The server, with Eli (a directory admin) signed in.
pub struct World {
    pub pool: PgPool,
    pub app: Router,
    pub admin: String,
}

impl World {
    /// The ID of the position that someone holds now.
    pub async fn position(&self, user: &str, position: &str) -> String {
        let found: Uuid = sqlx::query_scalar(
            "select a.id from appointments a join people p on p.id = a.person_id
             where p.email = $1 || '@dlsu.edu.ph' and a.position_code = $2 and a.ends_on > $3",
        )
        .bind(user)
        .bind(position)
        .bind(years::today())
        .fetch_one(&self.pool)
        .await
        .expect("they have it");
        found.to_string()
    }

    pub async fn new(pool: PgPool) -> Self {
        let today = years::today();
        years::add(&pool, "Now", today - Days::new(30), today + Days::new(300))
            .await
            .expect("the year is added");
        officers::import(&pool, OFFICERS.as_bytes(), None, today, true)
            .await
            .expect("the import runs");
        let member = "Name,Email\nMia Dee,mia@dlsu.edu.ph\n";
        members::import(&pool, member.as_bytes(), None, today, true)
            .await
            .expect("the import runs");
        let app = router(&pool, "http://unused.example");
        let admin = session(&pool, "eli").await;
        Self { pool, app, admin }
    }

    pub async fn as_admin(&self, method: &str, path: &str, body: Value) -> Answer {
        let headers = [("cookie", self.admin.as_str()), ("origin", WEB)];
        send(&self.app, method, path, &headers, Some(body)).await
    }

    /// Does it, and returns the new item's ID if there is one.
    pub async fn done(&self, method: &str, path: &str, body: Value) -> String {
        let answer = self.as_admin(method, path, body).await;
        assert!(answer.status.is_success(), "{path}: {}", answer.body);
        answer.body["id"].as_str().unwrap_or_default().to_owned()
    }

    pub async fn refused(
        &self,
        method: &str,
        path: &str,
        body: Value,
        status: StatusCode,
    ) -> String {
        let answer = self.as_admin(method, path, body).await;
        assert_eq!(answer.status, status, "{path}: {}", answer.body);
        answer.body["error"].as_str().expect("a message").to_owned()
    }

    /// An app with the roles `head` and `admin`, and its key.
    pub async fn tool(&self, name: &str) -> (String, String) {
        let id = self.done("POST", "/apps", json!({ "name": name })).await;
        for role in ["head", "admin"] {
            let path = format!("/apps/{id}/roles");
            self.done("POST", &path, json!({ "code": role })).await;
        }
        let path = format!("/apps/{id}/keys");
        let key = self
            .as_admin("POST", &path, json!({ "name": "test" }))
            .await;
        assert_eq!(key.status, StatusCode::CREATED);
        (
            format!("/apps/{id}"),
            key.body["key"].as_str().expect("a key").to_owned(),
        )
    }

    pub async fn ask(&self, key: &str, method: &str, path: &str, body: Option<Value>) -> Answer {
        let bearer = format!("Bearer {key}");
        send(&self.app, method, path, &[("authorization", &bearer)], body).await
    }

    pub async fn find(&self, key: &str, user: &str) -> Answer {
        let body = json!({ "email": format!("{user}@dlsu.edu.ph") });
        self.ask(key, "POST", "/member", Some(body)).await
    }

    /// The names before the @ of everyone the tool gets.
    pub async fn list(&self, key: &str, query: &str) -> Vec<String> {
        let answer = self
            .ask(key, "GET", &format!("/members{query}"), None)
            .await;
        assert_eq!(answer.status, StatusCode::OK);
        let people = answer.body.as_array().expect("a list").clone();
        let user = |p: &Value| p["email"].as_str().map(|e| e.replace("@dlsu.edu.ph", ""));
        people.iter().filter_map(user).collect()
    }

    pub async fn count(&self, from: &str) -> i64 {
        sqlx::query_scalar(&format!("select count(*) from {from}"))
            .fetch_one(&self.pool)
            .await
            .expect("the query runs")
    }
}
