//! Sign-in and sign-up through Discord and Google (GitHub is in `github.rs`), and the app's
//! hand-over, against a local fake provider (no real network).
//!
//! The fake checks what a real provider checks: the client id and secret, the redirect URI,
//! the code (single use) and the PKCE verifier against the challenge the authorization URL
//! carried.

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::extract::{Form, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use common::*;
use factory_accounts::GoogleOAuthConfig;
use factory_accounts::config::DiscordOAuthConfig;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const CLIENT_ID: &str = "client-for-tests";
const LANDING: &str = "http://localhost:8080/";
const SIGNIN_PAGE: &str = "http://localhost:8080/signin";

fn s256(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

// ----- the fake provider ------------------------------------------------------------------------

#[derive(Default)]
struct FakeState {
    /// code -> (the user JSON its token reads, the PKCE challenge it was issued under)
    codes: HashMap<String, (Value, String)>,
    tokens: HashMap<String, Value>,
    issued_tokens: Vec<String>,
    token_requests: usize,
}

/// One stand-in for both Discord and Google: `POST /token`, `GET /users/@me` (Discord) and
/// `GET /userinfo` (Google) answer the same profile for a token.
struct FakeProvider {
    base: String,
    secret: String,
    callback: String,
    state: Arc<Mutex<FakeState>>,
}

impl FakeProvider {
    async fn start(callback: &str) -> Self {
        type Shared = State<(Arc<Mutex<FakeState>>, String, String)>;

        async fn token(
            State((st, secret, callback)): Shared,
            Form(form): Form<HashMap<String, String>>,
        ) -> (StatusCode, Json<Value>) {
            let mut st = st.lock().unwrap();
            st.token_requests += 1;
            let refused = (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "invalid_grant"})),
            );
            let field = |k: &str| form.get(k).map(String::as_str).unwrap_or_default();
            if field("client_id") != CLIENT_ID
                || field("client_secret") != secret
                || field("grant_type") != "authorization_code"
                || !field("redirect_uri").ends_with(&callback)
            {
                return refused;
            }
            // Single use: a code is gone after its first exchange, right or wrong.
            let Some((user, challenge)) = st.codes.remove(field("code")) else {
                return refused;
            };
            if s256(field("code_verifier")) != challenge {
                return refused;
            }
            let token = format!("tok-{}", Uuid::new_v4().simple());
            st.tokens.insert(token.clone(), user);
            st.issued_tokens.push(token.clone());
            (
                StatusCode::OK,
                Json(json!({"access_token": token, "token_type": "Bearer"})),
            )
        }

        async fn me(State((st, _, _)): Shared, headers: HeaderMap) -> (StatusCode, Json<Value>) {
            let st = st.lock().unwrap();
            let user = headers
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .and_then(|t| st.tokens.get(t).cloned());
            match user {
                Some(u) => (StatusCode::OK, Json(u)),
                None => (StatusCode::UNAUTHORIZED, Json(json!({"message": "401"}))),
            }
        }

        let state: Arc<Mutex<FakeState>> = Arc::default();
        // Built from parts so no secret scanner takes it for a real one.
        let secret = ["fake", "-provider-", &Uuid::new_v4().simple().to_string()].concat();
        let app = Router::new()
            .route("/token", post(token))
            .route("/users/@me", get(me))
            .route("/userinfo", get(me))
            .with_state((state.clone(), secret.clone(), callback.to_owned()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr: SocketAddr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.ok();
        });
        Self {
            base: format!("http://{addr}"),
            secret,
            callback: callback.to_owned(),
            state,
        }
    }

    /// The provider's consent screen: issues a code for `user` under the challenge the
    /// authorization URL carried.
    fn consent(&self, authorize_url: &str, user: Value) -> String {
        let challenge = param(authorize_url, "code_challenge");
        assert_eq!(param(authorize_url, "code_challenge_method"), "S256");
        assert!(param(authorize_url, "redirect_uri").ends_with(&self.callback));
        let code = format!("code-{}", Uuid::new_v4().simple());
        self.state
            .lock()
            .unwrap()
            .codes
            .insert(code.clone(), (user, challenge));
        code
    }

    fn token_requests(&self) -> usize {
        self.state.lock().unwrap().token_requests
    }

    fn issued_tokens(&self) -> Vec<String> {
        self.state.lock().unwrap().issued_tokens.clone()
    }
}

