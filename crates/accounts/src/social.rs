//! Sign-in and sign-up through Discord, Google and GitHub (the OAuth authorization code flow).
//!
//! Every flow starts with a single-use state that lives ten minutes. The server keeps only its
//! hash, with a PKCE verifier (RFC 7636, S256) that it sends to every provider. A provider that
//! does not know PKCE ignores the extra parameters, as RFC 6749 requires.
//!
//! There are two ways in:
//!
//! * The website navigates to `GET /auth/{provider}/start`. The state is bound to that browser
//!   through a cookie nonce, so a link someone else started cannot sign this browser in to their
//!   account. The callback sets the session cookie and redirects to `return_to`.
//! * The desktop app and the web edition call `POST /auth/{provider}/start` with their own
//!   redirect (a loopback address such as `http://127.0.0.1:PORT/...`, or a page on one of our
//!   origins) and an S256 challenge of a verifier only they hold. The callback redirects there
//!   with a single-use hand-over code, and `POST /auth/handoff` with the verifier issues the
//!   session. The redirect goes to the machine that runs the browser (RFC 8252), so a link
//!   someone else started gives them nothing.
//!
//! The provider's access token is used for the reads the callback needs and dropped. Only an
//! address the provider marks verified is used: Discord's `verified`, Google's
//! `email_verified`, GitHub's primary verified address. A verified address equal to an
//! existing account's address signs in to that account and attaches the identity. Without a
//! verified address nobody is signed in, unless the identity is already attached.

use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::Row;
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::config::{GoogleOAuthConfig, origin_of};
use crate::error::{ApiError, RetryClass};
use crate::github::{GitHubClient, GitHubError};
use crate::ids::{AccountId, SessionId};
use crate::model::Account;
use crate::ratelimit;
use crate::service::{AccountsState, ClientInfo, Principal, SessionGrant};
use crate::store::AccountRow;
use crate::text::{normalize_display_name, normalize_email};
use crate::tokens::{hash_token, random_token};

/// How long a started sign-in may wait for the provider's callback.
const STATE_TTL_SECONDS: i64 = 10 * 60;
/// How long a hand-over code may wait for the app.
const HANDOFF_TTL_SECONDS: i64 = 5 * 60;
const MAX_REDIRECT_CHARS: usize = 512;

/// A sign-in provider. [`Provider::ALL`] is the order the clients show the buttons in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Discord,
    Google,
    GitHub,
}

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::Discord, Provider::Google, Provider::GitHub];

    /// The path segment and the prefix of the error codes.
    pub fn slug(self) -> &'static str {
        match self {
            Provider::Discord => "discord",
            Provider::Google => "google",
            Provider::GitHub => "github",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::Discord => "Discord",
            Provider::Google => "Google",
            Provider::GitHub => "GitHub",
        }
    }

    fn from_slug(slug: &str) -> Option<Self> {
        Provider::ALL.into_iter().find(|p| p.slug() == slug)
    }

    pub(crate) fn not_configured(self) -> ApiError {
        let code = match self {
            Provider::Discord => "discord_not_configured",
            Provider::Google => "google_not_configured",
            Provider::GitHub => "github_not_configured",
        };
        ApiError::new(
            StatusCode::NOT_FOUND,
            code,
            format!("{} sign-in is not available on this server.", self.label()),
            RetryClass::Terminal,
        )
    }

    pub(crate) fn already_linked(self) -> ApiError {
        let code = match self {
            Provider::Discord => "discord_already_linked",
            Provider::Google => "google_already_linked",
            Provider::GitHub => "github_already_linked",
        };
        ApiError::conflict(
            code,
            format!(
                "This {} account is already linked to another account.",
                self.label()
            ),
        )
    }
}

/// Who the provider says signed in. `verified_email` is set only when the provider marks the
/// address verified.
#[derive(Debug, Clone)]
pub struct Identity {
    pub provider: Provider,
    /// The provider's stable user id.
    pub subject: String,
    /// Discord's username, kept with the Discord link.
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub verified_email: Option<String>,
}

