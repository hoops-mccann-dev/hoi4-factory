//! The ChaosX assistant routes: the signed-in caller's messages, forwarded to the bot.

use axum::extract::{Query, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::Value;

use super::extract::ApiJson;
use crate::assistant::Forwarded;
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

/// `POST /assistant/messages`: `{"message", "context"}`.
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
}

/// `GET /assistant/conversation?limit=N`.
pub async fn conversation(
    State(state): State<AccountsState>,
    principal: Principal,
    Query(query): Query<ConversationQuery>,
) -> Result<Response, ApiError> {
    Ok(pass_through(
        state
            .assistant_conversation(&principal, query.limit)
            .await?,
    ))
}

/// `DELETE /assistant/conversation`: "Clear chat".
pub async fn clear(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Response, ApiError> {
    Ok(pass_through(state.assistant_clear(&principal).await?))
}