fn param(url: &str, key: &str) -> String {
    let parsed = url::Url::parse(url).unwrap_or_else(|_| panic!("not a URL: {url}"));
    parsed
        .query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
        .unwrap_or_else(|| panic!("{key} missing in {url}"))
}

// ----- the providers under test -----------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum P {
    Discord,
    Google,
}

impl P {
    fn slug(self) -> &'static str {
        match self {
            P::Discord => "discord",
            P::Google => "google",
        }
    }

    /// The profile the provider reports. `verified` is the provider's own mark on the address.
    fn user(self, id: &str, email: &str, verified: bool) -> Value {
        match self {
            P::Discord => json!({
                "id": id, "username": format!("user{id}"), "global_name": format!("Player {id}"),
                "email": email, "verified": verified,
            }),
            P::Google => json!({
                "sub": id, "email": email, "email_verified": verified, "name": format!("Player {id}"),
            }),
        }
    }

    fn linked(self, account: &Value) -> bool {
        match self {
            P::Discord => account["discord"].is_object(),
            P::Google => account["google_linked"] == true,
        }
    }
}

struct Setup {
    app: TestApp,
    fake: FakeProvider,
}

async fn setup(p: P) -> Setup {
    setup_with(p, |_| {}).await
}

async fn setup_with(
    p: P,
    tweak: impl FnOnce(&mut factory_accounts::AccountsConfig) + 'static,
) -> Setup {
    let callback = format!("/api/v1/auth/{}/callback", p.slug());
    let fake = FakeProvider::start(&callback).await;
    let (base, secret) = (fake.base.clone(), fake.secret.clone());
    let app = TestApp::builder()
        .config(move |cfg| {
            match p {
                P::Discord => {
                    let mut dc = DiscordOAuthConfig::new(CLIENT_ID, secret, &cfg.public_url);
                    dc.authorize_url = format!("{base}/oauth2/authorize");
                    dc.token_url = format!("{base}/token");
                    dc.api_base = base.clone();
                    cfg.discord = Some(dc);
                }
                P::Google => {
                    let mut google = GoogleOAuthConfig::new(CLIENT_ID, secret, &cfg.public_url);
                    google.authorize_url = format!("{base}/authorize");
                    google.token_url = format!("{base}/token");
                    google.userinfo_url = format!("{base}/userinfo");
                    cfg.google = Some(google);
                }
            }
            tweak(cfg);
        })
        .build()
        .await;
    Setup { app, fake }
}

impl Setup {
    fn start_path(&self, p: P) -> String {
        format!("/api/v1/auth/{}/start", p.slug())
    }

    fn callback_path(&self, p: P, code: &str, state: &str) -> String {
        format!(
            "/api/v1/auth/{}/callback?code={code}&state={state}",
            p.slug()
        )
    }

    /// The website flow in `client`: start, consent for `user`, callback. Returns the callback.
    async fn web(&self, p: P, client: &Client, user: Value) -> Resp {
        let start = client.get(&self.start_path(p)).await;
        assert_eq!(start.status, 302, "{}", start.text);
        let url = start.location().unwrap();
        let code = self.fake.consent(&url, user);
        client
            .get(&self.callback_path(p, &code, &param(&url, "state")))
            .await
    }

    async fn verified_user(&self, email: &str) -> User {
        let user = self.app.user(email).await;
        sqlx::query("UPDATE accounts SET email_verified_at = now() WHERE id = $1")
            .bind(user.id.0)
            .execute(&self.app.db.admin)
            .await
            .unwrap();
        user
    }
}

fn assert_error(resp: &Resp, base: &str, code: &str) {
    assert_eq!(resp.status, 302, "{}", resp.text);
    let location = resp.location().unwrap();
    assert!(location.starts_with(base), "{location}");
    assert_eq!(param(&location, "error"), code, "{location}");
    assert!(
        resp.set_cookie("hf_session").is_none(),
        "nobody is signed in"
    );
}

// ----- the cases, for each provider -------------------------------------------------------------

