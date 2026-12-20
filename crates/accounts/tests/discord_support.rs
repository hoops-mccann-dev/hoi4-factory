//! The Discord link (state bound to the session, single use, taken, denied, unlink), the one
//! sharing switch, Setup's per-project support state, and the support bot's read route with
//! its service token, consent check, minimal answer and read log.

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;

use axum::Json;
use axum::Router;
use axum::extract::Form;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::{get, post};
use common::*;
use factory_accounts::config::DiscordOAuthConfig;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const DISCORD_SECRET: &str = "discord-test-secret";
const BOT_TOKEN: &str = "bot-service-token-for-tests";

/// A stand-in for Discord: the code `code-<id>` exchanges for `tok-<id>`, which reads as user
/// `<id>`. Any other code or a wrong client secret is refused.
async fn fake_discord() -> String {
    async fn token(Form(form): Form<HashMap<String, String>>) -> (StatusCode, Json<Value>) {
        let ok = form.get("client_secret").map(String::as_str) == Some(DISCORD_SECRET)
            && form.get("grant_type").map(String::as_str) == Some("authorization_code");
        match form.get("code").and_then(|c| c.strip_prefix("code-")) {
            Some(id) if ok => (
                StatusCode::OK,
                Json(json!({"access_token": format!("tok-{id}"), "token_type": "Bearer"})),
            ),
            _ => (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "invalid_grant"})),
            ),
        }
    }
    async fn me(headers: HeaderMap) -> (StatusCode, Json<Value>) {
        let id = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer tok-"))
            .map(str::to_owned);
        match id {
            Some(id) => (
                StatusCode::OK,
                Json(json!({"id": id, "username": format!("user{id}"), "global_name": null})),
            ),
            None => (
                StatusCode::UNAUTHORIZED,
                Json(json!({"message": "401: Unauthorized"})),
            ),
        }
    }
    let app = Router::new()
        .route("/api/oauth2/token", post(token))
        .route("/api/users/@me", get(me));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    format!("http://{addr}")
}

async fn app_with_discord() -> TestApp {
    let base = fake_discord().await;
    TestApp::builder()
        .config(move |cfg| {
            let mut dc = DiscordOAuthConfig::new("1111", DISCORD_SECRET, &cfg.public_url);
            dc.authorize_url = format!("{base}/oauth2/authorize");
            dc.token_url = format!("{base}/api/oauth2/token");
            dc.api_base = format!("{base}/api");
            dc.return_url = "https://site.test/account".to_owned();
            cfg.discord = Some(dc);
            cfg.support_token_sha256 = Some(Sha256::digest(BOT_TOKEN.as_bytes()).to_vec());
        })
        .build()
        .await
}

