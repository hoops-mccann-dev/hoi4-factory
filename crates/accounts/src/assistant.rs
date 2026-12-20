//! The ChaosX assistant: signed-in calls forwarded to the bot's API on this machine.
//!
//! The accounts service adds who is asking (the account from the session, the linked Discord
//! user, the sharing switch) and, only while sharing is on, the same support state the bot's
//! own read returns. It stores no conversation: the bot owns the thread. The bot's answers and
//! status codes pass through unchanged. While the bot is not reachable the routes answer 503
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
const CONTEXT_FIELDS: [&str; 6] = [
    "surface",
    "page",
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

/// Keeps the message and the known context fields, each bounded. Anything else the client sent
/// (an `account_id` above all) is dropped.
fn clean_request(input: &Value) -> Result<(String, Value), ApiError> {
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
    Ok((message.to_owned(), Value::Object(context)))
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
        let (message, context) = clean_request(input)?;
        let (account_id, discord_user_id, sharing) = self.who(principal);
        let support = if sharing {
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
        let body = json!({
            "account_id": account_id,
            "display_name": principal.account.display_name,
            "discord_user_id": discord_user_id,
            "sharing": sharing,
            "support": support,
            "message": message,
            "context": context,
        });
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

    /// `GET /assistant/conversation`.
    pub async fn assistant_conversation(
        &self,
        principal: &Principal,
        limit: Option<u32>,
    ) -> Result<Forwarded, ApiError> {
        self.limit(
            ratelimit::ASSISTANT_ACCOUNT,
            &principal.account_id().to_string(),
        )?;
        let mut q = self.conversation_query(principal);
        q.push(("limit", limit.unwrap_or(50).clamp(1, 200).to_string()));
        self.inner
            .assistant
            .call(reqwest::Method::GET, "/conversation", &q, None)
            .await
    }

    /// `DELETE /assistant/conversation`.
    pub async fn assistant_clear(&self, principal: &Principal) -> Result<Forwarded, ApiError> {
        let q = self.conversation_query(principal);
        self.inner
            .assistant
            .call(reqwest::Method::DELETE, "/conversation", &q, None)
            .await
    }

    /// Asks the bot to forget a deleted account's conversation. Best effort: the account is
    /// already gone, and the bot also deletes stored messages after 90 days.
    pub(crate) async fn assistant_forget(&self, principal: &Principal) {
        if self.inner.assistant.token.is_none() {
            return;
        }
        match self.assistant_clear(principal).await {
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
    fn only_the_message_and_known_context_fields_are_forwarded() {
        let (m, c) = clean_request(&json!({
            "message": "  help  ",
            "account_id": "someone-else",
            "context": {"surface": "web", "page": "x".repeat(300), "evil": "y", "os": 3}
        }))
        .unwrap();
        assert_eq!(m, "help");
        assert_eq!(c["surface"], "web");
        assert_eq!(c["page"].as_str().unwrap().len(), MAX_CONTEXT_FIELD_CHARS);
        assert!(c.get("evil").is_none() && c.get("os").is_none());
        assert!(clean_request(&json!({"message": "  "})).is_err());
        assert!(clean_request(&json!({"message": "x".repeat(2001)})).is_err());
    }
}
