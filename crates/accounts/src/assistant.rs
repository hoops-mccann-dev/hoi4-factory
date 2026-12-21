//! The ChaosX assistant: signed-in calls forwarded to the bot's API on this machine.
//!
//! The accounts service adds who is asking (the account from the session, the linked Discord
//! user, the sharing switch) and, only while sharing is on, the same support state the bot's
//! own read returns. An account must link Discord before it can send a message or start a chat:
//! those routes answer 403 `discord_required` with next-step links. The read routes still pass
//! existing history through, marked `discord_required` with the same links. While sharing is on
//! it also keeps the latest bounded assistant context (where the person was: surface, page, step,
//! app version, OS, last error) so the bot can pick the same help up in Discord; the context is
//! cleared when sharing stops or Discord is unlinked. It stores no conversation: the bot owns the
//! chats and their messages. A `chat_id` from the client is checked for shape only (the bot
//! answers 404 for a chat that is not the caller's). The bot's answers and status codes pass
//! through unchanged. While the bot is not reachable the routes answer 503
//! `assistant_unavailable`.

use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Map, Value, json};

use crate::config::{AccountsConfig, Redacted};
use crate::error::{ApiError, RetryClass};
use crate::ratelimit;
use crate::service::{AccountsState, Principal};

/// The model's answer can take a while. Past this the call ends with 503 `assistant_timeout`.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(90);
const MAX_MESSAGE_CHARS: usize = 2000;
const MAX_CONTEXT_FIELD_CHARS: usize = 100;
const MAX_CHAT_ID_CHARS: usize = 64;
const CONTEXT_FIELDS: [&str; 7] = [
    "surface",
    "page",
    "step",
    "project_id",
    "app_version",
    "os",
    "last_error",
];

pub(crate) struct AssistantClient {
    base: String,
    token: Option<Redacted<String>>,
    http: reqwest::Client,
}

/// The bot's answer, passed through as it came.
pub struct Forwarded {
    pub status: StatusCode,
    pub body: Vec<u8>,
}

fn unavailable(code: &'static str, message: &str) -> ApiError {
    ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        code,
        message,
        RetryClass::RefreshPreconditions,
    )
}

impl AssistantClient {
    pub fn new(config: &AccountsConfig) -> Result<Self, reqwest::Error> {
        let http = reqwest::Client::builder()
            .timeout(ANSWER_TIMEOUT)
            .connect_timeout(Duration::from_secs(3))
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(Self {
            base: config.assistant_url.trim_end_matches('/').to_owned(),
            token: config.assistant_token.clone(),
            http,
        })
    }

    async fn call(
        &self,
        method: reqwest::Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
    ) -> Result<Forwarded, ApiError> {
        let Some(token) = &self.token else {
            return Err(unavailable(
                "assistant_unavailable",
                "The assistant is not available right now. Try again later.",
            ));
        };
        let mut request = self
            .http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(&token.0)
            .query(query);
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().await.map_err(|e| {
            if e.is_timeout() {
                unavailable(
                    "assistant_timeout",
                    "The assistant took too long to answer. Try again.",
                )
            } else {
                unavailable(
                    "assistant_unavailable",
                    "The assistant is not available right now. Try again later.",
                )
            }
        })?;
        let status =
            StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
        let body = response.bytes().await.map_err(|_| {
            unavailable(
                "assistant_unavailable",
                "The assistant is not available right now. Try again later.",
            )
        })?;
        if status == StatusCode::UNAUTHORIZED {
            // The bot refused our token: a setup fault here, not the caller's sign-in.
            tracing::warn!("the assistant refused the service token");
            return Err(unavailable(
                "assistant_unavailable",
                "The assistant is not available right now. Try again later.",
            ));
        }
        Ok(Forwarded {
            status,
            body: body.to_vec(),
        })
    }
}

/// The next steps for an account without a linked Discord user: link it in this browser, or
/// open the account page. `return_to` is a path on the site to come back to.
fn discord_links(config: &AccountsConfig, return_to: &str) -> Value {
    let base = config.api_url.trim_end_matches('/');
    let site = config.public_url.trim_end_matches('/');
    let encoded: String = url::form_urlencoded::byte_serialize(return_to.as_bytes()).collect();
    json!({
        "link_discord": format!(
            "{base}{}/auth/discord/start?link=1&return_to={encoded}",
            crate::API_PREFIX
        ),
        "account_page": format!("{site}/account#discord"),
    })
}

