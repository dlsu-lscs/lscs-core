//! Google sign-in, sessions, and who is asking.

use std::collections::HashMap;

use anyhow::{Context, Result};
use axum::extract::{FromRequestParts, Query, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::Redirect;
use axum::{Extension, Json};
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use chrono::{DateTime, Days, NaiveDate, Utc};
use openidconnect::core::{
    CoreAuthDisplay, CoreAuthPrompt, CoreAuthenticationFlow, CoreErrorResponseType,
    CoreGenderClaim, CoreJsonWebKey, CoreJweContentEncryptionAlgorithm, CoreJwsSigningAlgorithm,
    CoreProviderMetadata, CoreRevocableToken, CoreRevocationErrorResponse,
    CoreTokenIntrospectionResponse, CoreTokenType,
};
use openidconnect::{
    AdditionalClaims, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EmptyExtraTokenFields,
    EndpointMaybeSet, EndpointNotSet, EndpointSet, IdTokenFields, IssuerUrl, Nonce,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, StandardErrorResponse,
    StandardTokenResponse, TokenResponse, reqwest,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::app::{App, Config, ErrorAnswer, Problem};
use crate::logs::Note;
use crate::years::today;

pub const SESSION: &str = "lscs_core_session";
const SIGNING_IN: &str = "lscs_core_signing_in";
const SESSION_DAYS: u64 = 7;

/// The signed-in person and the positions they hold today. Loaded again on every request, so
/// losing a position takes effect right away.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = Me)]
pub struct Actor {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    /// Highest first. Empty for regular members.
    pub positions: Vec<Held>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Held {
    pub position: String,
    pub position_name: String,
    pub division: Option<String>,
    pub division_name: Option<String>,
    pub committee: Option<String>,
    pub committee_name: Option<String>,
    pub area_name: Option<String>,
    pub starts_on: NaiveDate,
}

impl Actor {
    /// The President, EVPs, and the Technology VPs and their deputies.
    pub fn is_directory_admin(&self) -> bool {
        self.positions
            .iter()
            .any(|held| match held.position.as_str() {
                "PRES" | "EVP" => true,
                "VP" | "DVP" => held.division.as_deref() == Some("TECH"),
                _ => false,
            })
    }

    /// Refuses anyone else, such as "Only ... can import lists."
    pub fn require_admin(&self, what: &str) -> Result<(), Problem> {
        if self.is_directory_admin() {
            return Ok(());
        }
        Err(Problem::new(
            StatusCode::FORBIDDEN,
            format!(
                "Only the President, EVPs, and the Technology VPs and their deputies can {what}."
            ),
        ))
    }

    /// Nothing if they aren't a member or officer today.
    pub async fn load(pool: &PgPool, id: Uuid, today: NaiveDate) -> Result<Option<Self>> {
        let person: Option<(String, String)> = sqlx::query_as(
            "select email, full_name from people
             where id = $1 and id in (select person_id from people_on($2))",
        )
        .bind(id)
        .bind(today)
        .fetch_optional(pool)
        .await?;
        let Some((email, full_name)) = person else {
            return Ok(None);
        };
        let positions = held(pool, &[id], today).await?.remove(&id);
        Ok(Some(Self {
            id,
            email,
            full_name,
            positions: positions.unwrap_or_default(),
        }))
    }
}

/// The positions that each person holds on a day, highest first.
pub async fn held(
    pool: &PgPool,
    people: &[Uuid],
    day: NaiveDate,
) -> Result<HashMap<Uuid, Vec<Held>>> {
    #[derive(sqlx::FromRow)]
    struct Row {
        person_id: Uuid,
        #[sqlx(flatten)]
        held: Held,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "select a.person_id, a.position_code as position, p.name as position_name,
                a.division_code as division, d.name as division_name,
                a.committee_code as committee, c.name as committee_name,
                r.name as area_name, a.starts_on
         from appointments a
         join positions p on p.code = a.position_code
         left join divisions d on d.code = a.division_code
         left join committees c on c.code = a.committee_code
         left join areas r on r.code = a.area_code
         where a.person_id = any($1) and $2 between a.starts_on and a.ends_on
         order by p.rank, a.division_code, a.committee_code, a.area_code",
    )
    .bind(people)
    .bind(day)
    .fetch_all(pool)
    .await?;
    let mut held: HashMap<Uuid, Vec<Held>> = HashMap::new();
    for row in rows {
        held.entry(row.person_id).or_default().push(row.held);
    }
    Ok(held)
}

impl FromRequestParts<App> for Actor {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Problem> {
        if !parts.method.is_safe() {
            require_web_app(&parts.headers, &app.config)?;
        }
        let signed_out = || Problem::new(StatusCode::UNAUTHORIZED, "Sign in first.");
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar.get(SESSION).ok_or_else(signed_out)?;
        let person: Option<Uuid> = sqlx::query_scalar(
            "select person_id from sessions where token_hash = $1 and expires_at > now()",
        )
        .bind(hash(token.value()))
        .fetch_optional(&app.pool)
        .await?;
        let person = person.ok_or_else(signed_out)?;
        Self::load(&app.pool, person, today())
            .await?
            .ok_or_else(signed_out)
    }
}

/// Browsers say which site a change came from. This stops other sites from using someone's sign-in.
fn require_web_app(headers: &HeaderMap, config: &Config) -> Result<(), Problem> {
    let origin = headers.get(header::ORIGIN).and_then(|o| o.to_str().ok());
    if origin == Some(&config.web_url.origin().ascii_serialization()) {
        return Ok(());
    }
    Err(Problem::new(
        StatusCode::FORBIDDEN,
        "Changes can only be made from LSCS Core.",
    ))
}

/// The signed-in person
#[utoipa::path(get, path = "/auth/me", tag = "Sign-in", security(("session" = [])), responses(
    (status = 200, body = Actor),
    (status = 401, body = ErrorAnswer),
))]
pub async fn me(actor: Actor) -> Json<Actor> {
    Json(actor)
}

