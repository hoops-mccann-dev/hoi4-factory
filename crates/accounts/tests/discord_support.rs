//! The Discord link (state bound to the session, single use, taken, denied, unlink), the one
//! sharing switch, Setup's per-project support state, and the support bot's read route with
//! its service token, consent check, minimal answer and read log.

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::Router;
use axum::extract::{Form, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::{delete, get, post};
use common::*;
use factory_accounts::config::DiscordOAuthConfig;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const DISCORD_SECRET: &str = "discord-test-secret";
const BOT_TOKEN: &str = "bot-service-token-for-tests";
const ASSISTANT_TOKEN: &str = "assistant-service-token-for-tests";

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

/// Like `app_with_discord`, plus a minimal fake bot for the assistant routes, so a web message
/// can store the account's last assistant context and the bot's Discord read can see it.
async fn app_with_discord_and_assistant() -> (TestApp, Arc<Mutex<Vec<Value>>>) {
    async fn post_message(
        State(seen): State<Arc<Mutex<Vec<Value>>>>,
        Json(body): Json<Value>,
    ) -> (StatusCode, Json<Value>) {
        seen.lock().unwrap().push(body);
        (StatusCode::OK, Json(json!({"reply": "hello"})))
    }
    async fn delete_conversation() -> StatusCode {
        StatusCode::NO_CONTENT
    }
    let seen: Arc<Mutex<Vec<Value>>> = Arc::default();
    let router = Router::new()
        .route("/v1/assistant/messages", post(post_message))
        .route("/v1/assistant/conversation", delete(delete_conversation))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, router).await.ok();
    });
    let assistant_url = format!("http://{addr}/v1/assistant");
    let base = fake_discord().await;
    let app = TestApp::builder()
        .config(move |cfg| {
            let mut dc = DiscordOAuthConfig::new("1111", DISCORD_SECRET, &cfg.public_url);
            dc.authorize_url = format!("{base}/oauth2/authorize");
            dc.token_url = format!("{base}/api/oauth2/token");
            dc.api_base = format!("{base}/api");
            dc.return_url = "https://site.test/account".to_owned();
            cfg.discord = Some(dc);
            cfg.support_token_sha256 = Some(Sha256::digest(BOT_TOKEN.as_bytes()).to_vec());
            cfg.assistant_url = assistant_url;
            cfg.assistant_token = Some(factory_accounts::Redacted(ASSISTANT_TOKEN.to_owned()));
        })
        .build()
        .await;
    (app, seen)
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
async fn the_discord_help_read_picks_up_the_last_assistant_page_and_step() {
    let (app, seen) = app_with_discord_and_assistant().await;
    let (client, token) = signup_token(&app, "contextual@example.org").await;
    let state = start(&client, &token).await;
    let to = callback(&app, &format!("code=code-7373&state={state}")).await;
    assert!(to.ends_with("discord=linked"), "{to}");
    let resp = client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);

    // The web/app assistant sends its context; with sharing on it is kept and forwarded.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({
                "message": "Setup stops at components",
                "context": {
                    "surface": "web", "page": "step:components", "app_version": "1.4.0",
                    "os": "web", "last_error": "NODE_UNSUPPORTED", "project_id": "p-1",
                    "extra": "not kept"
                }
            })),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    {
        let forwarded = seen.lock().unwrap();
        let last = &forwarded[0]["support"]["last_assistant"];
        assert_eq!(last["surface"], "web");
        assert_eq!(last["page"], "step:components");
        assert_eq!(last["step"], "components");
        assert_eq!(last["last_error"], "NODE_UNSUPPORTED");
        assert!(last["updated_at"].is_string());
        assert!(last.get("extra").is_none());
    }

    // The bot's Discord help read gets it, repeatedly while consent holds, and nothing else.
    for _ in 0..2 {
        let resp = bot(&app, "7373", Some(BOT_TOKEN)).await;
        assert_eq!(resp.status, 200, "{}", resp.text);
        let last = &resp.body["last_assistant"];
        assert_eq!(last["surface"], "web");
        assert_eq!(last["page"], "step:components");
        assert_eq!(last["step"], "components");
        assert_eq!(last["last_error"], "NODE_UNSUPPORTED");
        assert_eq!(last["app_version"], "1.4.0");
        assert_eq!(last["os"], "web");
        assert_eq!(last["project_id"], "p-1");
        assert!(last["updated_at"].is_string());
        for leak in ["extra", "contextual@example.org"] {
            assert!(!resp.text.contains(leak), "{leak}: {}", resp.text);
        }
    }

    // Sharing off clears it: a context sent while off is not kept, and turning on starts empty.
    client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": false})),
        )
        .await;
    assert_eq!(bot(&app, "7373", Some(BOT_TOKEN)).await.status, 404);
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "private while off", "context": {"surface": "desktop", "page": "step:install"}})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    let empty = bot(&app, "7373", Some(BOT_TOKEN)).await;
    assert_eq!(empty.status, 200, "{}", empty.text);
    assert!(
        empty.body["last_assistant"].is_null(),
        "nothing kept while sharing was off: {}",
        empty.text
    );

    // A new context while sharing is on is stored; unlinking clears it.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "back", "context": {"surface": "desktop", "page": "step:install"}})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let read = bot(&app, "7373", Some(BOT_TOKEN)).await;
    assert_eq!(
        read.body["last_assistant"]["step"], "install",
        "{}",
        read.text
    );
    let resp = client
        .bearer("DELETE", "/api/v1/account/discord", &token, None)
        .await;
    assert_eq!(resp.status, 204, "{}", resp.text);
    assert_eq!(bot(&app, "7373", Some(BOT_TOKEN)).await.status, 404);
    assert_eq!(
        app.count("SELECT count(*) FROM accounts WHERE assistant_context IS NOT NULL")
            .await,
        0
    );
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

