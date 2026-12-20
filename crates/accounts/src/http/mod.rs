//! The axum router. Mount it at `/api/v1`.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post, put};

use crate::config::origin_of;
use crate::error::{ApiError, RetryClass};
use crate::service::AccountsState;

mod account;
mod assistant;
mod auth;
pub mod cookies;
mod discord;
mod extract;
mod picture;
mod projects;
mod social;
mod sync;

pub use extract::{ApiJson, ClientIp};

/// Routes relative to `/api/v1`:
///
/// | Method and path | Purpose |
/// |---|---|
/// | `POST /auth/signup` | Create an email and password account, send the verification mail, sign in |
/// | `POST /auth/signin` | Email and password sign-in |
/// | `POST /auth/signout` | End the session |
/// | `POST /auth/signout-all` | End every session of the account |
/// | `POST /auth/password-reset/request` | Mail a reset link (always answers 202) |
/// | `POST /auth/password-reset/confirm` | Set a new password with the link's token; ends all sessions |
/// | `GET /auth/me` | The signed-in account |
/// | `POST /auth/verify-email` | Redeem a verification token |
/// | `POST /auth/resend-verification` | Send a new verification mail |
/// | `GET /auth/providers` | The configured sign-in providers, in button order (public) |
/// | `GET /auth/{discord,google,github}/start` | Website sign-in: redirect to the provider (`?return_to=`, `?link=1` links the signed-in account) |
/// | `POST /auth/{discord,google,github}/start` | App sign-in: `{redirect_uri, code_challenge}` gives the provider URL for the system browser |
/// | `GET /auth/{discord,google,github}/callback` | The provider callback: a session cookie, or a hand-over code for the app |
/// | `POST /auth/handoff` | The app redeems its hand-over code with its verifier, answered like sign-in |
/// | `GET`, `PUT`, `DELETE /account/picture` | The profile picture (still PNG, JPEG or WebP, at most 64 KiB) |
/// | `PATCH /sync/preferences` | Set or remove single preference keys, merged per key |
/// | `PATCH /account/profile` | Change the display name |
/// | `POST /account/discord/start`, `GET /account/discord/callback` | Link a Discord user (scope `identify`) |
/// | `DELETE /account/discord` | Unlink Discord, which also turns support sharing off |
/// | `PUT /account/support-sharing` | The one consent switch for the support bot |
/// | `GET /account/support-reads` | When the support bot read the setup state |
/// | `PUT /sync/projects/{id}/support-state` | Setup's support state of one project, last write wins |
/// | `GET /support/discord/{discord_user_id}` | The support bot's read, with its service token |
/// | `POST /assistant/messages`, `GET`, `DELETE /assistant/conversation` | The ChaosX assistant, forwarded to the bot (`chat_id` picks one chat) |
/// | `GET`, `POST /assistant/chats` | The caller's ChaosX chats, newest first; start a new one |
/// | `POST /account/password` | Change the password, end every other session |
/// | `GET /account/sessions`, `DELETE /account/sessions/{id}` | List, end one session |
/// | `GET /account/export` | One JSON document with everything held about the account |
/// | `DELETE /account` | Erase the account and all its rows |
/// | `GET /sync/projects`, `PUT`, `DELETE /sync/projects/{id}` | Setup project sync with a version check |
/// | `GET`, `PUT /sync/preferences` | Setup preferences with a version check |
/// | `POST /projects`, `GET /projects` | Create, list |
/// | `GET`, `PATCH`, `DELETE /projects/{id}` | Open, rename or change visibility, mark for deletion |
/// | `POST /projects/{id}/restore` | Cancel a pending deletion |
///
/// For the client address (rate limiting), serve the application with
/// `into_make_service_with_connect_info::<SocketAddr>()` or set `FACTORY_TRUST_FORWARDED_FOR`
/// behind a trusted proxy.
pub fn router(state: AccountsState) -> Router {
    social::routes(base_routes())
        .fallback(|| async { ApiError::not_found().into_response() })
        .layer(middleware::from_fn_with_state(state.clone(), origin_guard))
        .with_state(state)
}

fn base_routes() -> Router<AccountsState> {
    Router::new()
        .route("/auth/signup", post(auth::sign_up))
        .route("/auth/signin", post(auth::sign_in))
        .route("/auth/signout", post(auth::sign_out))
        .route("/auth/signout-all", post(auth::sign_out_everywhere))
        .route(
            "/auth/password-reset/request",
            post(auth::request_password_reset),
        )
        .route(
            "/auth/password-reset/confirm",
            post(auth::confirm_password_reset),
        )
        .route("/auth/me", get(auth::me))
        .route("/auth/verify-email", post(auth::verify_email))
        .route("/auth/resend-verification", post(auth::resend_verification))
        .route("/account/profile", patch(account::update_profile))
        .route(
            "/account/picture",
            get(picture::get_picture)
                .put(picture::put_picture)
                .delete(picture::delete_picture)
                .layer(DefaultBodyLimit::max(256 * 1024)),
        )
        .route("/account/discord/start", post(discord::start))
        .route("/account/discord/callback", get(discord::callback))
        .route("/account/discord", delete(discord::unlink))
        .route("/account/support-sharing", put(discord::set_sharing))
        .route("/account/support-reads", get(discord::reads))
        .route(
            "/sync/projects/{id}/support-state",
            put(discord::put_support_state),
        )
        .route(
            "/support/discord/{discord_user_id}",
            get(discord::bot_read),
        )
        .route(
            "/assistant/messages",
            post(assistant::send).layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route(
            "/assistant/conversation",
            get(assistant::conversation).delete(assistant::clear),
        )
        .route(
            "/assistant/chats",
            get(assistant::chats).post(assistant::new_chat),
        )
        .route("/account/password", post(account::change_password))
        .route("/account/sessions", get(account::list_sessions))
        .route("/account/sessions/{id}", delete(account::revoke_session))
        .route("/account/export", get(account::export))
        .route("/account", delete(account::delete))
        .route("/sync/projects", get(sync::list_projects))
        .route(
            "/sync/projects/{id}",
            put(sync::put_project).delete(sync::delete_project),
        )
        .route(
            "/sync/preferences",
            get(sync::get_preferences)
                .put(sync::put_preferences)
                .patch(sync::patch_preferences),
        )
        .route("/projects", post(projects::create).get(projects::list))
        .route(
            "/projects/{id}",
            get(projects::get)
                .patch(projects::update)
                .delete(projects::mark_for_deletion),
        )
        .route("/projects/{id}/restore", post(projects::restore))
}

/// Cross-site request protection for state-changing requests, on top of SameSite=Lax. Every route also accepts `Authorization: Bearer`. A request
/// that names an origin must name one of ours. Without an Origin header, a browser-declared
/// cross-site fetch is refused. Non-browser clients send neither and pass.
async fn origin_guard(
    State(state): State<AccountsState>,
    request: Request,
    next: Next,
) -> Response {
    let unsafe_method = !matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS | Method::TRACE
    );
    if unsafe_method {
        let headers = request.headers();
        let refused = match headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
            Some(origin) => !state
                .config()
                .accepted_origins()
                .contains(&origin_of(origin)),
            None => headers
                .get("sec-fetch-site")
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| v == "cross-site"),
        };
        if refused {
            return ApiError::new(
                StatusCode::FORBIDDEN,
                "origin_not_allowed",
                "This request came from an origin that is not allowed.",
                RetryClass::Terminal,
            )
            .into_response();
        }
    }
    next.run(request).await
}