/// Sign out
#[utoipa::path(post, path = "/auth/logout", tag = "Sign-in", security(("session" = [])), responses(
    (status = 204, description = "Signed out"),
    (status = 403, description = "Not sent from the web app", body = ErrorAnswer),
))]
pub async fn logout(
    State(app): State<App>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), Problem> {
    require_web_app(&headers, &app.config)?;
    if let Some(token) = jar.get(SESSION) {
        sqlx::query("delete from sessions where token_hash = $1")
            .bind(hash(token.value()))
            .execute(&app.pool)
            .await?;
    }
    let gone = cookie(&app.config, SESSION, String::new(), time::Duration::ZERO);
    Ok((jar.add(gone), StatusCode::NO_CONTENT))
}

// --- Google ---------------------------------------------------------------

/// Google adds `hd` only for accounts that belong to an organization.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Organization {
    hd: Option<String>,
}
impl AdditionalClaims for Organization {}

type GoogleTokens = StandardTokenResponse<
    IdTokenFields<
        Organization,
        EmptyExtraTokenFields,
        CoreGenderClaim,
        CoreJweContentEncryptionAlgorithm,
        CoreJwsSigningAlgorithm,
    >,
    CoreTokenType,
>;
type GoogleClient = openidconnect::Client<
    Organization,
    CoreAuthDisplay,
    CoreGenderClaim,
    CoreJweContentEncryptionAlgorithm,
    CoreJsonWebKey,
    CoreAuthPrompt,
    StandardErrorResponse<CoreErrorResponseType>,
    GoogleTokens,
    CoreTokenIntrospectionResponse,
    CoreRevocableToken,
    CoreRevocationErrorResponse,
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

async fn google(config: &Config) -> Result<(GoogleClient, reqwest::Client)> {
    let http = reqwest::ClientBuilder::new()
        // Following redirects could send the secret to another site.
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(5))
        .build()?;
    let issuer = IssuerUrl::new(config.google_issuer.clone())?;
    let metadata = CoreProviderMetadata::discover_async(issuer, &http)
        .await
        .context("Couldn't reach Google")?;
    let callback = config.api_url.join("/auth/google/callback")?;
    let client = GoogleClient::from_provider_metadata(
        metadata,
        ClientId::new(config.google_client_id.clone()),
        Some(ClientSecret::new(config.google_client_secret.clone())),
    )
    .set_redirect_uri(RedirectUrl::from_url(callback));
    Ok((client, http))
}

/// Sends the browser to Google, and remembers this attempt in a short-lived cookie.
pub async fn login(State(app): State<App>, jar: CookieJar) -> (CookieJar, Redirect) {
    let (client, _) = match google(&app.config).await {
        Ok(google) => google,
        Err(error) => {
            tracing::error!("{error:#}");
            return (jar, back_to_sign_in(&app.config, "failed"));
        }
    };
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (url, state, nonce) = client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("email".to_owned()))
        .add_scope(Scope::new("profile".to_owned()))
        .add_prompt(CoreAuthPrompt::SelectAccount)
        .add_extra_param("hd", "dlsu.edu.ph")
        .set_pkce_challenge(challenge)
        .url();
    let attempt = [
        state.secret().as_str(),
        nonce.secret().as_str(),
        verifier.secret().as_str(),
    ]
    .join(":");
    let attempt = cookie(
        &app.config,
        SIGNING_IN,
        attempt,
        time::Duration::minutes(10),
    );
    (jar.add(attempt), Redirect::to(url.as_str()))
}

#[derive(Deserialize)]
pub struct Callback {
    code: Option<String>,
    state: Option<String>,
}

