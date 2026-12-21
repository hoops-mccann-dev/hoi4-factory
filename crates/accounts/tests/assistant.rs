//! The assistant routes forward a signed-in caller's messages to the bot, add who is asking
//! from the session (never from the body), add the support state only while sharing is on,
//! pass the bot's answers through, answer 503 while the bot is away, and ask the bot to forget
//! a deleted account. An account without a linked Discord user cannot send or start a chat:
//! those routes answer 403 `discord_required` with next-step links, and the read routes mark
//! the history `discord_required`. A well-formed `chat_id` goes along on every route, a
//! malformed one never reaches the bot, and the chat list and new chat pass through like the
//! rest.

mod common;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::Router;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::{get, post};
use common::*;
use serde_json::{Value, json};

const TOKEN: &str = "assistant-service-token";

#[derive(Default)]
struct Seen {
    posts: Vec<Value>,
    gets: Vec<std::collections::HashMap<String, String>>,
    deletes: Vec<std::collections::HashMap<String, String>>,
    chat_lists: Vec<std::collections::HashMap<String, String>>,
    chat_creates: Vec<Value>,
}

type Shared = Arc<Mutex<Seen>>;

fn authorised(h: &HeaderMap) -> bool {
    h.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) == Some(&format!("Bearer {TOKEN}"))
}

async fn fake_bot() -> (String, Shared) {
    async fn post_message(
        State(seen): State<Shared>,
        headers: HeaderMap,
        Json(body): Json<Value>,
    ) -> (StatusCode, Json<Value>) {
        if !authorised(&headers) {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": {"code": "unauthorized"}})),
            );
        }
        let over = body["message"] == "over the cap";
        seen.lock().unwrap().posts.push(body);
        if over {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({"error": {"code": "daily_cap", "retry_after_seconds": 60}})),
            );
        }
        (
            StatusCode::OK,
            Json(json!({"reply": "hello", "message_id": 1})),
        )
    }
    async fn get_conv(
        State(seen): State<Shared>,
        Query(q): Query<std::collections::HashMap<String, String>>,
    ) -> Json<Value> {
        seen.lock().unwrap().gets.push(q);
        Json(json!({"messages": [{"id": 1, "role": "assistant", "text": "hello"}]}))
    }
    async fn delete_conv(
        State(seen): State<Shared>,
        Query(q): Query<std::collections::HashMap<String, String>>,
    ) -> StatusCode {
        seen.lock().unwrap().deletes.push(q);
        StatusCode::NO_CONTENT
    }
    async fn list_chats(
        State(seen): State<Shared>,
        Query(q): Query<std::collections::HashMap<String, String>>,
    ) -> Json<Value> {
        seen.lock().unwrap().chat_lists.push(q);
        Json(json!({
            "chats": [{"id": "c2", "title": "Second", "updated_at": "2026-12-20T10:00:00.000000Z", "message_count": 2}],
            "limits": {"hour_left": 8, "day_left": 8, "daily": 8}
        }))
    }
    async fn create_chat(
        State(seen): State<Shared>,
        Json(body): Json<Value>,
    ) -> (StatusCode, Json<Value>) {
        seen.lock().unwrap().chat_creates.push(body);
        (
            StatusCode::CREATED,
            Json(json!({"chat_id": "c3", "chat": {"id": "c3", "title": "", "message_count": 0}})),
        )
    }
    let seen: Shared = Arc::default();
    let app = Router::new()
        .route("/v1/assistant/messages", post(post_message))
        .route(
            "/v1/assistant/conversation",
            get(get_conv).delete(delete_conv),
        )
        .route("/v1/assistant/chats", get(list_chats).post(create_chat))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    (format!("http://{addr}/v1/assistant"), seen)
}