async fn a_new_identity_creates_a_confirmed_account(p: P) {
    let s = setup(p).await;
    let client = s.app.client();
    let resp = s
        .web(p, &client, p.user("700100", "New.Player@Example.org", true))
        .await;
    assert_eq!(resp.location().as_deref(), Some(LANDING), "{}", resp.text);
    assert!(resp.set_cookie("hf_session").is_some());
    assert!(resp.set_cookie("hf_oauth").unwrap().contains("Max-Age=0"));
    let me = client.get("/api/v1/auth/me").await;
    let account = &me.body["account"];
    assert_eq!(account["email"], "New.Player@Example.org");
    assert_eq!(account["email_verified"], true, "the provider verified it");
    assert_eq!(account["has_password"], false);
    assert_eq!(account["display_name"], "Player 700100");
    assert!(p.linked(account), "{account}");
    if let P::Discord = p {
        // The same record the link flow writes: the bot knows this person at once.
        assert_eq!(account["discord"]["user_id"], "700100");
        assert_eq!(account["discord"]["username"], "user700100");
        assert_eq!(
            account["support_sharing"], false,
            "consent is never implied"
        );
        let on = client
            .put("/api/v1/account/support-sharing", json!({"enabled": true}))
            .await;
        assert_eq!(on.status, 200, "{}", on.text);
    }
    // The access token is gone after the callback: nothing in the database holds it.
    let tokens = s.fake.issued_tokens();
    assert_eq!(tokens.len(), 1);
    let everything: String = sqlx::query_scalar(
        "SELECT coalesce(string_agg(t::text, ' '), '') FROM (
           SELECT a::text AS t FROM accounts a UNION ALL SELECT s::text FROM sessions s
           UNION ALL SELECT o::text FROM oauth_signin_states o
           UNION ALL SELECT h::text FROM oauth_handoffs h) x",
    )
    .fetch_one(&s.app.db.admin)
    .await
    .unwrap();
    assert!(!everything.contains(&tokens[0]));
    assert!(!everything.contains(&s.fake.secret));

    // The same identity signs in to the same account later, whatever address it reports now.
    let again = s.app.client();
    let resp = s
        .web(p, &again, p.user("700100", "changed@example.org", false))
        .await;
    assert_eq!(resp.location().as_deref(), Some(LANDING));
    let me2 = again.get("/api/v1/auth/me").await;
    assert_eq!(me2.body["account"]["id"], account["id"]);
    assert_eq!(s.app.count("SELECT count(*) FROM accounts").await, 1);
}

async fn a_verified_address_lands_in_the_existing_account(p: P) {
    let s = setup(p).await;
    let owner = s.verified_user("owner@example.org").await;
    let client = s.app.client();
    let resp = s
        .web(p, &client, p.user("700200", "Owner@Example.ORG", true))
        .await;
    assert_eq!(resp.location().as_deref(), Some(LANDING), "{}", resp.text);
    let me = client.get("/api/v1/auth/me").await;
    let account = &me.body["account"];
    assert_eq!(account["id"], owner.id.to_string());
    assert_eq!(
        account["email"], "owner@example.org",
        "the address stays as it was"
    );
    assert_eq!(account["has_password"], true, "the password still works");
    assert!(p.linked(account), "{account}");
    assert_eq!(s.app.count("SELECT count(*) FROM accounts").await, 1);
    // The owner's own session lives on.
    assert_eq!(owner.client.get("/api/v1/auth/me").await.status, 200);
}

async fn an_unverified_provider_address_signs_nobody_in(p: P) {
    let s = setup(p).await;
    let victim = s.verified_user("victim@example.org").await;
    let client = s.app.client();
    let resp = s
        .web(p, &client, p.user("700300", "victim@example.org", false))
        .await;
    assert_error(
        &resp,
        SIGNIN_PAGE,
        &format!("{}_email_unavailable", p.slug()),
    );
    assert_eq!(client.get("/api/v1/auth/me").await.status, 401);
    let me = victim.client.get("/api/v1/auth/me").await;
    assert!(
        !p.linked(&me.body["account"]),
        "the identity was not attached"
    );
    // No account is made for an unverified address either.
    let resp = s
        .web(
            p,
            &s.app.client(),
            p.user("700301", "fresh@example.org", false),
        )
        .await;
    assert_error(
        &resp,
        SIGNIN_PAGE,
        &format!("{}_email_unavailable", p.slug()),
    );
    assert_eq!(s.app.count("SELECT count(*) FROM accounts").await, 1);
}