/// How an identity is attached to an existing account. See `Store::attach_identity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attach {
    /// A signed-in account links the provider. The address stays as it is.
    Link,
    /// The provider verified the account's own address.
    VerifiedEmail,
    /// As `VerifiedEmail`, for an account that never proved its address.
    TakeOver,
}

/// A failure inside the callback. The browser is redirected with `?error=<slug>_<reason>`.
fn failure(reason: &'static str, message: &str) -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        reason,
        message.to_owned(),
        RetryClass::RefreshPreconditions,
    )
}

fn state_mismatch() -> ApiError {
    failure(
        "state_mismatch",
        "The sign-in could not be matched to this browser. Start again.",
    )
}

fn email_conflict(provider: Provider) -> ApiError {
    ApiError::conflict(
        "email_conflict",
        format!(
            "This email address belongs to an account linked to a different {} account.",
            provider.label()
        ),
    )
}

fn invalid_handoff() -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        "invalid_handoff",
        "This sign-in has expired or was already used. Start again.",
        RetryClass::RequiresAuthorization,
    )
}

/// The PKCE S256 challenge of `verifier`.
pub fn s256(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn is_base64url(value: &str) -> bool {
    value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A provider's answer to one HTTP step, sorted into the reasons the clients show.
enum StepError {
    Unreachable,
    Rejected,
    BadResponse,
}

impl StepError {
    fn into_api(self, provider: Provider) -> ApiError {
        let (reason, message, status) = match self {
            StepError::Unreachable => (
                "unreachable",
                format!("{} could not be reached. Try again.", provider.label()),
                StatusCode::BAD_GATEWAY,
            ),
            StepError::Rejected => (
                "code_rejected",
                format!(
                    "{} did not accept the sign-in. Start again.",
                    provider.label()
                ),
                StatusCode::BAD_REQUEST,
            ),
            StepError::BadResponse => (
                "bad_response",
                format!(
                    "{} returned an unexpected answer. Try again later.",
                    provider.label()
                ),
                StatusCode::BAD_GATEWAY,
            ),
        };
        ApiError::new(status, reason, message, RetryClass::RefreshPreconditions)
    }
}

impl From<GitHubError> for StepError {
    fn from(err: GitHubError) -> Self {
        // The text may describe the remote answer. It never holds token material.
        tracing::warn!(error = %err, "GitHub OAuth step failed");
        match err {
            GitHubError::Transport(_) => StepError::Unreachable,
            GitHubError::Rejected(_) => StepError::Rejected,
            GitHubError::BadResponse(_) => StepError::BadResponse,
        }
    }
}

/// Discord and Google: the token exchange and one user read, over plain HTTP.
pub(crate) struct OAuthHttp {
    http: reqwest::Client,
}

impl OAuthHttp {
    pub fn new() -> Result<Self, reqwest::Error> {
        let http = reqwest::Client::builder()
            .user_agent(concat!("hoi4-factory/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self { http })
    }

    /// Exchanges `code` and returns the access token. A 4xx answer is the provider refusing
    /// the code (used, expired, wrong verifier).
    async fn exchange(
        &self,
        provider: Provider,
        token_url: &str,
        form: &[(&str, &str)],
    ) -> Result<String, StepError> {
        let response = self
            .http
            .post(token_url)
            .header(reqwest::header::ACCEPT, "application/json")
            .form(form)
            .send()
            .await
            .map_err(|_| {
                tracing::warn!(provider = provider.slug(), "token endpoint unreachable");
                StepError::Unreachable
            })?;
        let status = response.status();
        if status.is_client_error() {
            tracing::warn!(provider = provider.slug(), %status, "the provider refused the code");
            return Err(StepError::Rejected);
        }
        if !status.is_success() {
            tracing::warn!(provider = provider.slug(), %status, "token endpoint failed");
            return Err(StepError::BadResponse);
        }
        let body: Value = response.json().await.map_err(|_| StepError::BadResponse)?;
        body.get("access_token")
            .and_then(Value::as_str)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .ok_or(StepError::BadResponse)
    }

    async fn read(&self, provider: Provider, url: &str, token: &str) -> Result<Value, StepError> {
        let response = self
            .http
            .get(url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| StepError::Unreachable)?;
        if !response.status().is_success() {
            tracing::warn!(provider = provider.slug(), status = %response.status(), "user read failed");
            return Err(StepError::BadResponse);
        }
        response.json().await.map_err(|_| StepError::BadResponse)
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// `true`, or the string `"true"` some OpenID providers send.
fn truthy(value: &Value, key: &str) -> bool {
    match value.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s == "true",
        _ => false,
    }
}

/// The row of a started sign-in, consumed by its callback.
struct Started {
    provider: Provider,
    verifier: String,
    browser_hash: Option<Vec<u8>>,
    app_redirect: Option<String>,
    app_challenge: Option<String>,
    return_to: Option<String>,
    link: Option<(AccountId, SessionId)>,
    expires_at: DateTime<Utc>,
}

/// What a website start needs to answer: the provider URL and the cookie nonce.
pub struct BrowserStart {
    pub url: String,
    pub nonce: String,
}

/// Where the callback sends the browser, and the session to set as a cookie.
pub struct CallbackEnd {
    pub location: String,
    pub session: Option<SessionGrant>,
}

/// What a redeemed hand-over gives the app.
pub struct HandedOver {
    pub account: Account,
    pub session: SessionGrant,
}

fn with_query(base: &str, pairs: &[(&str, &str)]) -> String {
    match url::Url::parse(base) {
        Ok(mut url) => {
            url.query_pairs_mut().extend_pairs(pairs);
            url.to_string()
        }
        Err(_) => base.to_owned(),
    }
}

impl AccountsState {
    /// The providers this server can sign in with, in button order.
    pub fn configured_providers(&self) -> Vec<Provider> {
        Provider::ALL
            .into_iter()
            .filter(|p| self.provider_ready(*p))
            .collect()
    }

    fn provider_ready(&self, provider: Provider) -> bool {
        match provider {
            Provider::Discord => self.inner.discord.is_some(),
            Provider::Google => self.config().google.is_some(),
            Provider::GitHub => self.inner.github.is_some(),
        }
    }

    fn require_provider(&self, provider: Provider) -> Result<(), ApiError> {
        if self.provider_ready(provider) {
            Ok(())
        } else {
            Err(provider.not_configured())
        }
    }

    fn google(&self) -> Result<&GoogleOAuthConfig, ApiError> {
        self.config()
            .google
            .as_ref()
            .ok_or_else(|| Provider::Google.not_configured())
    }

    fn github_client(&self) -> Result<Arc<dyn GitHubClient>, ApiError> {
        self.inner
            .github
            .clone()
            .ok_or_else(|| Provider::GitHub.not_configured())
    }

    /// The provider's authorization URL for `state` and the PKCE challenge.
    fn authorize_url(
        &self,
        provider: Provider,
        state: &str,
        challenge: &str,
    ) -> Result<String, ApiError> {
        let pkce = [
            ("state", state),
            ("code_challenge", challenge),
            ("code_challenge_method", "S256"),
            ("response_type", "code"),
        ];
        Ok(match provider {
            Provider::Discord => {
                let dc = &self
                    .inner
                    .discord
                    .as_ref()
                    .ok_or_else(|| provider.not_configured())?
                    .config;
                let mut pairs = vec![
                    ("client_id", dc.client_id.as_str()),
                    ("redirect_uri", dc.signin_redirect_uri.as_str()),
                    ("scope", "identify email"),
                    // Always the consent page: a sign-in never completes without a click.
                    ("prompt", "consent"),
                ];
                pairs.extend(pkce);
                with_query(&dc.authorize_url, &pairs)
            }
            Provider::Google => {
                let google = self.google()?;
                let mut pairs = vec![
                    ("client_id", google.client_id.as_str()),
                    ("redirect_uri", google.redirect_uri.as_str()),
                    ("scope", "openid email profile"),
                    ("prompt", "select_account"),
                ];
                pairs.extend(pkce);
                with_query(&google.authorize_url, &pairs)
            }
            Provider::GitHub => self.github_client()?.authorize_url(state, challenge),
        })
    }

    /// Resolves a `return_to` to an absolute URL on one of our origins. A path is taken
    /// relative to the site. Anything else falls back to the configured landing page.
    fn landing(&self, return_to: Option<&str>) -> String {
        let site = self.config().public_url.trim_end_matches('/');
        let resolve = |target: &str| -> Option<String> {
            if target.len() > MAX_REDIRECT_CHARS || target.contains('\\') {
                return None;
            }
            if target.starts_with('/') && !target.starts_with("//") {
                // Parsed, so the result is encoded and stays on the site's own origin.
                let url = url::Url::parse(&format!("{site}{target}")).ok()?;
                return (origin_of(url.as_str()) == origin_of(site)).then(|| url.to_string());
            }
            let url = url::Url::parse(target).ok()?;
            let allowed = matches!(url.scheme(), "http" | "https")
                && url.username().is_empty()
                && url.password().is_none()
                && self
                    .config()
                    .accepted_origins()
                    .contains(&origin_of(target));
            allowed.then(|| url.to_string())
        };
        return_to
            .and_then(resolve)
            .or_else(|| resolve(&self.config().post_login_redirect))
            .unwrap_or_else(|| format!("{site}/"))
    }

    /// Checks an app's redirect: plain HTTP on a loopback address (any port), or HTTPS on one
    /// of the accepted origins. No credentials and no fragment.
    fn check_app_redirect(&self, redirect: &str) -> Result<String, ApiError> {
        let bad = || {
            ApiError::invalid_request(
                "redirect_uri must be http://127.0.0.1, http://[::1] or http://localhost with a \
                 port, or a page on an allowed origin.",
            )
            .with_id("field", "redirect_uri")
        };
        if redirect.len() > MAX_REDIRECT_CHARS {
            return Err(bad());
        }
        let url = url::Url::parse(redirect).map_err(|_| bad())?;
        if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
            return Err(bad());
        }
        let loopback = url.scheme() == "http"
            && matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
        let ours = url.scheme() == "https"
            && self
                .config()
                .accepted_origins()
                .contains(&origin_of(redirect));
        if loopback || ours {
            Ok(url.to_string())
        } else {
            Err(bad())
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn insert_state(
        &self,
        provider: Provider,
        browser_hash: Option<Vec<u8>>,
        app_redirect: Option<&str>,
        app_challenge: Option<&str>,
        return_to: Option<&str>,
        link: Option<&Principal>,
    ) -> Result<String, ApiError> {
        let state = random_token();
        let verifier = random_token();
        let now = self.now();
        let pool = self.db().pool();
        sqlx::query("DELETE FROM oauth_signin_states WHERE expires_at <= $1")
            .bind(now)
            .execute(pool)
            .await?;
        sqlx::query(
            "INSERT INTO oauth_signin_states (state_hash, provider, pkce_verifier, browser_hash,
                 app_redirect, app_challenge, return_to, link_account_id, link_session_id, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(hash_token(&state))
        .bind(provider.slug())
        .bind(&verifier)
        .bind(browser_hash)
        .bind(app_redirect)
        .bind(app_challenge)
        .bind(return_to.filter(|r| r.len() <= MAX_REDIRECT_CHARS))
        .bind(link.map(|p| p.account_id().0))
        .bind(link.map(|p| p.session_id.0))
        .bind(now + chrono::Duration::seconds(STATE_TTL_SECONDS))
        .execute(pool)
        .await?;
        self.authorize_url(provider, &state, &s256(&verifier))
    }

    /// The website's start. `link` is the signed-in caller when the start asked to link the
    /// provider to the current account instead of signing in.
    pub async fn social_browser_start(
        &self,
        provider: Provider,
        return_to: Option<&str>,
        link: Option<&Principal>,
        client: &ClientInfo<'_>,
    ) -> Result<BrowserStart, ApiError> {
        self.require_provider(provider)?;
        self.limit(ratelimit::SIGNIN_IP, client.ip)?;
        let nonce = random_token();
        let url = self
            .insert_state(
                provider,
                Some(hash_token(&nonce)),
                None,
                None,
                return_to,
                link,
            )
            .await?;
        Ok(BrowserStart { url, nonce })
    }

    /// The app's start: the provider URL to open in the system browser.
    pub async fn social_app_start(
        &self,
        provider: Provider,
        redirect_uri: &str,
        code_challenge: &str,
        method: &str,
        client: &ClientInfo<'_>,
    ) -> Result<String, ApiError> {
        self.require_provider(provider)?;
        self.limit(ratelimit::SIGNIN_IP, client.ip)?;
        let redirect = self.check_app_redirect(redirect_uri)?;
        if method != "S256" {
            return Err(
                ApiError::invalid_request("code_challenge_method must be S256.")
                    .with_id("field", "code_challenge_method"),
            );
        }
        if code_challenge.len() != 43 || !is_base64url(code_challenge) {
            return Err(ApiError::invalid_request(
                "code_challenge must be the base64url SHA-256 of the verifier (43 characters).",
            )
            .with_id("field", "code_challenge"));
        }
        self.insert_state(
            provider,
            None,
            Some(&redirect),
            Some(code_challenge),
            None,
            None,
        )
        .await
    }

    async fn take_state(&self, state: &str) -> Result<Option<Started>, ApiError> {
        let row = sqlx::query(
            "DELETE FROM oauth_signin_states WHERE state_hash = $1
             RETURNING provider, pkce_verifier, browser_hash, app_redirect, app_challenge,
                       return_to, link_account_id, link_session_id, expires_at",
        )
        .bind(hash_token(state))
        .fetch_optional(self.db().pool())
        .await?;
        let Some(row) = row else { return Ok(None) };
        let provider: String = row.try_get("provider")?;
        let Some(provider) = Provider::from_slug(&provider) else {
            return Ok(None);
        };
        let link_account: Option<Uuid> = row.try_get("link_account_id")?;
        let link_session: Option<Uuid> = row.try_get("link_session_id")?;
        Ok(Some(Started {
            provider,
            verifier: row.try_get("pkce_verifier")?,
            browser_hash: row.try_get("browser_hash")?,
            app_redirect: row.try_get("app_redirect")?,
            app_challenge: row.try_get("app_challenge")?,
            return_to: row.try_get("return_to")?,
            link: link_account
                .zip(link_session)
                .map(|(a, s)| (AccountId(a), SessionId(s))),
            expires_at: row.try_get("expires_at")?,
        }))
    }

    /// Finishes a sign-in from the provider's redirect. It never fails: every outcome is a
    /// redirect, with `?error=<provider>_<reason>` when it did not work.
    #[allow(clippy::too_many_arguments)]
    pub async fn social_callback(
        &self,
        provider: Provider,
        code: Option<&str>,
        state: Option<&str>,
        error: Option<&str>,
        browser_nonce: Option<&str>,
        browser_session: Option<&str>,
        client: &ClientInfo<'_>,
    ) -> CallbackEnd {
        let signin_page = self.config().signin_url.clone();
        let fail_to = |base: &str, err: &ApiError| {
            let reason = err
                .code
                .strip_prefix(provider.slug())
                .and_then(|r| r.strip_prefix('_'))
                .unwrap_or(err.code);
            CallbackEnd {
                location: with_query(base, &[("error", &format!("{}_{reason}", provider.slug()))]),
                session: None,
            }
        };
        // The state is consumed first, whatever happens next, so it works once.
        let started = match state.filter(|s| !s.is_empty() && s.len() <= 128) {
            None => None,
            Some(s) => match self.take_state(s).await {
                Ok(found) => found,
                Err(e) => return fail_to(&signin_page, &e),
            },
        };
        let Some(started) = started.filter(|s| s.provider == provider && s.expires_at > self.now())
        else {
            return fail_to(&signin_page, &state_mismatch());
        };
        // A website flow must come back to the browser that started it.
        if let Some(expected) = &started.browser_hash {
            let presented = browser_nonce.map(hash_token).unwrap_or_default();
            if presented.len() != expected.len() || !bool::from(presented.ct_eq(expected)) {
                return fail_to(&signin_page, &state_mismatch());
            }
        }
        let error_base = match (&started.app_redirect, &started.link) {
            (Some(app), _) => app.clone(),
            (None, Some(_)) => self.landing(started.return_to.as_deref()),
            (None, None) => signin_page.clone(),
        };
        match self
            .finish_callback(provider, &started, code, error, browser_session, client)
            .await
        {
            Ok(end) => end,
            Err(e) => fail_to(&error_base, &e),
        }
    }

    async fn finish_callback(
        &self,
        provider: Provider,
        started: &Started,
        code: Option<&str>,
        error: Option<&str>,
        browser_session: Option<&str>,
        client: &ClientInfo<'_>,
    ) -> Result<CallbackEnd, ApiError> {
        if error.is_some() {
            return Err(failure("denied", "The sign-in was cancelled or denied."));
        }
        self.require_provider(provider)?;
        self.limit(ratelimit::SIGNIN_IP, client.ip)?;
        let code = code
            .filter(|c| !c.is_empty() && c.len() <= 512)
            .ok_or_else(|| StepError::Rejected.into_api(provider))?;
        // A link finishes only in the browser and session that started it.
        if let Some((account, session)) = started.link {
            let principal = match browser_session {
                Some(token) => self.authenticate(token).await.ok(),
                None => None,
            };
            let same =
                principal.is_some_and(|p| p.account_id() == account && p.session_id == session);
            if !same {
                return Err(state_mismatch());
            }
        }
        let identity = self.identify(provider, code, &started.verifier).await?;
        if let Some((account, _)) = started.link {
            self.link_identity(account, &identity).await?;
            return Ok(CallbackEnd {
                location: self.landing(started.return_to.as_deref()),
                session: None,
            });
        }
        let row = self.resolve_identity(&identity).await?;
        match (&started.app_redirect, &started.app_challenge) {
            (Some(redirect), Some(challenge)) => {
                let handoff = random_token();
                let now = self.now();
                sqlx::query("DELETE FROM oauth_handoffs WHERE expires_at <= $1")
                    .bind(now)
                    .execute(self.db().pool())
                    .await?;
                sqlx::query(
                    "INSERT INTO oauth_handoffs (code_hash, account_id, app_challenge, expires_at)
                     VALUES ($1, $2, $3, $4)",
                )
                .bind(hash_token(&handoff))
                .bind(row.id.0)
                .bind(challenge)
                .bind(now + chrono::Duration::seconds(HANDOFF_TTL_SECONDS))
                .execute(self.db().pool())
                .await?;
                Ok(CallbackEnd {
                    location: with_query(redirect, &[("handoff", &handoff)]),
                    session: None,
                })
            }
            _ => {
                let session = self.issue_session(row.id, client).await?;
                Ok(CallbackEnd {
                    location: self.landing(started.return_to.as_deref()),
                    session: Some(session),
                })
            }
        }
    }

    /// Exchanges the code and reads who signed in. The access token lives only here.
    async fn identify(
        &self,
        provider: Provider,
        code: &str,
        verifier: &str,
    ) -> Result<Identity, ApiError> {
        let step = |e: StepError| e.into_api(provider);
        match provider {
            Provider::GitHub => {
                let gh = self.github_client()?;
                let token = gh
                    .exchange_code(code, verifier)
                    .await
                    .map_err(|e| step(e.into()))?;
                let user = gh.fetch_user(&token).await.map_err(|e| step(e.into()))?;
                let email = gh
                    .fetch_verified_primary_email(&token)
                    .await
                    .map_err(|e| step(e.into()))?;
                drop(token);
                Ok(Identity {
                    provider,
                    subject: user.id.to_string(),
                    username: None,
                    display_name: user
                        .name
                        .map(|n| n.trim().to_owned())
                        .filter(|n| !n.is_empty())
                        .or(Some(user.login)),
                    verified_email: email,
                })
            }
            Provider::Discord => {
                let dc = &self
                    .inner
                    .discord
                    .as_ref()
                    .ok_or_else(|| provider.not_configured())?
                    .config;
                let token = self
                    .inner
                    .oauth
                    .exchange(
                        provider,
                        &dc.token_url,
                        &[
                            ("client_id", dc.client_id.as_str()),
                            ("client_secret", dc.client_secret.0.as_str()),
                            ("grant_type", "authorization_code"),
                            ("code", code),
                            ("redirect_uri", dc.signin_redirect_uri.as_str()),
                            ("code_verifier", verifier),
                        ],
                    )
                    .await
                    .map_err(step)?;
                let url = format!("{}/users/@me", dc.api_base.trim_end_matches('/'));
                let user = self
                    .inner
                    .oauth
                    .read(provider, &url, &token)
                    .await
                    .map_err(step)?;
                drop(token);
                let id = text(&user, "id").unwrap_or_default();
                if id.is_empty() || id.len() > 32 || !id.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(step(StepError::BadResponse));
                }
                let username: String = text(&user, "username")
                    .unwrap_or_default()
                    .chars()
                    .take(64)
                    .collect();
                Ok(Identity {
                    provider,
                    subject: id,
                    display_name: text(&user, "global_name").or_else(|| Some(username.clone())),
                    username: Some(username),
                    verified_email: text(&user, "email").filter(|_| truthy(&user, "verified")),
                })
            }
            Provider::Google => {
                let google = self.google()?;
                let token = self
                    .inner
                    .oauth
                    .exchange(
                        provider,
                        &google.token_url,
                        &[
                            ("client_id", google.client_id.as_str()),
                            ("client_secret", google.client_secret.0.as_str()),
                            ("grant_type", "authorization_code"),
                            ("code", code),
                            ("redirect_uri", google.redirect_uri.as_str()),
                            ("code_verifier", verifier),
                        ],
                    )
                    .await
                    .map_err(step)?;
                let user = self
                    .inner
                    .oauth
                    .read(provider, &google.userinfo_url, &token)
                    .await
                    .map_err(step)?;
                drop(token);
                let sub = text(&user, "sub").unwrap_or_default();
                if sub.is_empty() || sub.len() > 255 {
                    return Err(step(StepError::BadResponse));
                }
                Ok(Identity {
                    provider,
                    subject: sub,
                    username: None,
                    display_name: text(&user, "name"),
                    verified_email: text(&user, "email")
                        .filter(|_| truthy(&user, "email_verified")),
                })
            }
        }
    }

    fn subject_of(row: &AccountRow, provider: Provider) -> Option<String> {
        match provider {
            Provider::GitHub => row.github_user_id.map(|id| id.to_string()),
            Provider::Google => row.google_sub.clone(),
            Provider::Discord => row.discord_user_id.clone(),
        }
    }

    /// Attaches the identity to a signed-in account that asked to link it.
    async fn link_identity(&self, account: AccountId, identity: &Identity) -> Result<(), ApiError> {
        let store = &self.inner.store;
        let row = store
            .find_by_id(account)
            .await?
            .ok_or_else(ApiError::unauthenticated)?;
        match Self::subject_of(&row, identity.provider) {
            Some(existing) if existing == identity.subject => {
                // The same Discord user, now proved in a browser-bound flow: it may sign in.
                if identity.provider == Provider::Discord && !row.discord_signin {
                    store
                        .allow_discord_signin(account, &identity.subject)
                        .await?;
                }
                Ok(())
            }
            Some(_) => Err(identity.provider.already_linked()),
            None => {
                let attached = store
                    .attach_identity(account, identity, self.now(), Attach::Link)
                    .await?;
                if attached {
                    Ok(())
                } else {
                    Err(identity.provider.already_linked())
                }
            }
        }
    }

    /// The account the identity signs in to: the one it is attached to, else the one whose
    /// address the provider verified (the identity is attached to it), else a new verified
    /// account.
    async fn resolve_identity(&self, identity: &Identity) -> Result<AccountRow, ApiError> {
        let store = &self.inner.store;
        let provider = identity.provider;
        let row = if let Some(row) = store.find_by_identity(provider, &identity.subject).await? {
            if provider == Provider::Discord && !row.discord_signin {
                // Linked through the older route, which is not bound to the browser that started
                // it: only the account's own verified address lets this Discord user sign in.
                let same_address = identity
                    .verified_email
                    .as_deref()
                    .and_then(|email| normalize_email(email).ok())
                    .is_some_and(|email| email.eq_ignore_ascii_case(&row.email))
                    && row.email_verified_at.is_some();
                if !same_address {
                    return Err(provider.already_linked());
                }
                store
                    .allow_discord_signin(row.id, &identity.subject)
                    .await?;
            }
            row
        } else {
            let unavailable = || {
                ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "email_unavailable",
                    format!(
                        "{} did not share a verified email address. Verify it there and try again.",
                        provider.label()
                    ),
                    RetryClass::RefreshPreconditions,
                )
            };
            let email = identity.verified_email.as_deref().ok_or_else(unavailable)?;
            let email = normalize_email(email).map_err(|_| unavailable())?;
            let now = self.now();
            match store.find_by_email(&email).await? {
                Some(existing) if Self::subject_of(&existing, provider).is_some() => {
                    return Err(email_conflict(provider));
                }
                Some(existing) => {
                    if !existing.is_active() {
                        return Err(ApiError::account_disabled());
                    }
                    let attach = if existing.email_verified_at.is_none() {
                        Attach::TakeOver
                    } else {
                        Attach::VerifiedEmail
                    };
                    let attached = store
                        .attach_identity(existing.id, identity, now, attach)
                        .await?;
                    if !attached {
                        return Err(email_conflict(provider));
                    }
                    store
                        .find_by_id(existing.id)
                        .await?
                        .ok_or_else(ApiError::unauthenticated)?
                }
                None => {
                    if !self.config().signup_allowed(&email) {
                        return Err(ApiError::signup_closed());
                    }
                    let display_name =
                        normalize_display_name(identity.display_name.as_deref(), &email)
                            .or_else(|_| normalize_display_name(None, &email))?;
                    store
                        .insert_identity_account(identity, &email, &display_name, now)
                        .await?
                }
            }
        };
        if !row.is_active() {
            return Err(ApiError::account_disabled());
        }
        Ok(row)
    }

    /// Redeems a hand-over code with the app's verifier and issues the session. The code
    /// works once, whether or not the verifier matches.
    pub async fn social_handoff(
        &self,
        handoff: &str,
        code_verifier: &str,
        client: &ClientInfo<'_>,
    ) -> Result<HandedOver, ApiError> {
        self.limit(ratelimit::SIGNIN_IP, client.ip)?;
        if handoff.is_empty() || handoff.len() > 128 {
            return Err(invalid_handoff());
        }
        let row = sqlx::query(
            "DELETE FROM oauth_handoffs WHERE code_hash = $1
             RETURNING account_id, app_challenge, expires_at",
        )
        .bind(hash_token(handoff))
        .fetch_optional(self.db().pool())
        .await?
        .ok_or_else(invalid_handoff)?;
        let expires_at: DateTime<Utc> = row.try_get("expires_at")?;
        let challenge: String = row.try_get("app_challenge")?;
        let presented = s256(code_verifier);
        let matches: bool = presented.as_bytes().ct_eq(challenge.as_bytes()).into();
        let well_formed = (43..=128).contains(&code_verifier.len())
            && code_verifier
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'));
        if expires_at <= self.now() || !well_formed || !matches {
            return Err(invalid_handoff());
        }
        let account = AccountId(row.try_get::<Uuid, _>("account_id")?);
        let row = self
            .inner
            .store
            .find_by_id(account)
            .await?
            .ok_or_else(invalid_handoff)?;
        if !row.is_active() {
            return Err(ApiError::account_disabled());
        }
        let session = self.issue_session(row.id, client).await?;
        Ok(HandedOver {
            account: row.view(),
            session,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s256_matches_the_rfc_7636_example() {
        assert_eq!(
            s256("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn providers_have_stable_slugs_in_button_order() {
        let slugs: Vec<_> = Provider::ALL.iter().map(|p| p.slug()).collect();
        assert_eq!(slugs, ["discord", "google", "github"]);
        for p in Provider::ALL {
            assert_eq!(Provider::from_slug(p.slug()), Some(p));
            assert!(p.not_configured().code.starts_with(p.slug()));
            assert!(p.already_linked().code.starts_with(p.slug()));
        }
    }

    #[test]
    fn only_a_marked_address_counts_as_verified() {
        let v = serde_json::json!({"a": true, "b": "true", "c": false, "d": "yes"});
        assert!(truthy(&v, "a") && truthy(&v, "b"));
        assert!(!truthy(&v, "c") && !truthy(&v, "d") && !truthy(&v, "missing"));
    }
}