/// Google sends the browser back here.
pub async fn callback(
    State(app): State<App>,
    Query(query): Query<Callback>,
    Extension(note): Extension<Note>,
    jar: CookieJar,
) -> (CookieJar, Redirect) {
    let attempt = jar.get(SIGNING_IN).map(|c| c.value().to_owned());
    let used = cookie(&app.config, SIGNING_IN, String::new(), time::Duration::ZERO);
    let jar = jar.add(used);

    let person = match check(&app, query, attempt).await {
        Ok(person) => person,
        Err(SignInError::Refused(code, reason)) => {
            note.set("Sign-in", Some(reason));
            return (jar, back_to_sign_in(&app.config, code));
        }
        Err(SignInError::Failed(error)) => {
            note.set(
                "Sign-in",
                Some("Something went wrong with Google or LSCS Core"),
            );
            tracing::error!("Sign-in failed: {error:#}");
            return (jar, back_to_sign_in(&app.config, "failed"));
        }
    };
    match start_session(&app.pool, person).await {
        Ok(token) => {
            let length = time::Duration::days(SESSION_DAYS as i64);
            let session = cookie(&app.config, SESSION, token, length);
            (jar.add(session), Redirect::to(app.config.web_url.as_str()))
        }
        Err(error) => {
            tracing::error!("Sign-in failed: {error:#}");
            (jar, back_to_sign_in(&app.config, "failed"))
        }
    }
}

enum SignInError {
    /// The reason code that the web app explains, and the reason for the log.
    Refused(&'static str, &'static str),
    Failed(anyhow::Error),
}
impl<E: Into<anyhow::Error>> From<E> for SignInError {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

/// Google proves who someone is. Core's own list decides whether they get in.
async fn check(app: &App, query: Callback, attempt: Option<String>) -> Result<Uuid, SignInError> {
    let attempt = attempt.unwrap_or_default();
    let mut attempt = attempt.split(':');
    let (Some(state), Some(nonce), Some(verifier)) =
        (attempt.next(), attempt.next(), attempt.next())
    else {
        return Err(SignInError::Refused(
            "failed",
            "It took too long, or was started in another browser",
        ));
    };
    // Without this, someone could finish their own sign-in in another person's browser.
    if query.state.as_deref() != Some(state) {
        return Err(SignInError::Refused(
            "failed",
            "It took too long, or was started in another browser",
        ));
    }
    let Some(code) = query.code else {
        return Err(SignInError::Refused("oauth_denied", "Cancelled at Google"));
    };

    let (client, http) = google(&app.config).await?;
    let tokens = client
        .exchange_code(AuthorizationCode::new(code))?
        .set_pkce_verifier(PkceCodeVerifier::new(verifier.to_owned()))
        .request_async(&http)
        .await?;
    let id_token = tokens.id_token().context("Google sent no ID token")?;
    // Checks the signature, issuer, audience, expiry and nonce.
    let claims = id_token.claims(&client.id_token_verifier(), &Nonce::new(nonce.to_owned()))?;

    let is_dlsu = claims.additional_claims().hd.as_deref() == Some("dlsu.edu.ph");
    let (Some(email), Some(true), true) = (claims.email(), claims.email_verified(), is_dlsu) else {
        return Err(SignInError::Refused("not_member", "Not a DLSU account"));
    };
    let person: Option<Uuid> = sqlx::query_scalar("select id from people where email = lower($1)")
        .bind(email.as_str())
        .fetch_optional(&app.pool)
        .await?;
    match person {
        Some(id) if Actor::load(&app.pool, id, today()).await?.is_some() => Ok(id),
        _ => Err(SignInError::Refused(
            "not_member",
            "Not a current member or officer",
        )),
    }
}

/// Returns the secret that goes in the cookie.
pub async fn start_session(pool: &PgPool, person: Uuid) -> Result<String> {
    let token = CsrfToken::new_random_len(32).into_secret();
    let expires_at: DateTime<Utc> = Utc::now() + Days::new(SESSION_DAYS);
    sqlx::query("delete from sessions where expires_at < now()")
        .execute(pool)
        .await?;
    sqlx::query("insert into sessions (token_hash, person_id, expires_at) values ($1, $2, $3)")
        .bind(hash(&token))
        .bind(person)
        .bind(expires_at)
        .execute(pool)
        .await?;
    Ok(token)
}

/// How sessions and app keys are stored. They're long and random, so they need no slower hash.
pub fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

fn back_to_sign_in(config: &Config, reason: &str) -> Redirect {
    let mut url = config.web_url.clone();
    url.set_path("/login");
    url.set_query(Some(&format!("error={reason}")));
    Redirect::to(url.as_str())
}

fn cookie(
    config: &Config,
    name: &'static str,
    value: String,
    length: time::Duration,
) -> Cookie<'static> {
    Cookie::build((name, value))
        .path("/")
        .http_only(true)
        .secure(config.api_url.scheme() == "https")
        .same_site(SameSite::Lax)
        .max_age(length)
        .build()
}