async fn a_foreign_or_missing_state_is_refused_before_any_exchange(p: P) {
    let s = setup(p).await;
    let mismatch = format!("{}_state_mismatch", p.slug());
    let client = s.app.client();
    let start = client.get(&s.start_path(p)).await;
    let url = start.location().unwrap();
    let state = param(&url, "state");
    let code = s
        .fake
        .consent(&url, p.user("700400", "x@example.org", true));

    // A forged state, no state, and the right state from a browser that did not start it.
    let forged = client.get(&s.callback_path(p, &code, "forged")).await;
    assert_error(&forged, SIGNIN_PAGE, &mismatch);
    let none = client
        .get(&format!("/api/v1/auth/{}/callback?code={code}", p.slug()))
        .await;
    assert_error(&none, SIGNIN_PAGE, &mismatch);
    let other = s.app.client().get(&s.callback_path(p, &code, &state)).await;
    assert_error(&other, SIGNIN_PAGE, &mismatch);
    // That spent the state: the starting browser cannot use it any more either.
    let late = client.get(&s.callback_path(p, &code, &state)).await;
    assert_error(&late, SIGNIN_PAGE, &mismatch);
    // A state of another provider's flow is not accepted here.
    let other_provider = if let P::Discord = p {
        "google"
    } else {
        "discord"
    };
    let cross = client
        .get(&format!(
            "/api/v1/auth/{other_provider}/callback?code={code}&state={state}"
        ))
        .await;
    assert_eq!(cross.status, 302);
    assert!(cross.location().unwrap().contains("error="));
    // An expired state.
    let start = client.get(&s.start_path(p)).await;
    let url = start.location().unwrap();
    let code2 = s
        .fake
        .consent(&url, p.user("700401", "y@example.org", true));
    s.app.clock.advance(chrono::Duration::minutes(11));
    let expired = client
        .get(&s.callback_path(p, &code2, &param(&url, "state")))
        .await;
    assert_error(&expired, SIGNIN_PAGE, &mismatch);

    assert_eq!(s.fake.token_requests(), 0, "no code was exchanged");
    assert_eq!(s.app.count("SELECT count(*) FROM accounts").await, 0);

    // Cancel on the provider's page.
    let client = s.app.client();
    let start = client.get(&s.start_path(p)).await;
    let state = param(&start.location().unwrap(), "state");
    let denied = client
        .get(&format!(
            "/api/v1/auth/{}/callback?error=access_denied&state={state}",
            p.slug()
        ))
        .await;
    assert_error(&denied, SIGNIN_PAGE, &format!("{}_denied", p.slug()));
}

async fn a_replayed_code_or_callback_is_refused(p: P) {
    let s = setup(p).await;
    let client = s.app.client();
    let start = client.get(&s.start_path(p)).await;
    let url = start.location().unwrap();
    let state = param(&url, "state");
    let nonce = client.cookie("hf_oauth").unwrap();
    let code = s
        .fake
        .consent(&url, p.user("700500", "replay@example.org", true));
    let ok = client.get(&s.callback_path(p, &code, &state)).await;
    assert!(ok.set_cookie("hf_session").is_some(), "{}", ok.text);

    // The same callback again, with the nonce put back.
    let replayer = s.app.client();
    replayer.set_cookie("hf_oauth", &nonce);
    let replay = replayer.get(&s.callback_path(p, &code, &state)).await;
    assert_error(
        &replay,
        SIGNIN_PAGE,
        &format!("{}_state_mismatch", p.slug()),
    );

    // The used code under a fresh state: the provider refuses it.
    let fresh = s.app.client();
    let start = fresh.get(&s.start_path(p)).await;
    let state = param(&start.location().unwrap(), "state");
    let replay = fresh.get(&s.callback_path(p, &code, &state)).await;
    assert_error(&replay, SIGNIN_PAGE, &format!("{}_code_rejected", p.slug()));
    assert_eq!(s.app.count("SELECT count(*) FROM sessions").await, 1);
}

