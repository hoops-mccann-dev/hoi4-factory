//! Request extractors: JSON bodies with envelope errors, the authenticated principal and the
//! client address.

use std::net::SocketAddr;

use axum::extract::rejection::JsonRejection;
use axum::extract::{ConnectInfo, FromRef, FromRequest, FromRequestParts, Request};
use axum::http::request::Parts;
use serde::de::DeserializeOwned;

use super::cookies::{SESSION_COOKIE, read_cookie};
use crate::error::ApiError;
use crate::service::{AccountsState, Principal};

/// `Json<T>` whose failures use the error envelope.
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(match rejection {
                JsonRejection::MissingJsonContentType(_) => {
                    ApiError::invalid_request("Send the body as application/json.")
                }
                _ => ApiError::invalid_request("The request body is not valid for this endpoint."),
            }),
        }
    }
}

/// The bearer token of a request, if it sends `Authorization: Bearer`.
pub(crate) fn bearer_token(headers: &axum::http::HeaderMap) -> Option<String> {
    let value = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    (scheme.eq_ignore_ascii_case("bearer") && !token.trim().is_empty())
        .then(|| token.trim().to_owned())
}

/// The session token of a request: `Authorization: Bearer` when present (the cookie is then
/// ignored, so a stale cookie cannot break a token client), else the `hf_session` cookie.
pub(crate) fn session_token(headers: &axum::http::HeaderMap) -> Option<String> {
    bearer_token(headers).or_else(|| read_cookie(headers, SESSION_COOKIE))
}

/// Every session token the request carries: the bearer's and the cookie's.
pub(crate) fn session_tokens(headers: &axum::http::HeaderMap) -> Vec<String> {
    let mut tokens: Vec<String> = bearer_token(headers).into_iter().collect();
    if let Some(cookie) = read_cookie(headers, SESSION_COOKIE) {
        if !tokens.contains(&cookie) {
            tokens.push(cookie);
        }
    }
    tokens
}

/// The signed-in account, resolved from an `Authorization: Bearer` header or the `hf_session`
/// cookie (the header wins when both are present). Any router whose state can produce an
/// [`AccountsState`] may use it as an extractor argument.
impl<S> FromRequestParts<S> for Principal
where
    AccountsState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let accounts = AccountsState::from_ref(state);
        let token = session_token(&parts.headers).ok_or_else(ApiError::unauthenticated)?;
        accounts.authenticate(&token).await
    }
}

/// The caller's address for rate limiting: the connection peer, or the last `X-Forwarded-For`
/// entry (the one appended by the trusted proxy) when `trust_forwarded_for` is set.
pub struct ClientIp(pub String);

impl<S> FromRequestParts<S> for ClientIp
where
    AccountsState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let accounts = AccountsState::from_ref(state);
        if accounts.config().trust_forwarded_for {
            let forwarded = parts
                .headers
                .get_all("x-forwarded-for")
                .iter()
                .filter_map(|v| v.to_str().ok())
                .flat_map(|v| v.split(','))
                .map(str::trim)
                .rfind(|v| !v.is_empty());
            if let Some(ip) = forwarded {
                return Ok(Self(ip.chars().take(64).collect()));
            }
        }
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(addr)| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_owned());
        Ok(Self(peer))
    }
}