async fn signup_token(app: &TestApp, email: &str) -> (Client, String, String) {
    let client = app.client();
    let resp = client
        .post(
            "/api/v1/auth/signup",
            json!({"email": email, "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    assert_eq!(resp.status, 201, "{}", resp.text);
    let token = resp.body["session_token"].as_str().unwrap().to_owned();
    let id = resp.body["account"]["id"].as_str().unwrap().to_owned();
    (client, token, id)
}

#[tokio::test]
async fn messages_are_forwarded_with_the_session_identity_and_answers_pass_through() {
    let (url, seen) = fake_bot().await;
    let app = TestApp::builder()
        .config(move |cfg| {
            cfg.public_url = "https://site.test".to_owned();
            cfg.api_url = "https://api.site.test".to_owned();
            cfg.assistant_url = url;
            cfg.assistant_token = Some(factory_accounts::Redacted(TOKEN.to_owned()));
        })
        .build()
        .await;
    let (client, token, id) = signup_token(&app, "chatter@example.org").await;

    // Signed out: nothing reaches the bot.
    let resp = app
        .client()
        .send(
            "POST",
            "/api/v1/assistant/messages",
            Some(json!({"message": "hi"})),
            &[],
        )
        .await;
    assert_eq!(resp.status, 401);

    // Without a linked Discord user the chat is refused with next steps, and nothing reaches
    // the bot. The return path stays on this site.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "hi", "context": {"surface": "site", "page": "/tools.html"}})),
        )
        .await;
    assert_eq!(resp.status, 403, "{}", resp.text);
    let err = &resp.body["error"];
    assert_eq!(err["code"], "discord_required");
    assert_eq!(err["message"], "Link your Discord account to ask ChaosX Bot.");
    assert_eq!(err["retry_class"], "requires_authorization");
    assert_eq!(
        err["data"]["links"]["link_discord"],
        "https://api.site.test/api/v1/auth/discord/start?link=1&return_to=%2Ftools.html"
    );
    assert_eq!(
        err["data"]["links"]["account_page"],
        "https://site.test/account#discord"
    );
    assert!(seen.lock().unwrap().posts.is_empty());

    // With Discord linked, the account comes from the session. A body's account_id is ignored.
    sqlx::query(
        "UPDATE accounts SET discord_user_id = '8080', discord_username = 'u',
             discord_linked_at = now() WHERE id = $1::uuid",
    )
    .bind(&id)
    .execute(&app.db.admin)
    .await
    .unwrap();
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(
                json!({"message": "how do I start?", "account_id": "someone-else",
                        "context": {"surface": "web", "page": "step:components"}}),
            ),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["reply"], "hello");
    {
        let seen = seen.lock().unwrap();
        let sent = &seen.posts[0];
        assert_eq!(sent["account_id"], id.as_str());
        assert_eq!(sent["display_name"], "chatter");
        assert_eq!(sent["sharing"], false);
        assert!(
            sent["support"].is_null(),
            "no support state without sharing"
        );
        assert_eq!(sent["discord_user_id"], "8080");
        assert_eq!(sent["context"]["page"], "step:components");
    }

    // With sharing on, the support state goes along and the read is logged.
    sqlx::query("UPDATE accounts SET support_sharing = true WHERE id = $1::uuid")
        .bind(&id)
        .execute(&app.db.admin)
        .await
        .unwrap();
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "again", "context": {"surface": "desktop"}})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    {
        let seen = seen.lock().unwrap();
        let sent = &seen.posts[1];
        assert_eq!(sent["sharing"], true);
        assert_eq!(sent["discord_user_id"], "8080");
        assert_eq!(sent["support"]["display_name"], "chatter");
        assert!(!sent.to_string().contains("chatter@example.org"));
    }
    let reads = client
        .bearer("GET", "/api/v1/account/support-reads", &token, None)
        .await;
    assert_eq!(
        reads.body["reads"][0]["context"], "assistant:desktop",
        "{}",
        reads.text
    );

    // The bot's refusals pass through unchanged.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "over the cap"})),
        )
        .await;
    assert_eq!(resp.status, 429, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "daily_cap");

    // Our own checks: an empty or overlong message never reaches the bot.
    let before = seen.lock().unwrap().posts.len();
    for bad in [
        json!({"message": " "}),
        json!({"message": "x".repeat(2001)}),
    ] {
        let resp = client
            .bearer("POST", "/api/v1/assistant/messages", &token, Some(bad))
            .await;
        assert_eq!(resp.status, 400, "{}", resp.text);
    }
    assert_eq!(seen.lock().unwrap().posts.len(), before);

    // The thread, and Clear chat, for this account and its linked Discord user.
    let resp = client
        .bearer("GET", "/api/v1/assistant/conversation", &token, None)
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["messages"][0]["text"], "hello");
    let resp = client
        .bearer("DELETE", "/api/v1/assistant/conversation", &token, None)
        .await;
    assert_eq!(resp.status, 204, "{}", resp.text);
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen.gets[0]["account_id"], id);
        assert_eq!(seen.gets[0]["discord_user_id"], "8080");
        assert_eq!(seen.deletes[0]["account_id"], id);
    }

    // Deleting the account asks the bot to forget the conversation.
    let resp = client
        .bearer(
            "DELETE",
            "/api/v1/account",
            &token,
            Some(json!({"password": GOOD_PASSWORD})),
        )
        .await;
    assert!(resp.status < 300, "{}", resp.text);
    assert_eq!(seen.lock().unwrap().deletes.len(), 2);
}