/// Setup names a project by its mod id (`new_mod`), not by a UUID. The whole way works with such
/// a name, the answers carry exactly that name, and two accounts may both use it.
#[tokio::test]
async fn a_mod_named_by_its_client_syncs_and_reaches_the_bot() {
    let app = app_with_discord().await;
    let (client, token) = signup_token(&app, "named@example.org").await;
    let (other, other_token) = signup_token(&app, "named-too@example.org").await;
    let path = "/api/v1/sync/projects/new_mod";
    let body = |name: &str, version: i64| {
        Some(json!({"name": name, "mod_folder": "new_mod", "git_remote": null,
                    "config": {}, "preferences": {}, "base_version": version}))
    };

    let made = client.bearer("PUT", path, &token, body("New Mod", 0)).await;
    assert_eq!(made.status, 200, "{}", made.text);
    assert_eq!(made.body["id"], "new_mod");
    assert_eq!(made.body["version"], 1);
    let theirs = other
        .bearer("PUT", path, &other_token, body("Their Mod", 0))
        .await;
    assert_eq!(theirs.status, 200, "{}", theirs.text);
    assert_eq!(theirs.body["id"], "new_mod");

    let list = client
        .bearer("GET", "/api/v1/sync/projects", &token, None)
        .await;
    let projects = list.body["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1, "{}", list.text);
    assert_eq!(projects[0]["id"], "new_mod");
    assert_eq!(projects[0]["name"], "New Mod");

    let again = client.bearer("PUT", path, &token, body("Renamed", 1)).await;
    assert_eq!(again.body["version"], 2, "{}", again.text);
    let stale = client.bearer("PUT", path, &token, body("Stale", 1)).await;
    assert_eq!(stale.status, 409, "{}", stale.text);
    assert_eq!(stale.body["error"]["current"]["id"], "new_mod");

    let state = json!({"schema": 1, "edition": "desktop", "step": "identity", "status": "failed"});
    let saved = client
        .bearer(
            "PUT",
            &format!("{path}/support-state"),
            &token,
            Some(json!({ "support_state": state })),
        )
        .await;
    assert_eq!(saved.status, 200, "{}", saved.text);

    let query = start(&client, &token).await;
    callback(&app, &format!("code=code-4711&state={query}")).await;
    let shared = client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    assert_eq!(shared.status, 200, "{}", shared.text);
    let read = bot(&app, "4711", Some(BOT_TOKEN)).await;
    assert_eq!(read.status, 200, "{}", read.text);
    assert_eq!(read.body["projects"].as_array().unwrap().len(), 1);
    assert_eq!(read.body["projects"][0]["name"], "Renamed");
    assert_eq!(read.body["projects"][0]["support_state"]["step"], "identity");

    // A name that no mod can have, and one that was never written, are both not found.
    for bad in ["a%20b", "%2e%2e%2fx", "never_written"] {
        let gone = client
            .bearer(
                "DELETE",
                &format!("/api/v1/sync/projects/{bad}?version=1"),
                &token,
                None,
            )
            .await;
        assert_eq!(gone.status, 404, "{bad}: {}", gone.text);
    }
    let gone = client
        .bearer("DELETE", &format!("{path}?version=2"), &token, None)
        .await;
    assert_eq!(gone.status, 204, "{}", gone.text);
    let left = other
        .bearer("GET", "/api/v1/sync/projects", &other_token, None)
        .await;
    assert_eq!(left.body["projects"][0]["name"], "Their Mod");
}