async fn signup_token(app: &TestApp, email: &str) -> (Client, String) {
    let client = app.client();
    let resp = client
        .post(
            "/api/v1/auth/signup",
            json!({"email": email, "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    assert_eq!(resp.status, 201, "{}", resp.text);
    let token = resp.body["session_token"].as_str().unwrap().to_owned();
    (client, token)
}

/// Starts a link and returns the state from Discord's authorization URL.
async fn start(client: &Client, token: &str) -> String {
    let resp = client
        .bearer("POST", "/api/v1/account/discord/start", token, None)
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let url = url::Url::parse(resp.body["url"].as_str().unwrap()).unwrap();
    let q: HashMap<String, String> = url.query_pairs().into_owned().collect();
    assert_eq!(q["scope"], "identify", "identify only");
    assert_eq!(q["response_type"], "code");
    assert_eq!(q["client_id"], "1111");
    assert!(q["redirect_uri"].ends_with("/api/v1/account/discord/callback"));
    q["state"].clone()
}

/// Discord's redirect back, from a browser with no session cookie. Returns the Location.
async fn callback(app: &TestApp, query: &str) -> String {
    let (status, headers, _) = app
        .client()
        .raw(
            "GET",
            &format!("/api/v1/account/discord/callback?{query}"),
            Vec::new(),
            &[],
        )
        .await;
    assert!(
        (300..400).contains(&status),
        "redirect expected, got {status}"
    );
    headers[header::LOCATION].to_str().unwrap().to_owned()
}

async fn bot(app: &TestApp, discord_id: &str, token: Option<&str>) -> Resp {
    let auth = token.map(|t| format!("Bearer {t}"));
    let mut extra: Vec<(&str, &str)> = Vec::new();
    if let Some(a) = &auth {
        extra.push(("authorization", a.as_str()));
    }
    app.client()
        .send(
            "GET",
            &format!("/api/v1/support/discord/{discord_id}?context=help-thread"),
            None,
            &extra,
        )
        .await
}

#[tokio::test]
async fn a_discord_user_is_linked_once_per_state_and_per_account_and_can_be_unlinked() {
    let app = app_with_discord().await;
    let (client, token) = signup_token(&app, "linker@example.org").await;

    // Signed out, no link can start.
    let resp = app
        .client()
        .send("POST", "/api/v1/account/discord/start", None, &[])
        .await;
    assert_eq!(resp.status, 401);

    let state = start(&client, &token).await;
    let to = callback(&app, &format!("code=code-424242&state={state}")).await;
    assert_eq!(to, "https://site.test/account?discord=linked");
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert_eq!(me.body["account"]["discord"]["user_id"], "424242");
    assert_eq!(me.body["account"]["discord"]["username"], "user424242");
    assert_eq!(me.body["account"]["support_sharing"], false);

    // A state works once. A made-up state, or none, is expired.
    let to = callback(&app, &format!("code=code-424242&state={state}")).await;
    assert!(to.ends_with("discord=error&reason=expired"), "{to}");
    let to = callback(&app, "code=code-1&state=made-up").await;
    assert!(to.ends_with("discord=error&reason=expired"), "{to}");
    let to = callback(&app, "code=code-1").await;
    assert!(to.ends_with("discord=error&reason=expired"), "{to}");

    // Cancel on Discord's page, and a code Discord refuses.
    let state = start(&client, &token).await;
    let to = callback(&app, &format!("error=access_denied&state={state}")).await;
    assert!(to.ends_with("discord=error&reason=denied"), "{to}");
    let state = start(&client, &token).await;
    let to = callback(&app, &format!("code=wrong&state={state}")).await;
    assert!(to.ends_with("discord=error&reason=failed"), "{to}");

    // The same Discord user cannot be linked to a second account.
    let (other, other_token) = signup_token(&app, "second@example.org").await;
    let state = start(&other, &other_token).await;
    let to = callback(&app, &format!("code=code-424242&state={state}")).await;
    assert!(to.ends_with("discord=error&reason=taken"), "{to}");
    let theirs = other
        .bearer("GET", "/api/v1/auth/me", &other_token, None)
        .await;
    assert!(theirs.body["account"]["discord"].is_null());

    // A state dies with its session: signed out before Discord answers, nothing is linked.
    let state = start(&other, &other_token).await;
    let resp = other
        .bearer("POST", "/api/v1/auth/signout", &other_token, None)
        .await;
    assert!(resp.status < 300, "{}", resp.text);
    let to = callback(&app, &format!("code=code-777&state={state}")).await;
    assert!(to.ends_with("discord=error&reason=expired"), "{to}");

    // Unlink clears the link and sharing. The id is free for another account then.
    let resp = client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["account"]["support_sharing"], true);
    let resp = client
        .bearer("DELETE", "/api/v1/account/discord", &token, None)
        .await;
    assert_eq!(resp.status, 204, "{}", resp.text);
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert!(me.body["account"]["discord"].is_null());
    assert_eq!(me.body["account"]["support_sharing"], false);
}

#[tokio::test]
async fn the_bot_reads_only_shared_state_with_its_token_and_every_read_is_logged() {
    let app = app_with_discord().await;
    let (client, token) = signup_token(&app, "helped@example.org").await;

    // Sharing cannot be turned on before Discord is linked.
    let resp = client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    assert_eq!(resp.status, 409, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "discord_not_linked");

    // A synced project with a support state. Writing the state leaves the version alone.
    let id = Uuid::new_v4();
    let path = format!("/api/v1/sync/projects/{id}");
    let resp = client
        .bearer(
            "PUT",
            &path,
            &token,
            Some(json!({"name": "My mod", "mod_folder": "my_mod",
                        "git_remote": "https://secret@example.org/r.git",
                        "config": {"path": "C:/Users/someone/mod"}, "base_version": 0})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let state = json!({"schema": 1, "edition": "desktop", "step": "components",
                       "status": "failed", "os": {"family": "windows"},
                       "last_errors": [{"signature": "NODE_UNSUPPORTED"}]});
    let resp = client
        .bearer(
            "PUT",
            &format!("{path}/support-state"),
            &token,
            Some(json!({"support_state": state})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["support_state"]["step"], "components");
    let list = client
        .bearer("GET", "/api/v1/sync/projects", &token, None)
        .await;
    assert_eq!(list.body["projects"][0]["version"], 1, "{}", list.text);
    assert_eq!(
        list.body["projects"][0]["support_state"]["status"],
        "failed"
    );
    for bad in [json!({"step": "x"}), json!([1]), json!("text")] {
        let resp = client
            .bearer(
                "PUT",
                &format!("{path}/support-state"),
                &token,
                Some(json!({"support_state": bad})),
            )
            .await;
        assert_eq!(resp.status, 400, "{}", resp.text);
    }
    let resp = client
        .bearer(
            "PUT",
            &format!("/api/v1/sync/projects/{}/support-state", Uuid::new_v4()),
            &token,
            Some(json!({"support_state": {"schema": 1}})),
        )
        .await;
    assert_eq!(resp.status, 404, "{}", resp.text);

    // Linked but not shared: the bot learns nothing, and cannot tell why.
    let st = start(&client, &token).await;
    callback(&app, &format!("code=code-5150&state={st}")).await;
    let resp = bot(&app, "5150", Some(BOT_TOKEN)).await;
    assert_eq!(resp.status, 404, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "not_shared");
    let unknown = bot(&app, "999", Some(BOT_TOKEN)).await;
    assert_eq!(unknown.status, 404);
    assert_eq!(unknown.body["error"]["code"], "not_shared");

    // A wrong or missing service token is 401 whatever the person chose.
    client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    assert_eq!(bot(&app, "5150", Some("wrong")).await.status, 401);
    assert_eq!(bot(&app, "5150", None).await.status, 401);
    let session_as_bot = bot(&app, "5150", Some(&token)).await;
    assert_eq!(
        session_as_bot.status, 401,
        "a session token is not the bot's"
    );

    // Shared: the minimal answer, never the email, remotes, configs or the picture.
    client
        .bearer(
            "PATCH",
            "/api/v1/sync/preferences",
            &token,
            Some(json!({"set": {"assistant": "claude", "git_mode": "initialize", "learning_profile": {"schema": "hoi4-learning-profile/1", "entries": [{"text": "private-learning-entry"}]}}})),
        )
        .await;
    let resp = bot(&app, "5150", Some(BOT_TOKEN)).await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["display_name"], "helped");
    assert_eq!(resp.body["preferences"]["assistant"], "claude");
    // The agent preferences are part of what the person agreed to share.
    assert_eq!(
        resp.body["preferences"]["learning_profile"]["entries"][0]["text"],
        "private-learning-entry"
    );
    assert_eq!(resp.body["projects"][0]["name"], "My mod");
    assert_eq!(
        resp.body["projects"][0]["support_state"]["last_errors"][0]["signature"],
        "NODE_UNSUPPORTED"
    );
    for leak in [
        "helped@example.org",
        "secret@example.org",
        "C:/Users",
        "git_remote",
        "\"config\"",
    ] {
        assert!(!resp.text.contains(leak), "{leak} leaked: {}", resp.text);
    }
    assert_eq!(resp.headers[header::CACHE_CONTROL], "no-store");

    // The read is in the holder's log and the export.
    let reads = client
        .bearer("GET", "/api/v1/account/support-reads", &token, None)
        .await;
    assert_eq!(reads.status, 200, "{}", reads.text);
    assert_eq!(
        reads.body["reads"].as_array().unwrap().len(),
        1,
        "{}",
        reads.text
    );
    assert_eq!(reads.body["reads"][0]["context"], "help-thread");
    let export = client
        .bearer("GET", "/api/v1/account/export", &token, None)
        .await;
    assert_eq!(export.body["support_reads"].as_array().unwrap().len(), 1);
    assert_eq!(export.body["account"]["discord"]["user_id"], "5150");

    // Turned off, the next read is refused at once. Unlink does the same.
    client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": false})),
        )
        .await;
    assert_eq!(bot(&app, "5150", Some(BOT_TOKEN)).await.status, 404);
    client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    assert_eq!(bot(&app, "5150", Some(BOT_TOKEN)).await.status, 200);
    client
        .bearer("DELETE", "/api/v1/account/discord", &token, None)
        .await;
    assert_eq!(bot(&app, "5150", Some(BOT_TOKEN)).await.status, 404);

    // The log belongs to its account alone.
    let (other, other_token) = signup_token(&app, "nosy@example.org").await;
    let theirs = other
        .bearer("GET", "/api/v1/account/support-reads", &other_token, None)
        .await;
    assert_eq!(theirs.body["reads"].as_array().unwrap().len(), 0);

    // Deleting the account takes the link, the state and the log with it.
    let resp = client
        .bearer(
            "DELETE",
            "/api/v1/account",
            &token,
            Some(json!({"password": GOOD_PASSWORD})),
        )
        .await;
    assert!(resp.status < 300, "{}", resp.text);
    assert_eq!(app.count("SELECT count(*) FROM support_reads").await, 0);
}

#[tokio::test]
async fn without_discord_settings_the_routes_say_so() {
    let app = TestApp::new().await;
    let (client, token) = signup_token(&app, "plain@example.org").await;
    let resp = client
        .bearer("POST", "/api/v1/account/discord/start", &token, None)
        .await;
    assert_eq!(resp.status, 404, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "discord_not_configured");
    let resp = bot(&app, "1", Some(BOT_TOKEN)).await;
    assert_eq!(
        resp.status, 404,
        "no service token configured: {}",
        resp.text
    );
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert!(me.body["account"]["discord"].is_null());
    assert_eq!(me.body["account"]["support_sharing"], false);
}
