//! Sign-in through Discord, Google and GitHub: the start, the provider callback, the app's
//! hand-over and the public list of configured providers. The flow is in `crate::social`.

use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use super::auth::{push_cookie, session_cookie_for, user_agent};
use super::cookies::{OAUTH_COOKIE, clear_oauth_cookie, oauth_cookie, read_cookie};
use super::extract::{ApiJson, ClientIp, session_token};
use crate::error::ApiError;
use crate::service::{AccountsState, ClientInfo};
use crate::social::Provider;

/// Adds `GET /auth/providers`, `POST /auth/handoff` and, for each provider,
/// `GET` and `POST /auth/{provider}/start` and `GET /auth/{provider}/callback`.
pub fn routes(router: Router<AccountsState>) -> Router<AccountsState> {
    let mut router = router
        .route("/auth/providers", get(providers))
        .route("/auth/handoff", axum::routing::post(handoff));
    for provider in Provider::ALL {
        router = router
            .route(
                &format!("/auth/{}/start", provider.slug()),
                get(
                    move |state: State<AccountsState>,
                          ip: ClientIp,
                          headers: HeaderMap,
                          query: Query<StartQuery>| {
                        browser_start(provider, state, ip, headers, query)
                    },
                )
                .post(
                    move |state: State<AccountsState>,
                          ip: ClientIp,
                          headers: HeaderMap,
                          body: ApiJson<AppStartBody>| {
                        app_start(provider, state, ip, headers, body)
                    },
                ),
            )
            .route(
                &format!("/auth/{}/callback", provider.slug()),
                get(
                    move |state: State<AccountsState>,
                          ip: ClientIp,
                          headers: HeaderMap,
                          query: Query<CallbackQuery>| {
                        callback(provider, state, ip, headers, query)
                    },
                ),
            );
    }
    router
}

fn redirect(location: &str) -> Response {
    let mut response = StatusCode::FOUND.into_response();
    if let Ok(value) = HeaderValue::from_str(location) {
        response.headers_mut().insert(header::LOCATION, value);
    }
    response
}

/// `GET /auth/providers`: the providers this server signs in with, in button order. Public,
/// so the clients show only buttons that work.
async fn providers(State(state): State<AccountsState>) -> Response {
    let list: Vec<&str> = state
        .configured_providers()
        .into_iter()
        .map(Provider::slug)
        .collect();
    (
        [(header::CACHE_CONTROL, "no-cache")],
        Json(json!({ "providers": list })),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct StartQuery {
    /// Where to land after a successful sign-in: a path on the site or a URL on an allowed
    /// origin. Anything else lands on the configured default.
    return_to: Option<String>,
    /// `link=1` attaches the provider to the signed-in account instead of signing in.
    link: Option<String>,
}

/// `GET /auth/{provider}/start`: the website's start, a browser navigation.
async fn browser_start(
    provider: Provider,
    State(state): State<AccountsState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Query(query): Query<StartQuery>,
) -> Result<Response, ApiError> {
    let link = if matches!(query.link.as_deref(), Some("1" | "true")) {
        let token = session_token(&headers).ok_or_else(ApiError::unauthenticated)?;
        Some(state.authenticate(&token).await?)
    } else {
        None
    };
    let client = ClientInfo {
        ip: &ip,
        user_agent: user_agent(&headers),
    };
    let start = state
        .social_browser_start(provider, query.return_to.as_deref(), link.as_ref(), &client)
        .await?;
    let mut response = redirect(&start.url);
    push_cookie(
        &mut response,
        &oauth_cookie(&start.nonce, state.config().environment.secure_cookies()),
    );
    Ok(response)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppStartBody {
    /// The app's loopback listener, or a page on an allowed origin (the web edition).
    redirect_uri: String,
    /// base64url(SHA-256(verifier)), 43 characters. The verifier stays in the app.
    code_challenge: String,
    #[serde(default = "s256")]
    code_challenge_method: String,
}

fn s256() -> String {
    "S256".to_owned()
}

/// `POST /auth/{provider}/start`: the app's start. The answer's `url` is opened in the
/// system browser.
async fn app_start(
    provider: Provider,
    State(state): State<AccountsState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<AppStartBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let client = ClientInfo {
        ip: &ip,
        user_agent: user_agent(&headers),
    };
    let url = state
        .social_app_start(
            provider,
            &body.redirect_uri,
            &body.code_challenge,
            &body.code_challenge_method,
            &client,
        )
        .await?;
    Ok(Json(json!({ "url": url, "expires_in": 600 })))
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// `GET /auth/{provider}/callback`: the provider sends the browser here. It always ends in a
/// redirect. The cookie nonce is single use and cleared, whatever the outcome.
async fn callback(
    provider: Provider,
    State(state): State<AccountsState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> Response {
    let client = ClientInfo {
        ip: &ip,
        user_agent: user_agent(&headers),
    };
    let nonce = read_cookie(&headers, OAUTH_COOKIE);
    let end = state
        .social_callback(
            provider,
            query.code.as_deref(),
            query.state.as_deref(),
            query.error.as_deref(),
            nonce.as_deref(),
            session_token(&headers).as_deref(),
            &client,
        )
        .await;
    let mut response = redirect(&end.location);
    let secure = state.config().environment.secure_cookies();
    push_cookie(&mut response, &clear_oauth_cookie(secure));
    if let Some(session) = &end.session {
        let cookie = session_cookie_for(&state, session, state.db().clock().now());
        push_cookie(&mut response, &cookie);
    }
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandoffBody {
    handoff: String,
    code_verifier: String,
    /// Also return the session token in the body, as sign-in does.
    #[serde(default)]
    session_token: bool,
}

/// `POST /auth/handoff`: the app redeems the code its redirect received, with its verifier.
/// The answer is the one `POST /auth/signin` gives.
async fn handoff(
    State(state): State<AccountsState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<HandoffBody>,
) -> Result<Response, ApiError> {
    let client = ClientInfo {
        ip: &ip,
        user_agent: user_agent(&headers),
    };
    let done = state
        .social_handoff(&body.handoff, &body.code_verifier, &client)
        .await?;
    let mut payload = json!({ "account": done.account });
    if body.session_token {
        payload["session_token"] = json!(done.session.token);
    }
    let mut response = Json(payload).into_response();
    let cookie = session_cookie_for(&state, &done.session, state.db().clock().now());
    push_cookie(&mut response, &cookie);
    Ok(response)
}
