//! Sign-in and the web routes, with a stand-in for Google. Everyone here is made up.

use std::sync::{Arc, LazyLock, Mutex};

use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD as BASE64;
use chrono::{Days, NaiveDate, Utc};
use lscs_core::app::{self, App, Config};
use lscs_core::{MIGRATIONS, auth, members, officers, years};
use rsa::pkcs1v15::SigningKey;
use rsa::signature::{SignatureEncoding, Signer};
use rsa::traits::PublicKeyParts;
use rsa::{RsaPrivateKey, sha2::Sha256};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use url::Url;
use uuid::Uuid;

const WEB: &str = "https://core.example";

/// A year that covers today, with three officers and a regular member.
async fn set_up(pool: &PgPool) {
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

fn router(pool: &PgPool, issuer: &str) -> Router {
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

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

async fn send(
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
    let response = app.clone().oneshot(request).await.expect("an answer");
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, usize::MAX).await.expect("a body");
    Answer {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

async fn id(pool: &PgPool, user: &str) -> Uuid {
    sqlx::query_scalar("select id from people where email = $1 || '@dlsu.edu.ph'")
        .bind(user)
        .fetch_one(pool)
        .await
        .expect("they exist")
}

async fn session(pool: &PgPool, user: &str) -> String {
    let token = auth::start_session(pool, id(pool, user).await).await;
    format!("lscs_core_session={}", token.expect("a session"))
}

// --- Permissions ----------------------------------------------------------

#[sqlx::test(migrator = "MIGRATIONS")]
async fn everything_needs_a_sign_in(pool: PgPool) {
    set_up(&pool).await;
    let app = router(&pool, "http://unused.example");
    for (method, path) in [
        ("GET", "/auth/me"),
        ("GET", "/deputies"),
        ("POST", "/deputies"),
    ] {
        for cookie in ["", "lscs_core_session=made-up"] {
            let headers = [("cookie", cookie), ("origin", WEB)];
            let answer = send(&app, method, path, &headers, Some(json!({}))).await;
            assert_eq!(answer.status, StatusCode::UNAUTHORIZED, "{method} {path}");
        }
    }
    assert_eq!(
        send(&app, "GET", "/health", &[], None).await.status,
        StatusCode::OK
    );
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn a_vp_sets_a_deputy(pool: PgPool) {
    set_up(&pool).await;
    let app = router(&pool, "http://unused.example");
    let vic = session(&pool, "vic").await;
    let ana = id(&pool, "ana").await;
    let headers = [("cookie", vic.as_str()), ("origin", WEB)];

    let list = send(&app, "GET", "/deputies", &headers, None).await.body;
    assert_eq!(
        list.as_array().map(Vec::len),
        Some(1),
        "only their committee"
    );
    assert_eq!(list[0]["committee"], "FIN");
    assert_eq!(list[0]["deputies"], json!([]));
    assert_eq!(list[0]["candidates"][0]["full_name"], "Ana Lee");

    let new = json!({ "committee": "FIN", "person_id": ana });
    let added = send(&app, "POST", "/deputies", &headers, Some(new)).await;
    assert_eq!(added.status, StatusCode::CREATED);
    let list = send(&app, "GET", "/deputies", &headers, None).await.body;
    assert_eq!(list[0]["deputies"][0]["full_name"], "Ana Lee");
    assert_eq!(list[0]["candidates"], json!([]));

    let me = send(
        &app,
        "GET",
        "/auth/me",
        &[("cookie", &session(&pool, "ana").await)],
        None,
    )
    .await;
    assert_eq!(me.body["positions"][0]["position"], "DVP");
    assert_eq!(me.body["positions"][1]["position"], "AVP");

    let path = format!("/deputies/FIN/{ana}");
    let removed = send(&app, "DELETE", &path, &headers, None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn others_see_nothing_and_are_refused(pool: PgPool) {
    set_up(&pool).await;
    let app = router(&pool, "http://unused.example");
    let new = json!({ "committee": "FIN", "person_id": id(&pool, "ana").await });
    for user in ["ana", "dom", "mia"] {
        let cookie = session(&pool, user).await;
        let headers = [("cookie", cookie.as_str()), ("origin", WEB)];
        let list = send(&app, "GET", "/deputies", &headers, None).await;
        assert_eq!(list.body, json!([]), "{user}");
        let added = send(&app, "POST", "/deputies", &headers, Some(new.clone())).await;
        assert_eq!(added.status, StatusCode::FORBIDDEN, "{user}");
    }
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn other_sites_cannot_make_changes(pool: PgPool) {
    set_up(&pool).await;
    let app = router(&pool, "http://unused.example");
    let vic = session(&pool, "vic").await;
    let new = json!({ "committee": "FIN", "person_id": id(&pool, "ana").await });
    let other_site = [("cookie", vic.as_str()), ("origin", "https://evil.example")];
    let no_origin = [("cookie", vic.as_str())];
    for headers in [&other_site[..], &no_origin[..]] {
        let added = send(&app, "POST", "/deputies", headers, Some(new.clone())).await;
        assert_eq!(added.status, StatusCode::FORBIDDEN);
        assert_eq!(
            send(&app, "POST", "/auth/logout", headers, None)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
    }
    let answer = send(&app, "GET", "/auth/me", &other_site, None).await;
    let allowed = answer.headers.get("access-control-allow-origin");
    assert!(allowed.is_none_or(|origin| origin == WEB));
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn access_ends_with_the_session_or_the_position(pool: PgPool) {
    set_up(&pool).await;
    let app = router(&pool, "http://unused.example");
    let me = async |cookie: &str| {
        send(&app, "GET", "/auth/me", &[("cookie", cookie)], None)
            .await
            .status
    };

    let vic = session(&pool, "vic").await;
    assert_eq!(me(&vic).await, StatusCode::OK);
    let out = send(
        &app,
        "POST",
        "/auth/logout",
        &[("cookie", &vic), ("origin", WEB)],
        None,
    )
    .await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert_eq!(me(&vic).await, StatusCode::UNAUTHORIZED);

    let vic = session(&pool, "vic").await;
    sqlx::query("update appointments set ends_on = $1")
        .bind(years::today() - Days::new(1))
        .execute(&pool)
        .await
        .expect("the update runs");
    assert_eq!(me(&vic).await, StatusCode::UNAUTHORIZED);

    let mia = session(&pool, "mia").await;
    assert_eq!(me(&mia).await, StatusCode::OK);
    sqlx::query("update sessions set expires_at = now()")
        .execute(&pool)
        .await
        .expect("the update runs");
    assert_eq!(me(&mia).await, StatusCode::UNAUTHORIZED);
}

// --- Google sign-in -------------------------------------------------------

fn new_key() -> RsaPrivateKey {
    RsaPrivateKey::new(&mut rand::thread_rng(), 2048).expect("a key")
}
static KEY: LazyLock<RsaPrivateKey> = LazyLock::new(new_key);
static WRONG_KEY: LazyLock<RsaPrivateKey> = LazyLock::new(new_key);

fn sign(key: &RsaPrivateKey, claims: &Value) -> String {
    let head = BASE64.encode(json!({ "alg": "RS256", "kid": "test" }).to_string());
    let text = format!("{head}.{}", BASE64.encode(claims.to_string()));
    let signature = SigningKey::<Sha256>::new(key.clone()).sign(text.as_bytes());
    format!("{text}.{}", BASE64.encode(signature.to_bytes()))
}

/// Starts a stand-in for Google that answers with whatever token is in `id_token`.
async fn google(id_token: Arc<Mutex<String>>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port");
    let url = format!("http://{}", listener.local_addr().expect("an address"));
    let settings = json!({
        "issuer": url,
        "authorization_endpoint": format!("{url}/authorize"),
        "token_endpoint": format!("{url}/token"),
        "jwks_uri": format!("{url}/keys"),
        "response_types_supported": ["code"],
        "subject_types_supported": ["public"],
        "id_token_signing_alg_values_supported": ["RS256"],
    });
    let keys = json!({ "keys": [{
        "kty": "RSA", "use": "sig", "alg": "RS256", "kid": "test",
        "n": BASE64.encode(KEY.n().to_bytes_be()), "e": BASE64.encode(KEY.e().to_bytes_be()),
    }] });
    let app = Router::new()
        .route(
            "/.well-known/openid-configuration",
            get(async || Json(settings)),
        )
        .route("/keys", get(async || Json(keys)))
        .route(
            "/token",
            post(async move || {
                let id_token = id_token.lock().expect("not poisoned").clone();
                Json(json!({ "access_token": "x", "token_type": "Bearer", "id_token": id_token }))
            }),
        );
    tokio::spawn(async move { axum::serve(listener, app).await });
    url
}

/// Signs in with these claims and returns where the browser ends up, and its session.
async fn sign_in(pool: &PgPool, key: &RsaPrivateKey, change: Value) -> (String, Option<String>) {
    let id_token = Arc::new(Mutex::new(String::new()));
    let issuer = google(id_token.clone()).await;
    let app = router(pool, &issuer);

    let start = send(&app, "GET", "/auth/google/login", &[], None).await;
    let to_google = Url::parse(location(&start)).expect("a URL");
    let param = |name: &str| {
        let found = to_google.query_pairs().find(|(key, _)| key == name);
        found
            .map(|(_, value)| value.into_owned())
            .unwrap_or_default()
    };
    assert_eq!(param("hd"), "dlsu.edu.ph");
    assert_eq!(param("code_challenge_method"), "S256");

    let now = Utc::now().timestamp();
    let mut claims = json!({
        "iss": issuer, "aud": "core", "sub": "1", "iat": now, "exp": now + 600,
        "nonce": param("nonce"), "email": "Vic@dlsu.edu.ph", "email_verified": true,
        "hd": "dlsu.edu.ph",
    });
    for (name, value) in change.as_object().expect("an object") {
        claims[name] = value.clone();
    }
    *id_token.lock().expect("not poisoned") = sign(key, &claims);

    let path = format!("/auth/google/callback?code=x&state={}", param("state"));
    let cookie = cookie(&start, "lscs_core_signing_in").expect("a cookie");
    let end = send(&app, "GET", &path, &[("cookie", &cookie)], None).await;
    (
        location(&end).to_owned(),
        self::cookie(&end, "lscs_core_session"),
    )
}

fn location(answer: &Answer) -> &str {
    let location = answer.headers.get(header::LOCATION);
    location.and_then(|l| l.to_str().ok()).unwrap_or("nowhere")
}

fn cookie(answer: &Answer, name: &str) -> Option<String> {
    let all = answer.headers.get_all(header::SET_COOKIE).iter();
    let set = all
        .filter_map(|c| c.to_str().ok())
        .find(|c| c.starts_with(name))?;
    for rule in ["HttpOnly", "Secure", "SameSite=Lax"] {
        assert!(set.contains(rule), "{name} needs {rule}");
    }
    set.split(';').next().map(str::to_owned)
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn members_and_officers_can_sign_in(pool: PgPool) {
    set_up(&pool).await;
    for change in [json!({}), json!({ "email": "mia@dlsu.edu.ph" })] {
        let (location, session) = sign_in(&pool, &KEY, change).await;
        assert_eq!(location, format!("{WEB}/"));
        let app = router(&pool, "http://unused.example");
        let cookie = session.expect("a session");
        let me = send(&app, "GET", "/auth/me", &[("cookie", &cookie)], None).await;
        assert_eq!(me.status, StatusCode::OK);
    }
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn refuses_accounts_that_are_not_members(pool: PgPool) {
    set_up(&pool).await;
    for change in [
        json!({ "email": "stranger@dlsu.edu.ph" }),
        json!({ "email_verified": false }),
        json!({ "hd": null }),
        json!({ "hd": "other.edu" }),
    ] {
        let (location, session) = sign_in(&pool, &KEY, change.clone()).await;
        assert_eq!(
            location,
            format!("{WEB}/login?error=not_member"),
            "{change}"
        );
        assert!(session.is_none());
    }
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn refuses_forged_or_reused_tokens(pool: PgPool) {
    set_up(&pool).await;
    let failed = format!("{WEB}/login?error=failed");
    for change in [
        json!({ "aud": "another-app" }),
        json!({ "iss": "https://evil.example" }),
        json!({ "nonce": "from-another-sign-in" }),
        json!({ "exp": 1 }),
    ] {
        let (location, session) = sign_in(&pool, &KEY, change.clone()).await;
        assert_eq!(location, failed, "{change}");
        assert!(session.is_none());
    }
    let (location, session) = sign_in(&pool, &WRONG_KEY, json!({})).await;
    assert_eq!(location, failed, "signed by someone else");
    assert!(session.is_none());
}

#[sqlx::test(migrator = "MIGRATIONS")]
async fn refuses_a_sign_in_that_started_in_another_browser(pool: PgPool) {
    let app = router(&pool, "http://unused.example");
    let path = "/auth/google/callback?code=x&state=theirs";
    for cookie in ["", "lscs_core_signing_in=mine:nonce:verifier"] {
        let answer = send(&app, "GET", path, &[("cookie", cookie)], None).await;
        assert_eq!(location(&answer), format!("{WEB}/login?error=failed"));
    }
    let cancelled = "/auth/google/callback?error=access_denied&state=mine";
    let cookie = [("cookie", "lscs_core_signing_in=mine:nonce:verifier")];
    let answer = send(&app, "GET", cancelled, &cookie, None).await;
    assert_eq!(location(&answer), format!("{WEB}/login?error=oauth_denied"));
}