async fn a_provider_without_a_client_id_is_not_offered(p: P) {
    let app = TestApp::new().await;
    let start = app
        .client()
        .get(&format!("/api/v1/auth/{}/start", p.slug()))
        .await;
    assert_eq!(start.status, 404);
    assert_eq!(start.error_code(), format!("{}_not_configured", p.slug()));
    let listed = app.client().get("/api/v1/auth/providers").await;
    assert_eq!(listed.status, 200);
    assert_eq!(listed.body["providers"], json!([]));
    let s = setup(p).await;
    let listed = s.app.client().get("/api/v1/auth/providers").await;
    assert_eq!(listed.body["providers"], json!([p.slug()]));
}

macro_rules! for_each_provider {
    ($($case:ident),* $(,)?) => {
        mod discord {
            $(#[tokio::test] async fn $case() { super::$case(super::P::Discord).await })*
        }
        mod google {
            $(#[tokio::test] async fn $case() { super::$case(super::P::Google).await })*
        }
    };
}

for_each_provider!(
    a_new_identity_creates_a_confirmed_account,
    a_verified_address_lands_in_the_existing_account,
    an_unverified_provider_address_signs_nobody_in,
    a_foreign_or_missing_state_is_refused_before_any_exchange,
    a_replayed_code_or_callback_is_refused,
    a_provider_without_a_client_id_is_not_offered,
);

// ----- provider-specific and app cases ----------------------------------------------------------

#[tokio::test]
async fn a_verified_address_takes_over_an_account_that_never_proved_it() {
    let s = setup(P::Google).await;
    // Someone registered the address with a password and never confirmed it.
    let squatter = s.app.user("real.owner@example.org").await;
    let client = s.app.client();
    let resp = s
        .web(
            P::Google,
            &client,
            P::Google.user("700600", "real.owner@example.org", true),
        )
        .await;
    assert_eq!(resp.location().as_deref(), Some(LANDING), "{}", resp.text);
    let me = client.get("/api/v1/auth/me").await;
    assert_eq!(me.body["account"]["id"], squatter.id.to_string());
    assert_eq!(me.body["account"]["email_verified"], true);
    assert_eq!(
        me.body["account"]["has_password"], false,
        "the unproven password is gone"
    );
    assert_eq!(
        squatter.client.get("/api/v1/auth/me").await.status,
        401,
        "the earlier sessions ended"
    );
}

/// Gives an account a GitHub identity and a Discord link with sharing on, as a squatter could
/// through the link flows before proving the address.
async fn plant_identities(app: &TestApp, account: factory_accounts::AccountId) {
    sqlx::query(
        "UPDATE accounts SET github_user_id = 4242, discord_user_id = '9090',
             discord_username = 'squatter', discord_linked_at = now(), support_sharing = true
         WHERE id = $1",
    )
    .bind(account.0)
    .execute(&app.db.admin)
    .await
    .unwrap();
}

#[tokio::test]
async fn a_take_over_removes_the_identities_a_squatter_linked() {
    let s = setup(P::Google).await;
    let squatter = s.app.user("owner.two@example.org").await;
    plant_identities(&s.app, squatter.id).await;
    let client = s.app.client();
    let resp = s
        .web(
            P::Google,
            &client,
            P::Google.user("701000", "owner.two@example.org", true),
        )
        .await;
    assert_eq!(resp.location().as_deref(), Some(LANDING), "{}", resp.text);
    let account = &client.get("/api/v1/auth/me").await.body["account"];
    assert_eq!(account["id"], squatter.id.to_string());
    assert_eq!(account["google_linked"], true);
    assert_eq!(account["github_linked"], false, "the planted GitHub is gone");
    assert!(account["discord"].is_null(), "the planted Discord is gone");
    assert_eq!(account["support_sharing"], false);
}

#[tokio::test]
async fn a_first_proof_by_reset_mail_removes_the_identities_a_squatter_linked() {
    let s = setup(P::Google).await;
    let squatter = s.app.user("owner.three@example.org").await;
    plant_identities(&s.app, squatter.id).await;
    // The owner of the mailbox resets the password.
    let client = factory_accounts::ClientInfo {
        ip: "198.51.100.9",
        user_agent: None,
    };
    s.app
        .state
        .request_password_reset("owner.three@example.org", &client)
        .unwrap()
        .await
        .unwrap();
    let mail = s
        .app
        .mailer
        .sent()
        .into_iter()
        .rev()
        .find(|m| m.subject.contains("Reset"))
        .expect("reset mail");
    let owner = s.app.client();
    let done = owner
        .post(
            "/api/v1/auth/password-reset/confirm",
            json!({"token": token_from_mail(&mail), "new_password": "a brand new passphrase"}),
        )
        .await;
    assert!(done.status < 300, "{}", done.text);
    let row: (Option<i64>, Option<String>, bool) = sqlx::query_as(
        "SELECT github_user_id, discord_user_id, support_sharing FROM accounts WHERE id = $1",
    )
    .bind(squatter.id.0)
    .fetch_one(&s.app.db.admin)
    .await
    .unwrap();
    assert_eq!(row, (None, None, false));
    // A verified account keeps its identities through a reset.
    let verified = s.verified_user("kept@example.org").await;
    plant_identities(&s.app, verified.id).await;
    s.app
        .state
        .request_password_reset("kept@example.org", &client)
        .unwrap()
        .await
        .unwrap();
    let mail = s.app.mailer.last_to("kept@example.org").unwrap();
    owner
        .post(
            "/api/v1/auth/password-reset/confirm",
            json!({"token": token_from_mail(&mail), "new_password": "another new passphrase"}),
        )
        .await;
    let kept: Option<i64> =
        sqlx::query_scalar("SELECT github_user_id FROM accounts WHERE id = $1")
            .bind(verified.id.0)
            .fetch_one(&s.app.db.admin)
            .await
            .unwrap();
    assert_eq!(kept, Some(4242));
}

#[tokio::test]
async fn discord_sign_in_never_replaces_another_linked_discord_user() {
    let s = setup(P::Discord).await;
    let owner = s.verified_user("linked@example.org").await;
    sqlx::query(
        "UPDATE accounts SET discord_user_id = '111', discord_username = 'first',
             discord_linked_at = now(), support_sharing = true WHERE id = $1",
    )
    .bind(owner.id.0)
    .execute(&s.app.db.admin)
    .await
    .unwrap();
    let resp = s
        .web(
            P::Discord,
            &s.app.client(),
            P::Discord.user("222", "linked@example.org", true),
        )
        .await;
    assert_error(&resp, SIGNIN_PAGE, "discord_email_conflict");
    let me = owner.client.get("/api/v1/auth/me").await;
    assert_eq!(me.body["account"]["discord"]["user_id"], "111");
    assert_eq!(me.body["account"]["support_sharing"], true);
    // A link made by the older /account/discord route is not bound to the browser that started
    // it, so the linked Discord user does not sign in with an address of its own.
    let resp = s
        .web(
            P::Discord,
            &s.app.client(),
            P::Discord.user("111", "other@example.org", false),
        )
        .await;
    assert_error(&resp, SIGNIN_PAGE, "discord_already_linked");
    // With the account's own verified address it does, and from then on it may sign in.
    let resp = s
        .web(
            P::Discord,
            &s.app.client(),
            P::Discord.user("111", "linked@example.org", true),
        )
        .await;
    assert_eq!(resp.location().as_deref(), Some(LANDING));
    let client = s.app.client();
    let resp = s
        .web(
            P::Discord,
            &client,
            P::Discord.user("111", "other@example.org", false),
        )
        .await;
    assert_eq!(resp.location().as_deref(), Some(LANDING));
    assert_eq!(
        client.get("/api/v1/auth/me").await.body["account"]["id"],
        owner.id.to_string()
    );
}

#[tokio::test]
async fn return_to_is_kept_on_our_origins_only() {
    let s = setup_with(P::Google, |cfg| {
        cfg.allowed_origins = vec!["https://app.example.test".to_owned()];
    })
    .await;
    for (asked, landed) in [
        ("%2Faccount", "http://localhost:8080/account"),
        (
            "https%3A%2F%2Fapp.example.test%2Fhome",
            "https://app.example.test/home",
        ),
        ("https%3A%2F%2Fevil.example%2F", LANDING),
        ("%2F%2Fevil.example%2F", LANDING),
    ] {
        let client = s.app.client();
        let start = client
            .get(&format!("/api/v1/auth/google/start?return_to={asked}"))
            .await;
        let url = start.location().unwrap();
        let code = s.fake.consent(
            &url,
            // A new person each round: the same address under a new Google user is an email conflict.
            P::Google.user(
                &Uuid::new_v4().simple().to_string(),
                &format!("r-{}@example.org", Uuid::new_v4().simple()),
                true,
            ),
        );
        let resp = client
            .get(&s.callback_path(P::Google, &code, &param(&url, "state")))
            .await;
        assert_eq!(resp.location().as_deref(), Some(landed), "{asked}");
    }
}

/// The app's side: a verifier, its challenge and a loopback redirect.
struct AppSide {
    verifier: String,
    redirect: String,
}

impl AppSide {
    fn new() -> Self {
        Self {
            verifier: format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple()),
            redirect: "http://127.0.0.1:53682/signin/done".to_owned(),
        }
    }

    /// Starts in the app, consents in the system browser (which has no cookies of ours) and
    /// returns where the callback sent that browser.
    async fn run(&self, s: &Setup, p: P, user: Value) -> String {
        let app_client = s.app.client();
        let start = app_client
            .post(
                &format!("/api/v1/auth/{}/start", p.slug()),
                json!({"redirect_uri": self.redirect, "code_challenge": s256(&self.verifier)}),
            )
            .await;
        assert_eq!(start.status, 200, "{}", start.text);
        assert!(
            start.set_cookie("hf_oauth").is_none(),
            "the app flow sets no cookie"
        );
        let url = start.body["url"].as_str().unwrap().to_owned();
        let code = s.fake.consent(&url, user);
        let browser = s.app.client();
        let resp = browser
            .get(&s.callback_path(p, &code, &param(&url, "state")))
            .await;
        assert_eq!(resp.status, 302, "{}", resp.text);
        assert!(
            resp.set_cookie("hf_session").is_none(),
            "the browser gets no session"
        );
        resp.location().unwrap()
    }
}

async fn redeem(s: &Setup, handoff: &str, verifier: &str) -> Resp {
    s.app
        .client()
        .post(
            "/api/v1/auth/handoff",
            json!({"handoff": handoff, "code_verifier": verifier, "session_token": true}),
        )
        .await
}

#[tokio::test]
async fn the_app_receives_its_session_through_a_single_use_handoff() {
    let s = setup(P::Discord).await;
    let side = AppSide::new();
    let back = side
        .run(
            &s,
            P::Discord,
            P::Discord.user("700700", "app.user@example.org", true),
        )
        .await;
    assert!(
        back.starts_with("http://127.0.0.1:53682/signin/done?"),
        "{back}"
    );
    let handoff = param(&back, "handoff");

    let done = redeem(&s, &handoff, &side.verifier).await;
    assert_eq!(done.status, 200, "{}", done.text);
    assert_eq!(done.body["account"]["email"], "app.user@example.org");
    assert_eq!(done.body["account"]["discord"]["user_id"], "700700");
    let token = done.body["session_token"].as_str().unwrap().to_owned();
    let me = s
        .app
        .client()
        .bearer("GET", "/api/v1/auth/me", &token, None)
        .await;
    assert_eq!(me.status, 200);
    assert_eq!(me.body["account"]["email"], "app.user@example.org");

    // A second redemption fails.
    let again = redeem(&s, &handoff, &side.verifier).await;
    assert_eq!((again.status, again.error_code()), (400, "invalid_handoff"));
    // Nothing in the database can be turned into the session.
    let stored: i64 = s.app.count("SELECT count(*) FROM oauth_handoffs").await;
    assert_eq!(stored, 0);
}

#[tokio::test]
async fn a_handoff_needs_the_verifier_of_the_app_that_started_it() {
    let s = setup(P::Google).await;
    let side = AppSide::new();
    let back = side
        .run(
            &s,
            P::Google,
            P::Google.user("700800", "g@example.org", true),
        )
        .await;
    let handoff = param(&back, "handoff");
    // Someone who saw the redirect but not the verifier gets nothing, and the code is spent.
    let stolen = redeem(&s, &handoff, &"x".repeat(43)).await;
    assert_eq!(
        (stolen.status, stolen.error_code()),
        (400, "invalid_handoff")
    );
    let late = redeem(&s, &handoff, &side.verifier).await;
    assert_eq!((late.status, late.error_code()), (400, "invalid_handoff"));

    // An expired hand-over.
    let back = side
        .run(
            &s,
            P::Google,
            P::Google.user("700800", "g@example.org", true),
        )
        .await;
    s.app.clock.advance(chrono::Duration::minutes(6));
    let expired = redeem(&s, &param(&back, "handoff"), &side.verifier).await;
    assert_eq!(
        (expired.status, expired.error_code()),
        (400, "invalid_handoff")
    );
    assert_eq!(s.app.count("SELECT count(*) FROM sessions").await, 0);
}

#[tokio::test]
async fn an_app_start_needs_a_loopback_or_our_redirect_and_an_s256_challenge() {
    let s = setup_with(P::Google, |cfg| {
        cfg.allowed_origins = vec!["https://app.example.test".to_owned()];
    })
    .await;
    let challenge = s256("a-verifier-that-is-long-enough-for-pkce-rules-0001");
    let start = |redirect: &str, challenge: &str, method: Option<&str>| {
        let mut body = json!({"redirect_uri": redirect, "code_challenge": challenge});
        if let Some(m) = method {
            body["code_challenge_method"] = json!(m);
        }
        let client = s.app.client();
        async move { client.post("/api/v1/auth/google/start", body).await }
    };
    for ok in [
        "http://127.0.0.1:41234/cb",
        "http://[::1]:41234/cb",
        "http://localhost:41234/cb?x=1",
        "https://app.example.test/signin/done",
    ] {
        let resp = start(ok, &challenge, None).await;
        assert_eq!(resp.status, 200, "{ok}: {}", resp.text);
    }
    for bad in [
        "https://evil.example/cb",
        "http://evil.example/cb",
        "http://app.example.test/cb",
        "http://user:pw@127.0.0.1:41234/cb",
        "http://127.0.0.1:41234/cb#frag",
        "tauri://localhost/cb",
        "not a url",
    ] {
        let resp = start(bad, &challenge, None).await;
        assert_eq!(resp.status, 400, "{bad} was accepted");
        assert_eq!(
            resp.body["error"]["affected_ids"]["field"],
            "redirect_uri",
            "{bad}"
        );
    }
    let plain = start("http://127.0.0.1:1/cb", &challenge, Some("plain")).await;
    assert_eq!(plain.status, 400);
    let short = start("http://127.0.0.1:1/cb", "abc", None).await;
    assert_eq!(short.status, 400);

    // A failure in an app flow goes back to the app, named.
    let side = AppSide::new();
    let back = side
        .run(
            &s,
            P::Google,
            P::Google.user("700900", "u@example.org", false),
        )
        .await;
    assert!(
        back.starts_with("http://127.0.0.1:53682/signin/done?"),
        "{back}"
    );
    assert_eq!(param(&back, "error"), "google_email_unavailable");
}

#[tokio::test]
async fn the_providers_route_lists_discord_google_github_in_that_order() {
    let s = setup_with(P::Discord, |cfg| {
        cfg.google = Some(GoogleOAuthConfig::new(
            "g",
            ["s", "1"].concat(),
            "http://localhost:8080",
        ));
    })
    .await;
    let listed = s.app.client().get("/api/v1/auth/providers").await;
    assert_eq!(listed.body["providers"], json!(["discord", "google"]));
    let all = TestApp::builder()
        .github()
        .config(|cfg| {
            cfg.discord = Some(DiscordOAuthConfig::new(
                "d",
                ["s", "2"].concat(),
                "http://localhost:8080",
            ));
            cfg.google = Some(GoogleOAuthConfig::new(
                "g",
                ["s", "3"].concat(),
                "http://localhost:8080",
            ));
        })
        .build()
        .await;
    let listed = all.client().get("/api/v1/auth/providers").await;
    assert_eq!(
        listed.body["providers"],
        json!(["discord", "google", "github"])
    );
}