#[tokio::test]
async fn last_assistant_context_is_kept_only_while_sharing_and_cleared_with_consent() {
    let (url, seen) = fake_bot().await;
    let app = TestApp::builder()
        .config(move |cfg| {
            cfg.assistant_url = url;
            cfg.assistant_token = Some(factory_accounts::Redacted(TOKEN.to_owned()));
        })
        .build()
        .await;
    let (client, token, id) = signup_token(&app, "context@example.org").await;

    async fn stored(app: &TestApp, id: &str) -> Option<Value> {
        sqlx::query_scalar("SELECT assistant_context FROM accounts WHERE id = $1::uuid")
            .bind(id)
            .fetch_one(&app.db.admin)
            .await
            .unwrap()
    }

    // Discord must be linked to ask; the gate answers 403 first.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "hi", "context": {"surface": "web", "page": "step:components", "os": "web"}})),
        )
        .await;
    assert_eq!(resp.status, 403, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "discord_required");

    // Linked but sharing off: the context is forwarded for this answer but never kept.
    sqlx::query(
        "UPDATE accounts SET discord_user_id = '8081', discord_username = 'u',
             discord_linked_at = now(), support_sharing = false WHERE id = $1::uuid",
    )
    .bind(&id)
    .execute(&app.db.admin)
    .await
    .unwrap();
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "hi", "context": {
                "surface": "web", "page": "step:components", "os": "web"}})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert!(stored(&app, &id).await.is_none());
    {
        let seen = seen.lock().unwrap();
        assert!(seen.posts[0]["support"].is_null());
    }

    // Linked and sharing: the bounded context is kept (step read from `step:<step>`), and goes
    // with the support snapshot the bot receives.
    sqlx::query(
        "UPDATE accounts SET discord_user_id = '8081', discord_username = 'u',
             discord_linked_at = now(), support_sharing = true WHERE id = $1::uuid",
    )
    .bind(&id)
    .execute(&app.db.admin)
    .await
    .unwrap();
    let long_page = "x".repeat(300);
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "setup fails", "context": {
                "surface": "web", "page": long_page, "evil": "not kept", "os": "web"}})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    {
        let seen = seen.lock().unwrap();
        let last = &seen.posts[1]["support"]["last_assistant"];
        assert_eq!(last["surface"], "web");
        assert_eq!(last["page"].as_str().unwrap().len(), 100);
        assert_eq!(last["os"], "web");
        assert!(last["updated_at"].is_string());
        assert!(last.get("evil").is_none() && last.get("step").is_none());
    }

    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "still stuck", "context": {
                "surface": "web", "page": "step:components", "project_id": "p1",
                "app_version": "1.0.0", "os": "web", "last_error": "NODE_UNSUPPORTED"}})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let kept = stored(&app, &id).await.expect("context kept");
    assert_eq!(kept["page"], "step:components");
    assert_eq!(kept["step"], "components");
    assert_eq!(kept["last_error"], "NODE_UNSUPPORTED");
    assert_eq!(kept["project_id"], "p1");
    assert!(kept.get("evil").is_none());
    {
        let seen = seen.lock().unwrap();
        let last = &seen.posts[2]["support"]["last_assistant"];
        assert_eq!(last["step"], "components");
        assert_eq!(last["last_error"], "NODE_UNSUPPORTED");
        assert!(last["updated_at"].is_string());
    }

    // A message without context leaves the last context in place.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "no context"})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(stored(&app, &id).await.unwrap()["step"], "components");

    // Sharing off clears it at once.
    let resp = client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": false})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert!(stored(&app, &id).await.is_none());

    // On again with a new context, then unlink: also cleared.
    let resp = client
        .bearer(
            "PUT",
            "/api/v1/account/support-sharing",
            &token,
            Some(json!({"enabled": true})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "back", "context": {"surface": "desktop", "page": "step:install"}})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(stored(&app, &id).await.unwrap()["step"], "install");
    let resp = client
        .bearer("DELETE", "/api/v1/account/discord", &token, None)
        .await;
    assert_eq!(resp.status, 204, "{}", resp.text);
    assert!(stored(&app, &id).await.is_none());
    // Unlinked, the chat is refused until Discord is linked again.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "after unlink"})),
        )
        .await;
    assert_eq!(resp.status, 403, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "discord_required");

    // Deleting the account takes the row (and its stored context) with it.
    let resp = client
        .bearer(
            "DELETE",
            "/api/v1/account",
            &token,
            Some(json!({"password": GOOD_PASSWORD})),
        )
        .await;
    assert!(resp.status < 300, "{}", resp.text);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM accounts WHERE id = $1::uuid")
        .bind(&id)
        .fetch_one(&app.db.admin)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn without_the_bot_the_routes_answer_503() {
    // No token configured.
    let app = TestApp::new().await;
    let (client, token, id) = signup_token(&app, "early@example.org").await;
    sqlx::query(
        "UPDATE accounts SET discord_user_id = '8080', discord_username = 'u',
             discord_linked_at = now() WHERE id = $1::uuid",
    )
    .bind(&id)
    .execute(&app.db.admin)
    .await
    .unwrap();
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "hi"})),
        )
        .await;
    assert_eq!(resp.status, 503, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "assistant_unavailable");

    // A token, but nothing listens at the address.
    let app = TestApp::builder()
        .config(|cfg| {
            cfg.assistant_url = "http://127.0.0.1:9/v1/assistant".to_owned();
            cfg.assistant_token = Some(factory_accounts::Redacted(TOKEN.to_owned()));
        })
        .build()
        .await;
    let (client, token, _) = signup_token(&app, "away@example.org").await;
    let resp = client
        .bearer("GET", "/api/v1/assistant/conversation", &token, None)
        .await;
    assert_eq!(resp.status, 503, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "assistant_unavailable");
    // Account deletion still works while the bot is away.
    let resp = client
        .bearer(
            "DELETE",
            "/api/v1/account",
            &token,
            Some(json!({"password": GOOD_PASSWORD})),
        )
        .await;
    assert!(resp.status < 300, "{}", resp.text);
}

