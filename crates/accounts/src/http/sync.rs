//! Setup sync endpoints: projects and preferences with an optimistic version check.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use super::extract::ApiJson;
use crate::error::ApiError;
use crate::service::{AccountsState, Principal};
use crate::sync::{ProjectInput, ProjectKey};

/// A UUID or the client's own name for the project. Anything else is indistinguishable from a
/// project that does not exist.
pub(crate) fn parse_id(raw: &str) -> Result<ProjectKey, ApiError> {
    ProjectKey::parse(raw).ok_or_else(ApiError::not_found)
}

pub async fn list_projects(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Json<Value>, ApiError> {
    let projects = state.sync_list_projects(principal.account_id()).await?;
    Ok(Json(json!({ "projects": projects })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutProject {
    name: String,
    #[serde(default)]
    mod_folder: String,
    #[serde(default)]
    git_remote: Option<String>,
    #[serde(default = "empty_object")]
    config: Value,
    #[serde(default = "empty_object")]
    preferences: Value,
    base_version: i32,
}

fn empty_object() -> Value {
    json!({})
}

pub async fn put_project(
    State(state): State<AccountsState>,
    principal: Principal,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<PutProject>,
) -> Result<Json<Value>, ApiError> {
    let id = parse_id(&id)?;
    let input = ProjectInput {
        name: body.name,
        mod_folder: body.mod_folder,
        git_remote: body.git_remote,
        config: body.config,
        preferences: body.preferences,
    };
    let record = state
        .sync_put_project(principal.account_id(), id, input, body.base_version)
        .await?;
    Ok(Json(record))
}

#[derive(Deserialize)]
pub struct VersionQuery {
    version: Option<i32>,
}

pub async fn delete_project(
    State(state): State<AccountsState>,
    principal: Principal,
    Path(id): Path<String>,
    Query(query): Query<VersionQuery>,
) -> Result<Response, ApiError> {
    let id = parse_id(&id)?;
    let version = query.version.ok_or_else(|| {
        ApiError::invalid_request("Send `?version=N`, the version you last read.")
    })?;
    state
        .sync_delete_project(principal.account_id(), id, version)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn get_preferences(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        state.sync_get_preferences(principal.account_id()).await?,
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutPreferences {
    preferences: Value,
    base_version: i32,
}

pub async fn put_preferences(
    State(state): State<AccountsState>,
    principal: Principal,
    ApiJson(body): ApiJson<PutPreferences>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        state
            .sync_put_preferences(principal.account_id(), body.preferences, body.base_version)
            .await?,
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchPreferences {
    #[serde(default)]
    set: serde_json::Map<String, Value>,
    #[serde(default)]
    remove: Vec<String>,
}

/// Sets and removes single keys. Other keys stay, so clients writing different keys never
/// overwrite each other. No version is needed. The answer carries the new version.
pub async fn patch_preferences(
    State(state): State<AccountsState>,
    principal: Principal,
    ApiJson(body): ApiJson<PatchPreferences>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        state
            .sync_patch_preferences(principal.account_id(), body.set, body.remove)
            .await?,
    ))
}
