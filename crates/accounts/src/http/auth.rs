//! Sign-up, sign-in, sign-out and email verification endpoints.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;

use super::cookies::{clear_session_cookie, session_cookie};
use super::extract::{ApiJson, ClientIp, session_tokens};
use crate::error::ApiError;
use crate::service::{AccountsState, ClientInfo, Principal, SessionGrant};

pub(super) fn user_agent(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
}

pub(super) fn push_cookie(response: &mut Response, cookie: &str) {
    if let Ok(value) = HeaderValue::from_str(cookie) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
}

pub(super) fn session_cookie_for(state: &AccountsState, grant: &SessionGrant, now: DateTime<Utc>) -> String {
    let lifetime = (grant.expires_at - now).num_seconds();
    session_cookie(
        &grant.token,
        lifetime,
        state.config().environment.secure_cookies(),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignUpBody {
    email: String,
    password: String,
    display_name: Option<String>,
    /// Also return the session token in the body, for clients that cannot keep cookies.
    #[serde(default)]
    session_token: bool,
}

pub async fn sign_up(
    State(state): State<AccountsState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<SignUpBody>,
) -> Result<Response, ApiError> {
    let client = ClientInfo {
        ip: &ip,
        user_agent: user_agent(&headers),
    };
    let signed_in = state
        .sign_up(
            &body.email,
            body.password,
            body.display_name.as_deref(),
            &client,
        )
        .await?;
    let mut payload = json!({
        "account": signed_in.account,
        "verification_email_sent": signed_in.verification_email_sent,
    });
    if body.session_token {
        payload["session_token"] = json!(signed_in.session.token);
    }
    let mut response = (StatusCode::CREATED, Json(payload)).into_response();
    let cookie = session_cookie_for(&state, &signed_in.session, state.db().clock().now());
    push_cookie(&mut response, &cookie);
    Ok(response)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignInBody {
    email: String,
    password: String,
    #[serde(default)]
    session_token: bool,
}

pub async fn sign_in(
    State(state): State<AccountsState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<SignInBody>,
) -> Result<Response, ApiError> {
    let client = ClientInfo {
        ip: &ip,
        user_agent: user_agent(&headers),
    };
    let signed_in = state.sign_in(&body.email, body.password, &client).await?;
    let mut payload = json!({ "account": signed_in.account });
    if body.session_token {
        payload["session_token"] = json!(signed_in.session.token);
    }
    let mut response = Json(payload).into_response();
    let cookie = session_cookie_for(&state, &signed_in.session, state.db().clock().now());
    push_cookie(&mut response, &cookie);
    Ok(response)
}

/// Idempotent: succeeds whether or not a session existed.
pub async fn sign_out(
    State(state): State<AccountsState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    for token in session_tokens(&headers) {
        state.sign_out(&token).await?;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    push_cookie(
        &mut response,
        &clear_session_cookie(state.config().environment.secure_cookies()),
    );
    Ok(response)
}

/// Ends every session of the signed-in account, this one included.
pub async fn sign_out_everywhere(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Response, ApiError> {
    let ended = state.revoke_all_sessions(principal.account_id()).await?;
    let mut response = Json(json!({ "sessions_ended": ended })).into_response();
    push_cookie(
        &mut response,
        &clear_session_cookie(state.config().environment.secure_cookies()),
    );
    Ok(response)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResetRequestBody {
    email: String,
}

/// Always answers 202, whether or not the address has an account.
pub async fn request_password_reset(
    State(state): State<AccountsState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<ResetRequestBody>,
) -> Result<Response, ApiError> {
    let client = ClientInfo {
        ip: &ip,
        user_agent: user_agent(&headers),
    };
    // The work continues in the background; the handle is not awaited on purpose.
    drop(state.request_password_reset(&body.email, &client)?);
    Ok((StatusCode::ACCEPTED, Json(json!({ "status": "ok" }))).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResetConfirmBody {
    token: String,
    #[serde(alias = "password")]
    new_password: String,
}

pub async fn confirm_password_reset(
    State(state): State<AccountsState>,
    ApiJson(body): ApiJson<ResetConfirmBody>,
) -> Result<Response, ApiError> {
    state
        .confirm_password_reset(&body.token, body.new_password)
        .await?;
    Ok(Json(json!({ "status": "password_changed" })).into_response())
}

pub async fn me(principal: Principal) -> Json<serde_json::Value> {
    Json(json!({ "account": principal.account }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyBody {
    token: String,
}

pub async fn verify_email(
    State(state): State<AccountsState>,
    ApiJson(body): ApiJson<VerifyBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let account = state.verify_email(&body.token).await?;
    Ok(Json(json!({ "account": account })))
}

pub async fn resend_verification(
    State(state): State<AccountsState>,
    principal: Principal,
) -> Result<Response, ApiError> {
    let already_verified = principal.account.email_verified;
    let sent = state.resend_verification(&principal).await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "sent": sent, "already_verified": already_verified })),
    )
        .into_response())
}