#[tokio::test]
async fn chats_are_listed_created_and_picked_by_id() {
    let (url, seen) = fake_bot().await;
    let app = TestApp::builder()
        .config(move |cfg| {
            cfg.assistant_url = url;
            cfg.assistant_token = Some(factory_accounts::Redacted(TOKEN.to_owned()));
        })
        .build()
        .await;
    let (client, token, id) = signup_token(&app, "chats@example.org").await;

    // Signed out: no chat list.
    let resp = app
        .client()
        .send("GET", "/api/v1/assistant/chats", None, &[])
        .await;
    assert_eq!(resp.status, 401);

    // Linked Discord: the list and a new chat pass through, not cached, for the session's account.
    sqlx::query(
        "UPDATE accounts SET discord_user_id = '8080', discord_username = 'u',
             discord_linked_at = now() WHERE id = $1::uuid",
    )
    .bind(&id)
    .execute(&app.db.admin)
    .await
    .unwrap();
    let resp = client
        .bearer("GET", "/api/v1/assistant/chats", &token, None)
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["chats"][0]["id"], "c2");
    assert_eq!(resp.body["limits"]["daily"], 8);
    assert_eq!(resp.headers[header::CACHE_CONTROL], "no-store");
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/chats",
            &token,
            Some(json!({"account_id": "someone-else"})),
        )
        .await;
    assert_eq!(resp.status, 201, "{}", resp.text);
    assert_eq!(resp.body["chat_id"], "c3");
    assert_eq!(resp.headers[header::CACHE_CONTROL], "no-store");

    // A chat id goes along on send, read and delete; a number is passed as text.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "in chat two", "chat_id": "c2"})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "numbered", "chat_id": 7})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let resp = client
        .bearer(
            "GET",
            "/api/v1/assistant/conversation?limit=20&chat_id=c2",
            &token,
            None,
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let resp = client
        .bearer(
            "DELETE",
            "/api/v1/assistant/conversation?chat_id=c2",
            &token,
            None,
        )
        .await;
    assert_eq!(resp.status, 204, "{}", resp.text);
    // An empty chat_id is no chat id: the whole thread.
    let resp = client
        .bearer(
            "GET",
            "/api/v1/assistant/conversation?chat_id=",
            &token,
            None,
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen.chat_lists[0]["account_id"], id);
        assert_eq!(seen.chat_creates[0]["account_id"], id.as_str());
        assert_eq!(seen.posts[0]["chat_id"], "c2");
        assert_eq!(seen.posts[0]["account_id"], id.as_str());
        assert_eq!(seen.posts[1]["chat_id"], "7");
        assert_eq!(seen.gets[0]["chat_id"], "c2");
        assert_eq!(seen.gets[0]["limit"], "20");
        assert_eq!(seen.deletes[0]["chat_id"], "c2");
        assert_eq!(seen.deletes[0]["account_id"], id);
        assert!(!seen.gets[1].contains_key("chat_id"));
    }

    // A malformed chat id is refused here and never reaches the bot.
    let before = {
        let s = seen.lock().unwrap();
        (s.posts.len(), s.gets.len(), s.deletes.len())
    };
    for bad in [
        json!("../x"),
        json!("a b"),
        json!(true),
        json!({"id": 1}),
        json!(-3),
    ] {
        let resp = client
            .bearer(
                "POST",
                "/api/v1/assistant/messages",
                &token,
                Some(json!({"message": "hi", "chat_id": bad})),
            )
            .await;
        assert_eq!(resp.status, 400, "{}", resp.text);
    }
    let long = "x".repeat(65);
    for path in [
        "/api/v1/assistant/conversation?chat_id=a%20b".to_owned(),
        "/api/v1/assistant/conversation?chat_id=..%2Fx".to_owned(),
        format!("/api/v1/assistant/conversation?chat_id={long}"),
    ] {
        let resp = client.bearer("GET", &path, &token, None).await;
        assert_eq!(resp.status, 400, "{}", resp.text);
        let resp = client.bearer("DELETE", &path, &token, None).await;
        assert_eq!(resp.status, 400, "{}", resp.text);
    }
    let s = seen.lock().unwrap();
    assert_eq!((s.posts.len(), s.gets.len(), s.deletes.len()), before);
}

