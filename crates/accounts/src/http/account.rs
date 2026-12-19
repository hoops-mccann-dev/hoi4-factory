//! Account management endpoints: password, sessions, export and erasure.

use std::str::FromStr;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use super::cookies::clear_session_cookie;
use super::extract::ApiJson;
use crate::error::ApiError;
use crate::ids::SessionId;
use crate::service::{AccountsState, Principal};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PasswordBody {
    current_password: String,
    new_password: String,
}

/// Keeps "left out" (`None`) apart from "set to null" (`Some(None)`).
fn present<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileBody {
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    avatar_color: Option<Option<String>>,
}

pub async fn update_profile(
    State(state): State<AccountsState>,
    principal: Principal,
    ApiJson(body): ApiJson<ProfileBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let account = state
        .update_profile(&principal, body.display_name, body.avatar_color)
        .await?;
    Ok(Json(json!({ "account": account })))
}

pub async fn change_password(
    State(state): State<AccountsState>,
    principal: Principal,
    ApiJson(body): ApiJson<PasswordBody>,
) -> Result<Response, ApiError> {
    state
        .change_password(&principal, body.current_password, body.new_password)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn list_sessions(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(
        json!({ "sessions": state.list_sessions(&principal).await? }),
    ))
}

pub async fn revoke_session(
    State(state): State<AccountsState>,
    principal: Principal,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let id = SessionId::from_str(&id).map_err(|_| ApiError::not_found())?;
    state.revoke_session(&principal, id).await?;
    let mut response = StatusCode::NO_CONTENT.into_response();
    if id == principal.session_id {
        // The caller ended their own session: drop the browser cookie too.
        if let Ok(value) = HeaderValue::from_str(&clear_session_cookie(
            state.config().environment.secure_cookies(),
        )) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    Ok(response)
}

pub async fn export(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Response, ApiError> {
    let document = state.export_account(&principal).await?;
    let mut response = Json(document).into_response();
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"hoi4-account-export.json\""),
    );
    Ok(response)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteBody {
    password: Option<String>,
    confirm_email: Option<String>,
}

pub async fn delete(
    State(state): State<AccountsState>,
    principal: Principal,
    ApiJson(body): ApiJson<DeleteBody>,
) -> Result<Response, ApiError> {
    state
        .delete_account(&principal, body.password, body.confirm_email)
        .await?;
    let mut response = StatusCode::NO_CONTENT.into_response();
    if let Ok(value) = HeaderValue::from_str(&clear_session_cookie(
        state.config().environment.secure_cookies(),
    )) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    Ok(response)
}
