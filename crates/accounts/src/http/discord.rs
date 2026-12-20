//! The Discord link, the support sharing switch, the support state and the bot's route.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use super::extract::{ApiJson, bearer_token};
use super::sync::parse_id;
use crate::error::ApiError;
use crate::service::{AccountsState, Principal};

/// `POST /account/discord/start`: Discord's authorization URL for the signed-in caller.
pub async fn start(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Json<Value>, ApiError> {
    let url = state.discord_start(&principal).await?;
    Ok(Json(json!({ "url": url })))
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// `GET /account/discord/callback`: Discord sends the browser here. It always ends in a
/// redirect to the site's account page with the result in the query.
pub async fn callback(
    State(state): State<AccountsState>,
    Query(query): Query<CallbackQuery>,
) -> Result<Response, ApiError> {
    let target = state
        .discord_callback(
            query.code.as_deref(),
            query.state.as_deref(),
            query.error.as_deref(),
        )
        .await?;
    Ok(Redirect::to(&target).into_response())
}

/// `DELETE /account/discord`: unlink and turn sharing off.
pub async fn unlink(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<StatusCode, ApiError> {
    state.discord_unlink(&principal).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharingBody {
    enabled: bool,
}

/// `PUT /account/support-sharing`: the one consent switch.
pub async fn set_sharing(
    State(state): State<AccountsState>,
    principal: Principal,
    ApiJson(body): ApiJson<SharingBody>,
) -> Result<Json<Value>, ApiError> {
    let account = state.set_support_sharing(&principal, body.enabled).await?;
    Ok(Json(json!({ "account": account })))
}

/// `GET /account/support-reads`: when the bot read this account's setup state.
pub async fn reads(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Json<Value>, ApiError> {
    let reads = state.support_reads(principal.account_id()).await?;
    Ok(Json(json!({ "reads": reads })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportStateBody {
    support_state: Value,
}

/// `PUT /sync/projects/{id}/support-state`: Setup's support state for one project.
pub async fn put_support_state(
    State(state): State<AccountsState>,
    principal: Principal,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<SupportStateBody>,
) -> Result<Json<Value>, ApiError> {
    let id = parse_id(&id)?;
    let saved = state
        .put_support_state(principal.account_id(), id, body.support_state)
        .await?;
    Ok(Json(saved))
}

#[derive(Deserialize)]
pub struct BotQuery {
    context: Option<String>,
}

/// `GET /support/discord/{discord_user_id}`: the support bot's read, with its service token.
pub async fn bot_read(
    State(state): State<AccountsState>,
    headers: HeaderMap,
    Path(discord_user_id): Path<String>,
    Query(query): Query<BotQuery>,
) -> Response {
    let bearer = bearer_token(&headers);
    match state
        .support_for_discord(
            bearer.as_deref(),
            &discord_user_id,
            query.context.as_deref(),
        )
        .await
    {
        Ok(body) => (
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            Json(body),
        )
            .into_response(),
        Err(e) => e.into_response(),
    }
}