/// A `context.page` that is a plain path on this site, else `/`.
fn return_path(context: Option<&Value>) -> String {
    let page = context
        .and_then(|c| c.get("page"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let ok = page.starts_with('/')
        && !page.starts_with("//")
        && page.len() <= MAX_CONTEXT_FIELD_CHARS
        && !page.contains('\\')
        && page.bytes().all(|b| b.is_ascii_graphic());
    if ok { page.to_owned() } else { "/".to_owned() }
}

fn discord_required(config: &AccountsConfig, return_to: &str) -> ApiError {
    ApiError::new(
        StatusCode::FORBIDDEN,
        "discord_required",
        "Link your Discord account to ask ChaosX Bot.",
        RetryClass::RequiresAuthorization,
    )
    .with_id("field", "discord")
    .with_extra("data", json!({ "links": discord_links(config, return_to) }))
}

fn bad_chat_id() -> ApiError {
    ApiError::invalid_request("The chat id is not valid.").with_id("field", "chat_id")
}

/// A chat id as the bot knows it: a short opaque token of letters, digits, `_` and `-`.
pub(crate) fn parse_chat_id(given: &str) -> Result<String, ApiError> {
    let ok = !given.is_empty()
        && given.len() <= MAX_CHAT_ID_CHARS
        && given
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if ok {
        Ok(given.to_owned())
    } else {
        Err(bad_chat_id())
    }
}

/// The optional `chat_id` of a body: absent or null is none, a token or a non-negative integer
/// is kept, anything else is refused.
fn body_chat_id(input: &Value) -> Result<Option<String>, ApiError> {
    match input.get("chat_id") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => parse_chat_id(s).map(Some),
        Some(Value::Number(n)) => n
            .as_u64()
            .map(|n| Some(n.to_string()))
            .ok_or_else(bad_chat_id),
        Some(_) => Err(bad_chat_id()),
    }
}

/// What a send forwards from the client's body.
struct CleanRequest {
    message: String,
    context: Value,
    chat_id: Option<String>,
}

/// Keeps the message, the known context fields, each bounded, and a well-formed `chat_id`.
/// Anything else the client sent (an `account_id` above all) is dropped.
fn clean_request(input: &Value) -> Result<CleanRequest, ApiError> {
    let message = input
        .get("message")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .ok_or_else(|| {
            ApiError::invalid_request("Type a message first.").with_id("field", "message")
        })?;
    if message.chars().count() > MAX_MESSAGE_CHARS {
        return Err(ApiError::invalid_request(format!(
            "A message may be at most {MAX_MESSAGE_CHARS} characters."
        ))
        .with_id("field", "message"));
    }
    let mut context = Map::new();
    if let Some(given) = input.get("context").and_then(Value::as_object) {
        for key in CONTEXT_FIELDS {
            if let Some(v) = given.get(key).and_then(Value::as_str) {
                let v: String = v.trim().chars().take(MAX_CONTEXT_FIELD_CHARS).collect();
                if !v.is_empty() {
                    context.insert(key.to_owned(), Value::String(v));
                }
            }
        }
    }
    Ok(CleanRequest {
        message: message.to_owned(),
        context: Value::Object(context),
        chat_id: body_chat_id(input)?,
    })
}

/// The bounded context kept as the account's last assistant context. When the page names the
/// setup step (`step:components`, as the web and desktop editions send it) and no `step` field
/// was given, the step is kept on its own so the bot can name it in Discord.
fn stored_context(context: &Value) -> Option<Value> {
    let given = context.as_object()?;
    if given.is_empty() {
        return None;
    }
    let mut kept = Map::new();
    for key in CONTEXT_FIELDS {
        if let Some(value) = given.get(key).and_then(Value::as_str) {
            let value: String = value.trim().chars().take(MAX_CONTEXT_FIELD_CHARS).collect();
            if !value.is_empty() {
                kept.insert(key.to_owned(), Value::String(value));
            }
        }
    }
    if !kept.contains_key("step") {
        if let Some(step) = kept
            .get("page")
            .and_then(Value::as_str)
            .and_then(|page| page.strip_prefix("step:"))
        {
            let step: String = step.trim().chars().take(MAX_CONTEXT_FIELD_CHARS).collect();
            if !step.is_empty() {
                kept.insert("step".to_owned(), Value::String(step));
            }
        }
    }
    if kept.is_empty() {
        None
    } else {
        Some(Value::Object(kept))
    }
}

impl AccountsState {
    fn who(&self, principal: &Principal) -> (String, Option<String>, bool) {
        let account = &principal.account;
        (
            account.id.to_string(),
            account.discord.as_ref().map(|d| d.user_id.clone()),
            account.support_sharing && account.discord.is_some(),
        )
    }

    /// `POST /assistant/messages`.
    pub async fn assistant_send(
        &self,
        principal: &Principal,
        input: &Value,
    ) -> Result<Forwarded, ApiError> {
        self.limit(
            ratelimit::ASSISTANT_ACCOUNT,
            &principal.account_id().to_string(),
        )?;
        if principal.account.discord.is_none() {
            return Err(discord_required(
                self.config(),
                &return_path(input.get("context")),
            ));
        }
        let CleanRequest {
            message,
            context,
            chat_id,
        } = clean_request(input)?;
        let (account_id, discord_user_id, sharing) = self.who(principal);
        let support = if sharing {
            // Kept only under the same consent as the support state, so the bot in Discord can
            // start from the page and setup step the person was last on.
            if let Some(stored) = stored_context(&context) {
                sqlx::query(
                    "UPDATE accounts SET assistant_context = $2, assistant_context_at = $3
                     WHERE id = $1 AND support_sharing AND discord_user_id IS NOT NULL
                       AND disabled_at IS NULL AND deleted_at IS NULL",
                )
                .bind(principal.account_id().0)
                .bind(&stored)
                .bind(self.now())
                .execute(self.db().pool())
                .await?;
            }
            let surface = context
                .get("surface")
                .and_then(Value::as_str)
                .unwrap_or("web");
            self.support_snapshot(
                principal.account_id(),
                principal.account.display_name.clone(),
                principal.account.discord.as_ref().map(|d| d.linked_at),
                Some(format!("assistant:{surface}")),
            )
            .await?
        } else {
            Value::Null
        };
        let mut body = json!({
            "account_id": account_id,
            "display_name": principal.account.display_name,
            "discord_user_id": discord_user_id,
            "sharing": sharing,
            "support": support,
            "message": message,
            "context": context,
        });
        if let Some(chat_id) = chat_id {
            body["chat_id"] = Value::String(chat_id);
        }
        self.inner
            .assistant
            .call(reqwest::Method::POST, "/messages", &[], Some(&body))
            .await
    }

    fn conversation_query(&self, principal: &Principal) -> Vec<(&'static str, String)> {
        let (account_id, discord_user_id, _) = self.who(principal);
        let mut q = vec![("account_id", account_id)];
        if let Some(d) = discord_user_id {
            q.push(("discord_user_id", d));
        }
        q
    }

    /// The read routes keep answering for an account without a linked Discord, with the history
    /// it has and a flag that says linking is the next step.
    fn with_discord_link_state(&self, principal: &Principal, f: Forwarded) -> Forwarded {
        if principal.account.discord.is_some() {
            return f;
        }
        let Ok(mut value) = serde_json::from_slice::<Value>(&f.body) else {
            return f;
        };
        let Some(obj) = value.as_object_mut() else {
            return f;
        };
        obj.insert("discord_required".to_owned(), Value::Bool(true));
        obj.insert("links".to_owned(), discord_links(self.config(), "/"));
        match serde_json::to_vec(&value) {
            Ok(body) => Forwarded { status: f.status, body },
            Err(_) => f,
        }
    }

    /// `GET /assistant/conversation`: one chat with `chat_id`, else the whole thread.
    pub async fn assistant_conversation(
        &self,
        principal: &Principal,
        limit: Option<u32>,
        chat_id: Option<String>,
    ) -> Result<Forwarded, ApiError> {
        self.limit(
            ratelimit::ASSISTANT_ACCOUNT,
            &principal.account_id().to_string(),
        )?;
        let mut q = self.conversation_query(principal);
        q.push(("limit", limit.unwrap_or(50).clamp(1, 200).to_string()));
        if let Some(chat_id) = chat_id {
            q.push(("chat_id", chat_id));
        }
        let f = self
            .inner
            .assistant
            .call(reqwest::Method::GET, "/conversation", &q, None)
            .await?;
        Ok(self.with_discord_link_state(principal, f))
    }

    /// `DELETE /assistant/conversation`: one chat with `chat_id`, else everything.
    pub async fn assistant_clear(
        &self,
        principal: &Principal,
        chat_id: Option<String>,
    ) -> Result<Forwarded, ApiError> {
        let mut q = self.conversation_query(principal);
        if let Some(chat_id) = chat_id {
            q.push(("chat_id", chat_id));
        }
        self.inner
            .assistant
            .call(reqwest::Method::DELETE, "/conversation", &q, None)
            .await
    }

    /// `GET /assistant/chats`: the caller's chats, newest first.
    pub async fn assistant_chats(&self, principal: &Principal) -> Result<Forwarded, ApiError> {
        self.limit(
            ratelimit::ASSISTANT_ACCOUNT,
            &principal.account_id().to_string(),
        )?;
        let q = self.conversation_query(principal);
        let f = self
            .inner
            .assistant
            .call(reqwest::Method::GET, "/chats", &q, None)
            .await?;
        Ok(self.with_discord_link_state(principal, f))
    }

    /// `POST /assistant/chats`: a new empty chat.
    pub async fn assistant_new_chat(&self, principal: &Principal) -> Result<Forwarded, ApiError> {
        self.limit(
            ratelimit::ASSISTANT_ACCOUNT,
            &principal.account_id().to_string(),
        )?;
        if principal.account.discord.is_none() {
            return Err(discord_required(self.config(), "/"));
        }
        let (account_id, discord_user_id, _) = self.who(principal);
        let body = json!({"account_id": account_id, "discord_user_id": discord_user_id});
        self.inner
            .assistant
            .call(reqwest::Method::POST, "/chats", &[], Some(&body))
            .await
    }

    /// Asks the bot to forget a deleted account's conversation. Best effort: the account is
    /// already gone, and the bot also deletes stored messages after 90 days.
    pub(crate) async fn assistant_forget(&self, principal: &Principal) {
        if self.inner.assistant.token.is_none() {
            return;
        }
        match self.assistant_clear(principal, None).await {
            Ok(f) if f.status.is_success() => {}
            Ok(f) => {
                tracing::warn!(status = %f.status, "the assistant did not clear a deleted account")
            }
            Err(_) => {
                tracing::warn!("the assistant could not be reached to clear a deleted account")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gate_links_use_the_api_origin_and_a_plain_return_path() {
        let mut config = AccountsConfig::development();
        config.public_url = "https://site.example".to_owned();
        config.api_url = "https://api.site.example/".to_owned();
        let links = discord_links(&config, "/tools.html?x=1");
        assert_eq!(
            links["link_discord"],
            "https://api.site.example/api/v1/auth/discord/start?link=1&return_to=%2Ftools.html%3Fx%3D1"
        );
        assert_eq!(
            links["account_page"],
            "https://site.example/account#discord"
        );
        assert_eq!(return_path(None), "/");
        assert_eq!(return_path(Some(&json!({"page": "/docs/"}))), "/docs/");
        for bad in ["//evil.example/x", "https://evil.example", "a b", "/\\x", ""] {
            assert_eq!(return_path(Some(&json!({"page": bad}))), "/", "{bad}");
        }
    }

    #[test]
    fn only_the_message_and_known_context_fields_are_forwarded() {
        let CleanRequest {
            message: m,
            context: c,
            chat_id,
        } = clean_request(&json!({
            "message": "  help  ",
            "account_id": "someone-else",
            "context": {"surface": "web", "page": "x".repeat(300), "evil": "y", "os": 3}
        }))
        .unwrap();
        assert_eq!(m, "help");
        assert_eq!(chat_id, None);
        assert_eq!(c["surface"], "web");
        assert_eq!(c["page"].as_str().unwrap().len(), MAX_CONTEXT_FIELD_CHARS);
        assert!(c.get("evil").is_none() && c.get("os").is_none());
        assert!(clean_request(&json!({"message": "  "})).is_err());
        assert!(clean_request(&json!({"message": "x".repeat(2001)})).is_err());
    }

    #[test]
    fn a_chat_id_is_a_short_token_or_a_number() {
        let id =
            |v: Value| clean_request(&json!({"message": "hi", "chat_id": v})).map(|r| r.chat_id);
        assert_eq!(id(json!("a1_B-9")).unwrap().as_deref(), Some("a1_B-9"));
        assert_eq!(id(json!(42)).unwrap().as_deref(), Some("42"));
        assert_eq!(id(Value::Null).unwrap(), None);
        for bad in [
            json!(""),
            json!("../x"),
            json!("a b"),
            json!("x".repeat(65)),
            json!(-1),
            json!(1.5),
            json!(true),
            json!({"id": 1}),
            json!(["a"]),
        ] {
            assert!(id(bad).is_err());
        }
        assert!(parse_chat_id("ok-1").is_ok() && parse_chat_id("é").is_err());
    }
}
