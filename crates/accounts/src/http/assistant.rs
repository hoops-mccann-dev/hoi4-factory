//! The ChaosX assistant routes: the signed-in caller's messages, forwarded to the bot.

use axum::extract::{Query, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::Value;

use super::extract::ApiJson;
use crate::assistant::{Forwarded, parse_chat_id};
use crate::error::ApiError;
use crate::service::{AccountsState, Principal};

fn pass_through(f: Forwarded) -> Response {
    let mut response = (f.status, f.body).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// `POST /assistant/messages`: `{"message", "context", "chat_id"?}`.
pub async fn send(
    State(state): State<AccountsState>,
    principal: Principal,
    ApiJson(body): ApiJson<Value>,
) -> Result<Response, ApiError> {
    Ok(pass_through(state.assistant_send(&principal, &body).await?))
}

#[derive(Deserialize)]
pub struct ConversationQuery {
    limit: Option<u32>,
    chat_id: Option<String>,
}

#[derive(Deserialize)]
pub struct ChatQuery {
    chat_id: Option<String>,
}

/// An empty `chat_id` is the same as none; anything else must be a well-formed id.
fn chat_id(given: Option<String>) -> Result<Option<String>, ApiError> {
    match given.as_deref() {
        None | Some("") => Ok(None),
        Some(id) => parse_chat_id(id).map(Some),
    }
}

/// `GET /assistant/conversation?limit=N&chat_id=ID`.
pub async fn conversation(
    State(state): State<AccountsState>,
    principal: Principal,
    Query(query): Query<ConversationQuery>,
) -> Result<Response, ApiError> {
    let chat_id = chat_id(query.chat_id)?;
    Ok(pass_through(
        state
            .assistant_conversation(&principal, query.limit, chat_id)
            .await?,
    ))
}

/// `DELETE /assistant/conversation?chat_id=ID`: delete one chat, or without an id "Clear chat"
/// for everything.
pub async fn clear(
    State(state): State<AccountsState>,
    principal: Principal,
    Query(query): Query<ChatQuery>,
) -> Result<Response, ApiError> {
    let chat_id = chat_id(query.chat_id)?;
    Ok(pass_through(
        state.assistant_clear(&principal, chat_id).await?,
    ))
}

/// `GET /assistant/chats`: the caller's chats, newest first.
pub async fn chats(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Response, ApiError> {
    Ok(pass_through(state.assistant_chats(&principal).await?))
}

/// `POST /assistant/chats`: a new empty chat.
pub async fn new_chat(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Response, ApiError> {
    Ok(pass_through(state.assistant_new_chat(&principal).await?))
}
