//! The profile picture: upload, fetch for its owner, delete.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::error::ApiError;
use crate::service::{AccountsState, Principal};

/// `PUT /account/picture`: the body is the image file itself (PNG, JPEG or WebP, at most
/// 64 KiB). The declared content type is ignored: the server reads the file.
pub async fn put_picture(
    State(state): State<AccountsState>,
    principal: Principal,
    body: Bytes,
) -> Result<Json<serde_json::Value>, ApiError> {
    let version = state
        .put_picture(principal.account_id(), body.to_vec())
        .await?;
    Ok(Json(json!({ "picture_version": version })))
}

#[derive(Deserialize)]
pub struct PictureQuery {
    v: Option<i64>,
}

/// `GET /account/picture?v=N`: the owner's own picture. With the current version in `v` the
/// answer may be cached for good, since a new upload gets a new version.
pub async fn get_picture(
    State(state): State<AccountsState>,
    principal: Principal,
    Query(query): Query<PictureQuery>,
) -> Result<Response, ApiError> {
    let picture = state
        .get_picture(principal.account_id())
        .await?
        .ok_or_else(ApiError::not_found)?;
    let cache = if query.v == Some(picture.version) {
        "private, max-age=31536000, immutable"
    } else {
        "private, no-cache"
    };
    let mut response = (StatusCode::OK, picture.bytes).into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(&picture.content_type) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    if let Ok(value) = HeaderValue::from_str(&format!("\"{}\"", picture.version)) {
        headers.insert(header::ETAG, value);
    }
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; sandbox"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("inline; filename=\"picture\""),
    );
    headers.insert(
        header::VARY,
        HeaderValue::from_static("Cookie, Authorization"),
    );
    Ok(response)
}

/// `DELETE /account/picture`: back to the colour avatar.
pub async fn delete_picture(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Response, ApiError> {
    state.delete_picture(principal.account_id()).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