#[tokio::test]
async fn without_a_linked_discord_the_chat_is_refused_with_next_steps() {
    let (url, seen) = fake_bot().await;
    let app = TestApp::builder()
        .config(move |cfg| {
            cfg.public_url = "https://site.test".to_owned();
            cfg.api_url = "https://api.site.test".to_owned();
            cfg.assistant_url = url;
            cfg.assistant_token = Some(factory_accounts::Redacted(TOKEN.to_owned()));
        })
        .build()
        .await;
    let (client, token, id) = signup_token(&app, "unlinked@example.org").await;

    // Sending and starting a chat are refused with the next steps; nothing reaches the bot.
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "hi"})),
        )
        .await;
    assert_eq!(resp.status, 403, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "discord_required");
    assert_eq!(
        resp.body["error"]["message"],
        "Link your Discord account to ask ChaosX Bot."
    );
    assert_eq!(
        resp.body["error"]["data"]["links"]["link_discord"],
        "https://api.site.test/api/v1/auth/discord/start?link=1&return_to=%2F"
    );
    assert_eq!(
        resp.body["error"]["data"]["links"]["account_page"],
        "https://site.test/account#discord"
    );
    let resp = client
        .bearer("POST", "/api/v1/assistant/chats", &token, Some(json!({})))
        .await;
    assert_eq!(resp.status, 403, "{}", resp.text);
    assert_eq!(resp.body["error"]["code"], "discord_required");
    assert_eq!(
        resp.body["error"]["data"]["links"]["link_discord"],
        "https://api.site.test/api/v1/auth/discord/start?link=1&return_to=%2F"
    );
    {
        let seen = seen.lock().unwrap();
        assert!(seen.posts.is_empty());
        assert!(seen.chat_creates.is_empty());
    }

    // The read routes still answer with the existing history, marked with the same next steps.
    let resp = client
        .bearer("GET", "/api/v1/assistant/chats", &token, None)
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["chats"][0]["id"], "c2");
    assert_eq!(resp.body["discord_required"], true);
    assert_eq!(
        resp.body["links"]["link_discord"],
        "https://api.site.test/api/v1/auth/discord/start?link=1&return_to=%2F"
    );
    assert_eq!(resp.body["links"]["account_page"], "https://site.test/account#discord");
    let resp = client
        .bearer("GET", "/api/v1/assistant/conversation", &token, None)
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["messages"][0]["text"], "hello");
    assert_eq!(resp.body["discord_required"], true);
    assert_eq!(
        resp.body["links"]["link_discord"],
        "https://api.site.test/api/v1/auth/discord/start?link=1&return_to=%2F"
    );
    let resp = client
        .bearer("DELETE", "/api/v1/assistant/conversation", &token, None)
        .await;
    assert_eq!(resp.status, 204, "{}", resp.text);

    // Linked Discord: the gate opens and the message goes through with the Discord user.
    sqlx::query(
        "UPDATE accounts SET discord_user_id = '9090', discord_username = 'u',
             discord_linked_at = now() WHERE id = $1::uuid",
    )
    .bind(&id)
    .execute(&app.db.admin)
    .await
    .unwrap();
    let resp = client
        .bearer(
            "POST",
            "/api/v1/assistant/messages",
            &token,
            Some(json!({"message": "now linked"})),
        )
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    let resp = client
        .bearer("GET", "/api/v1/assistant/chats", &token, None)
        .await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert!(resp.body.get("discord_required").is_none());
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen.posts.len(), 1);
        assert_eq!(seen.posts[0]["discord_user_id"], "9090");
    }
}
