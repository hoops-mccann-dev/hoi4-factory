//! Configuration for the accounts component.
//!
//! [`AccountsConfig::from_env`] reads these variables:
//!
//! | Variable | Meaning | Default |
//! |---|---|---|
//! | `FACTORY_ENV` | `development` or `production` | `production` |
//! | `FACTORY_PUBLIC_URL` | Public origin of the service, used for links, redirect URI and origin checks | `http://localhost:8080` in development, required in production (https) |
//! | `FACTORY_ALLOWED_ORIGINS` | Extra comma separated origins accepted on unsafe requests (for example a Vite dev server) | none |
//! | `FACTORY_SMTP_URL` | SMTP transport URL. Unset in production means no mail | `smtp://mailpit:1025` in development |
//! | `FACTORY_SIGNUP_ALLOWLIST` | Comma separated emails allowed to create an account (password or GitHub). Existing accounts still sign in | unset: open |
//! | `FACTORY_RESET_LINK`, `FACTORY_VERIFY_LINK` | URL templates with `{token}` (URL-encoded) for the links in the reset and verification mails | `{public_url}/reset-password?token={token}`, `{public_url}/verify-email?token={token}` |
//! | `FACTORY_MAIL_DISABLED` | `true` switches mail off: password reset answers 503 `mail_unavailable`, no verification mail | `false` |
//! | `FACTORY_MAIL_FROM` | From address | `HOI4 Factory <noreply@localhost>` |
//! | `FACTORY_TRUST_FORWARDED_FOR` | `true` when a trusted reverse proxy sets `X-Forwarded-For` | `false` |
//! | `FACTORY_GITHUB_CLIENT_ID`, `FACTORY_GITHUB_CLIENT_SECRET` | GitHub App user authorization credentials. GitHub sign-in is disabled when absent | none |
//! | `FACTORY_GITHUB_API_BASE`, `FACTORY_GITHUB_AUTHORIZE_URL`, `FACTORY_GITHUB_TOKEN_URL` | Overrides for the GitHub endpoints (tests, GitHub Enterprise) | public GitHub |
//! | `FACTORY_GITHUB_REDIRECT_URI` | The GitHub callback registered on the App | `{api_url}/api/v1/auth/github/callback` |
//! | `FACTORY_GOOGLE_CLIENT_ID`, `FACTORY_GOOGLE_CLIENT_SECRET` | Google OAuth client. Google sign-in is disabled when absent | none |
//! | `FACTORY_GOOGLE_REDIRECT_URI`, `FACTORY_GOOGLE_AUTHORIZE_URL`, `FACTORY_GOOGLE_TOKEN_URL`, `FACTORY_GOOGLE_USERINFO_URL` | Overrides for the Google callback and endpoints (tests) | public Google, `{api_url}/api/v1/auth/google/callback` |
//! | `FACTORY_DISCORD_CLIENT_ID`, `FACTORY_DISCORD_CLIENT_SECRET` | Discord application. Discord linking and Discord sign-in are disabled when absent | none |
//! | `FACTORY_DISCORD_SIGNIN_REDIRECT_URI` | The Discord sign-in callback registered on the application | `{api_url}/api/v1/auth/discord/callback` |
//! | `FACTORY_API_URL` | Public origin of this API, for the provider callbacks | `FACTORY_PUBLIC_URL` |
//! | `FACTORY_SIGNIN_URL` | The site's sign-in page, where a failed provider sign-in lands with `?error=` | `{public_url}/signin` |
//! | `FACTORY_POST_LOGIN_REDIRECT` | Where a provider sign-in sends the browser when its start named no `return_to` | `/` |
//! | `FACTORY_SESSION_TTL_DAYS` | Absolute session lifetime | `30` |
//! | `FACTORY_SESSION_IDLE_DAYS` | A session unused for this long expires | `7` |
//! | `DATABASE_URL`, `FACTORY_DB_MAX_CONNECTIONS`, `FACTORY_DB_MIN_CONNECTIONS`, `FACTORY_DB_ACQUIRE_TIMEOUT_SECS`, `FACTORY_DB_IDLE_TIMEOUT_SECS`, `FACTORY_DB_MAX_LIFETIME_SECS` | Connection and pool (read by `Database::from_env`) | required, `10`, `0`, `5`, `600`, `1800` |

use std::fmt;
use std::time::Duration;

use crate::ratelimit::RateLimitConfig;

/// Deployment mode. Controls cookie `Secure` and the database role posture check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Development,
    Production,
}

impl Environment {
    pub fn secure_cookies(self) -> bool {
        self == Environment::Production
    }
}

/// A value that must never reach a log line or a debug dump.
#[derive(Clone)]
pub struct Redacted<T>(pub T);

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// Argon2id cost parameters.
#[derive(Debug, Clone, Copy)]
pub struct Argon2Params {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl Default for Argon2Params {
    /// OWASP's minimum recommendation for Argon2id: 19 MiB, 2 iterations, 1 lane.
    fn default() -> Self {
        Self {
            memory_kib: 19 * 1024,
            iterations: 2,
            parallelism: 1,
        }
    }
}

/// Discord OAuth2 settings for linking a Discord user to an account. The scope is `identify`
/// only: the server learns the Discord user id and name, nothing else.
#[derive(Debug, Clone)]
pub struct DiscordOAuthConfig {
    pub client_id: String,
    pub client_secret: Redacted<String>,
    /// Must equal a redirect registered on the Discord application.
    pub redirect_uri: String,
    pub authorize_url: String,
    pub token_url: String,
    pub api_base: String,
    /// Where the browser lands after the callback, with `?discord=linked` or
    /// `?discord=error&reason=...` appended.
    pub return_url: String,
    /// The sign-in callback, a second redirect registered on the same application. Sign-in
    /// asks for the scopes `identify` and `email`.
    pub signin_redirect_uri: String,
}

impl DiscordOAuthConfig {
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        public_url: &str,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: Redacted(client_secret.into()),
            redirect_uri: format!(
                "{}{}/account/discord/callback",
                public_url.trim_end_matches('/'),
                crate::API_PREFIX
            ),
            authorize_url: "https://discord.com/oauth2/authorize".to_owned(),
            token_url: "https://discord.com/api/oauth2/token".to_owned(),
            api_base: "https://discord.com/api".to_owned(),
            return_url: "https://hoi4factory.app/account".to_owned(),
            signin_redirect_uri: format!(
                "{}{}/auth/discord/callback",
                public_url.trim_end_matches('/'),
                crate::API_PREFIX
            ),
        }
    }
}

/// Google OAuth client settings for sign-in. The scopes are `openid email profile`.
#[derive(Debug, Clone)]
pub struct GoogleOAuthConfig {
    pub client_id: String,
    pub client_secret: Redacted<String>,
    /// Must equal an authorised redirect URI of the Google client.
    pub redirect_uri: String,
    pub authorize_url: String,
    pub token_url: String,
    pub userinfo_url: String,
}

impl GoogleOAuthConfig {
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        public_url: &str,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: Redacted(client_secret.into()),
            redirect_uri: format!(
                "{}{}/auth/google/callback",
                public_url.trim_end_matches('/'),
                crate::API_PREFIX
            ),
            authorize_url: "https://accounts.google.com/o/oauth2/v2/auth".to_owned(),
            token_url: "https://oauth2.googleapis.com/token".to_owned(),
            userinfo_url: "https://openidconnect.googleapis.com/v1/userinfo".to_owned(),
        }
    }
}

/// GitHub App user-authorization (OAuth web flow) settings.
#[derive(Debug, Clone)]
pub struct GitHubOAuthConfig {
    pub client_id: String,
    pub client_secret: Redacted<String>,
    /// Must equal a callback URL registered on the GitHub App.
    pub redirect_uri: String,
    pub authorize_url: String,
    pub token_url: String,
    pub api_base: String,
}

impl GitHubOAuthConfig {
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        public_url: &str,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: Redacted(client_secret.into()),
            redirect_uri: format!(
                "{}{}/auth/github/callback",
                public_url.trim_end_matches('/'),
                crate::API_PREFIX
            ),
            authorize_url: "https://github.com/login/oauth/authorize".to_owned(),
            token_url: "https://github.com/login/oauth/access_token".to_owned(),
            api_base: "https://api.github.com".to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AccountsConfig {
    pub environment: Environment,
    pub public_url: String,
    /// Public origin of this API (`FACTORY_API_URL`), which may sit on its own host.
    pub api_url: String,
    pub allowed_origins: Vec<String>,
    /// Link target in verification mails. The token is appended as `?token=`.
    pub verify_link_base: String,
    /// `FACTORY_VERIFY_LINK`: a URL template holding `{token}`. Replaces `verify_link_base`.
    pub verify_link_template: Option<String>,
    pub post_login_redirect: String,
    /// The site's sign-in page. A failed provider sign-in in a browser lands here with
    /// `?error=<code>`.
    pub signin_url: String,
    pub smtp_url: String,
    /// False when no mail transport is configured. Password reset then answers 503 and no
    /// verification mail is sent.
    pub mail_enabled: bool,
    /// Lowercased addresses allowed to create an account. Empty means sign-up is open.
    pub signup_allowlist: Vec<String>,
    pub mail_from: String,
    pub trust_forwarded_for: bool,
    /// Absolute lifetime of a session.
    pub session_ttl: Duration,
    /// A session unused for this long expires.
    pub session_idle_ttl: Duration,
    pub verification_ttl: Duration,
    /// Grace period between marking a project for deletion and its permanent removal.
    pub deletion_grace: Duration,
    /// Lifetime of a password reset link.
    pub reset_ttl: Duration,
    /// Link target in password reset mails. The token is appended as `?token=`.
    pub reset_link_base: String,
    /// `FACTORY_RESET_LINK`: a URL template holding `{token}`. Replaces `reset_link_base`.
    pub reset_link_template: Option<String>,
    pub argon2: Argon2Params,
    pub rate_limits: RateLimitConfig,
    pub github: Option<GitHubOAuthConfig>,
    pub discord: Option<DiscordOAuthConfig>,
    pub google: Option<GoogleOAuthConfig>,
    /// SHA-256 of the support bot's service token (`FACTORY_SUPPORT_TOKEN_SHA256`, hex). The
    /// bot's route answers only when it is set.
    pub support_token_sha256: Option<Vec<u8>>,
    /// The ChaosX bot's assistant API on this machine (`FACTORY_ASSISTANT_URL`).
    pub assistant_url: String,
    /// The bot's service token, sent to the assistant API (`FACTORY_ASSISTANT_TOKEN`). Without
    /// it the assistant routes answer 503 `assistant_unavailable`.
    pub assistant_token: Option<Redacted<String>>,
}

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

impl AccountsConfig {
    /// Defaults suitable for local development (insecure cookies, Mailpit, no GitHub).
    pub fn development() -> Self {
        let public_url = "http://localhost:8080".to_owned();
        Self {
            environment: Environment::Development,
            verify_link_base: format!("{public_url}/verify-email"),
            reset_link_base: format!("{public_url}/reset-password"),
            signin_url: format!("{public_url}/signin"),
            verify_link_template: None,
            reset_link_template: None,
            api_url: public_url.clone(),
            public_url,
            allowed_origins: Vec::new(),
            post_login_redirect: "/".to_owned(),

            smtp_url: "smtp://mailpit:1025".to_owned(),
            mail_enabled: true,
            signup_allowlist: Vec::new(),
            mail_from: "HOI4 Factory <noreply@localhost>".to_owned(),
            trust_forwarded_for: false,
            session_ttl: 30 * DAY,
            session_idle_ttl: 7 * DAY,
            verification_ttl: DAY,
            deletion_grace: 30 * DAY,
            reset_ttl: Duration::from_secs(30 * 60),
            argon2: Argon2Params::default(),
            rate_limits: RateLimitConfig::default(),
            github: None,
            discord: None,
            google: None,
            support_token_sha256: None,
            assistant_url: "http://127.0.0.1:8789/v1/assistant".to_owned(),
            assistant_token: None,
        }
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// `from_env` with an injectable lookup, for tests.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let environment = match get("FACTORY_ENV").as_deref() {
            None | Some("production") => Environment::Production,
            Some("development") => Environment::Development,
            Some(other) => {
                return Err(ConfigError::Invalid(
                    "FACTORY_ENV",
                    format!("unknown environment `{other}`"),
                ));
            }
        };
        let mut cfg = Self::development();
        cfg.environment = environment;
        match get("FACTORY_PUBLIC_URL") {
            Some(url) => cfg.public_url = url.trim_end_matches('/').to_owned(),
            None if environment == Environment::Production => {
                return Err(ConfigError::Missing("FACTORY_PUBLIC_URL"));
            }
            None => {}
        }
        if environment == Environment::Production && !cfg.public_url.starts_with("https://") {
            return Err(ConfigError::Invalid(
                "FACTORY_PUBLIC_URL",
                "must be https in production".to_owned(),
            ));
        }
        cfg.verify_link_base = format!("{}/verify-email", cfg.public_url);
        cfg.signin_url = get("FACTORY_SIGNIN_URL")
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| format!("{}/signin", cfg.public_url));
        // The provider callbacks are served by this API, which may sit on its own host.
        let api_url = get("FACTORY_API_URL")
            .map(|v| v.trim().trim_end_matches('/').to_owned())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| cfg.public_url.clone());
        cfg.api_url = api_url.clone();
        cfg.reset_link_base = format!("{}/reset-password", cfg.public_url);
        for (key, slot) in [
            ("FACTORY_VERIFY_LINK", &mut cfg.verify_link_template),
            ("FACTORY_RESET_LINK", &mut cfg.reset_link_template),
        ] {
            if let Some(v) = get(key).filter(|v| !v.trim().is_empty()) {
                if !v.contains("{token}") {
                    return Err(ConfigError::Invalid(
                        key,
                        "the template must contain {token}".to_owned(),
                    ));
                }
                *slot = Some(v.trim().to_owned());
            }
        }
        if let Some(list) = get("FACTORY_ALLOWED_ORIGINS") {
            cfg.allowed_origins = list
                .split(',')
                .map(|s| s.trim().trim_end_matches('/').to_owned())
                .filter(|s| !s.is_empty())
                .collect();
        }
        if let Some(list) = get("FACTORY_SIGNUP_ALLOWLIST") {
            cfg.signup_allowlist = list
                .split(',')
                .map(crate::text::email_key)
                .filter(|s| !s.is_empty())
                .collect();
        }
        let smtp = get("FACTORY_SMTP_URL").filter(|v| !v.trim().is_empty());
        let mail_off = matches!(
            get("FACTORY_MAIL_DISABLED").as_deref(),
            Some("true" | "1")
        );
        cfg.mail_enabled = !mail_off && (smtp.is_some() || environment == Environment::Development);
        if let Some(v) = smtp {
            cfg.smtp_url = v;
        }
        if let Some(v) = get("FACTORY_MAIL_FROM") {
            cfg.mail_from = v;
        }
        if let Some(v) = get("FACTORY_POST_LOGIN_REDIRECT") {
            cfg.post_login_redirect = v;
        }
        for (key, target) in [
            ("FACTORY_SESSION_TTL_DAYS", &mut cfg.session_ttl),
            ("FACTORY_SESSION_IDLE_DAYS", &mut cfg.session_idle_ttl),
        ] {
            if let Some(v) = get(key) {
                let days: u64 = v.trim().parse().ok().filter(|d| *d > 0).ok_or_else(|| {
                    ConfigError::Invalid(key, "expected a positive number of days".to_owned())
                })?;
                *target = Duration::from_secs(days * 24 * 60 * 60);
            }
        }
        if cfg.session_idle_ttl > cfg.session_ttl {
            cfg.session_idle_ttl = cfg.session_ttl;
        }
        cfg.trust_forwarded_for = matches!(
            get("FACTORY_TRUST_FORWARDED_FOR").as_deref(),
            Some("true" | "1")
        );
        let id = get("FACTORY_GITHUB_CLIENT_ID").filter(|s| !s.is_empty());
        let secret = get("FACTORY_GITHUB_CLIENT_SECRET").filter(|s| !s.is_empty());
        match (id, secret) {
            (Some(id), Some(secret)) => {
                let mut gh = GitHubOAuthConfig::new(id, secret, &api_url);
                if let Some(v) = get("FACTORY_GITHUB_REDIRECT_URI").filter(|v| !v.is_empty()) {
                    gh.redirect_uri = v;
                }
                if let Some(v) = get("FACTORY_GITHUB_API_BASE") {
                    gh.api_base = v;
                }
                if let Some(v) = get("FACTORY_GITHUB_AUTHORIZE_URL") {
                    gh.authorize_url = v;
                }
                if let Some(v) = get("FACTORY_GITHUB_TOKEN_URL") {
                    gh.token_url = v;
                }
                cfg.github = Some(gh);
            }
            (None, None) => {}
            _ => {
                return Err(ConfigError::Invalid(
                    "FACTORY_GITHUB_CLIENT_ID",
                    "client id and client secret must be set together".to_owned(),
                ));
            }
        }
        let id = get("FACTORY_DISCORD_CLIENT_ID").filter(|s| !s.is_empty());
        let secret = get("FACTORY_DISCORD_CLIENT_SECRET").filter(|s| !s.is_empty());
        match (id, secret) {
            (Some(id), Some(secret)) => {
                let mut dc = DiscordOAuthConfig::new(id, secret, &cfg.public_url);
                dc.signin_redirect_uri =
                    format!("{api_url}{}/auth/discord/callback", crate::API_PREFIX);
                for (key, target) in [
                    (
                        "FACTORY_DISCORD_SIGNIN_REDIRECT_URI",
                        &mut dc.signin_redirect_uri,
                    ),
                    ("FACTORY_DISCORD_REDIRECT_URI", &mut dc.redirect_uri),
                    ("FACTORY_DISCORD_RETURN_URL", &mut dc.return_url),
                    ("FACTORY_DISCORD_AUTHORIZE_URL", &mut dc.authorize_url),
                    ("FACTORY_DISCORD_TOKEN_URL", &mut dc.token_url),
                    ("FACTORY_DISCORD_API_BASE", &mut dc.api_base),
                ] {
                    if let Some(v) = get(key).filter(|v| !v.is_empty()) {
                        *target = v;
                    }
                }
                cfg.discord = Some(dc);
            }
            (None, None) => {}
            _ => {
                return Err(ConfigError::Invalid(
                    "FACTORY_DISCORD_CLIENT_ID",
                    "client id and client secret must be set together".to_owned(),
                ));
            }
        }
        let id = get("FACTORY_GOOGLE_CLIENT_ID").filter(|s| !s.is_empty());
        let secret = get("FACTORY_GOOGLE_CLIENT_SECRET").filter(|s| !s.is_empty());
        match (id, secret) {
            (Some(id), Some(secret)) => {
                let mut google = GoogleOAuthConfig::new(id, secret, &api_url);
                for (key, target) in [
                    ("FACTORY_GOOGLE_REDIRECT_URI", &mut google.redirect_uri),
                    ("FACTORY_GOOGLE_AUTHORIZE_URL", &mut google.authorize_url),
                    ("FACTORY_GOOGLE_TOKEN_URL", &mut google.token_url),
                    ("FACTORY_GOOGLE_USERINFO_URL", &mut google.userinfo_url),
                ] {
                    if let Some(v) = get(key).filter(|v| !v.is_empty()) {
                        *target = v;
                    }
                }
                cfg.google = Some(google);
            }
            (None, None) => {}
            _ => {
                return Err(ConfigError::Invalid(
                    "FACTORY_GOOGLE_CLIENT_ID",
                    "client id and client secret must be set together".to_owned(),
                ));
            }
        }
        if let Some(v) = get("FACTORY_ASSISTANT_URL").filter(|v| !v.trim().is_empty()) {
            cfg.assistant_url = v.trim().to_owned();
        }
        cfg.assistant_token = get("FACTORY_ASSISTANT_TOKEN")
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .map(Redacted);
        if let Some(v) = get("FACTORY_SUPPORT_TOKEN_SHA256").filter(|v| !v.trim().is_empty()) {
            cfg.support_token_sha256 = Some(parse_sha256_hex(v.trim()).ok_or_else(|| {
                ConfigError::Invalid(
                    "FACTORY_SUPPORT_TOKEN_SHA256",
                    "expected 64 hexadecimal characters".to_owned(),
                )
            })?);
        }
        Ok(cfg)
    }

    /// The link in a verification mail for `token`.
    pub fn verify_link(&self, token: &str) -> String {
        link_for(self.verify_link_template.as_deref(), &self.verify_link_base, token)
    }

    /// The link in a password reset mail for `token`.
    pub fn reset_link(&self, token: &str) -> String {
        link_for(self.reset_link_template.as_deref(), &self.reset_link_base, token)
    }

    /// Whether `email` may create an account: always when no allowlist is set.
    pub fn signup_allowed(&self, email: &str) -> bool {
        self.signup_allowlist.is_empty()
            || self
                .signup_allowlist
                .contains(&crate::text::email_key(email))
    }

    /// Origins accepted on state-changing requests.
    pub(crate) fn accepted_origins(&self) -> Vec<String> {
        let mut origins = vec![origin_of(&self.public_url)];
        origins.extend(self.allowed_origins.iter().map(|o| origin_of(o)));
        origins
    }
}

fn link_for(template: Option<&str>, base: &str, token: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(token.as_bytes()).collect();
    match template {
        Some(t) => t.replace("{token}", &encoded),
        None => format!("{base}?token={encoded}"),
    }
}

/// `scheme://host[:port]` of a URL, lowercased, without a trailing slash. The Setup desktop
/// origin `tauri://localhost` has an opaque origin to the URL parser, so it is written out as
/// `scheme://host`. `null` is never produced from a parsed URL.
pub fn origin_of(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(u) if u.origin().is_tuple() => u.origin().ascii_serialization(),
        Ok(u) if u.scheme() == "tauri" && u.host_str() == Some("localhost") => {
            "tauri://localhost".to_owned()
        }
        Ok(_) => "null".to_owned(),
        Err(_) => url.trim_end_matches('/').to_ascii_lowercase(),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
    #[error("invalid {0}: {1}")]
    Invalid(&'static str, String),
}

/// 64 hexadecimal characters as 32 bytes.
fn parse_sha256_hex(v: &str) -> Option<Vec<u8>> {
    if v.len() != 64 || !v.is_ascii() {
        return None;
    }
    (0..32)
        .map(|i| u8::from_str_radix(&v[2 * i..2 * i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn production_is_the_default_and_requires_https_public_url() {
        assert!(matches!(
            AccountsConfig::from_lookup(lookup(&[])),
            Err(ConfigError::Missing("FACTORY_PUBLIC_URL"))
        ));
        assert!(
            AccountsConfig::from_lookup(lookup(&[("FACTORY_PUBLIC_URL", "http://example.org")]))
                .is_err()
        );
        let cfg =
            AccountsConfig::from_lookup(lookup(&[("FACTORY_PUBLIC_URL", "https://example.org/")]))
                .unwrap();
        assert_eq!(cfg.environment, Environment::Production);
        assert!(cfg.environment.secure_cookies());
        assert_eq!(cfg.verify_link_base, "https://example.org/verify-email");
    }

    #[test]
    fn development_uses_mailpit_and_insecure_cookies() {
        let cfg = AccountsConfig::from_lookup(lookup(&[("FACTORY_ENV", "development")])).unwrap();
        assert!(!cfg.environment.secure_cookies());
        assert_eq!(cfg.smtp_url, "smtp://mailpit:1025");
        assert!(cfg.github.is_none());
    }

    #[test]
    fn discord_and_the_support_token_are_read_from_the_environment() {
        let env = |k: &str| match k {
            "FACTORY_ENV" => Some("development".to_owned()),
            "FACTORY_DISCORD_CLIENT_ID" => Some("1234".to_owned()),
            "FACTORY_DISCORD_CLIENT_SECRET" => Some("discord-secret-value".to_owned()),
            "FACTORY_DISCORD_REDIRECT_URI" => {
                Some("https://api.example.test/api/v1/account/discord/callback".to_owned())
            }
            "FACTORY_SUPPORT_TOKEN_SHA256" => Some("ab".repeat(32)),
            _ => None,
        };
        let cfg = AccountsConfig::from_lookup(env).unwrap();
        let dc = cfg.discord.as_ref().unwrap();
        assert_eq!(
            dc.redirect_uri,
            "https://api.example.test/api/v1/account/discord/callback"
        );
        assert!(!format!("{cfg:?}").contains("discord-secret-value"));
        assert_eq!(cfg.support_token_sha256, Some(vec![0xab; 32]));
        let dev = |k: &str, key: &str, v: &str| match k {
            "FACTORY_ENV" => Some("development".to_owned()),
            _ if k == key => Some(v.to_owned()),
            _ => None,
        };
        let half = |k: &str| dev(k, "FACTORY_DISCORD_CLIENT_ID", "1");
        assert!(matches!(
            AccountsConfig::from_lookup(half),
            Err(ConfigError::Invalid("FACTORY_DISCORD_CLIENT_ID", _))
        ));
        let bad = |k: &str| dev(k, "FACTORY_SUPPORT_TOKEN_SHA256", "xyz");
        assert!(matches!(
            AccountsConfig::from_lookup(bad),
            Err(ConfigError::Invalid("FACTORY_SUPPORT_TOKEN_SHA256", _))
        ));
    }

    #[test]
    fn github_needs_both_halves_and_never_prints_the_secret() {
        let both = lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_GITHUB_CLIENT_ID", "Iv1.abc"),
            ("FACTORY_GITHUB_CLIENT_SECRET", "super-secret-value"),
        ]);
        let cfg = AccountsConfig::from_lookup(both).unwrap();
        let gh = cfg.github.as_ref().unwrap();
        assert_eq!(
            gh.redirect_uri,
            "http://localhost:8080/api/v1/auth/github/callback"
        );
        assert!(!format!("{cfg:?}").contains("super-secret-value"));
        let half = lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_GITHUB_CLIENT_ID", "Iv1.abc"),
        ]);
        assert!(AccountsConfig::from_lookup(half).is_err());
    }

    #[test]
    fn google_and_the_provider_callbacks_follow_the_api_url() {
        let secret = ["goo", "gle-", "secret-", "value"].concat();
        let cfg = AccountsConfig::from_lookup(lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_PUBLIC_URL", "https://site.example"),
            ("FACTORY_API_URL", "https://api.site.example/"),
            ("FACTORY_GOOGLE_CLIENT_ID", "1-abc.apps.example"),
            ("FACTORY_GOOGLE_CLIENT_SECRET", &secret),
            ("FACTORY_GITHUB_CLIENT_ID", "Iv1.abc"),
            ("FACTORY_GITHUB_CLIENT_SECRET", "gh-value"),
            ("FACTORY_DISCORD_CLIENT_ID", "1234"),
            ("FACTORY_DISCORD_CLIENT_SECRET", "dc-value"),
        ]))
        .unwrap();
        let google = cfg.google.as_ref().unwrap();
        assert_eq!(
            google.redirect_uri,
            "https://api.site.example/api/v1/auth/google/callback"
        );
        assert_eq!(
            cfg.github.as_ref().unwrap().redirect_uri,
            "https://api.site.example/api/v1/auth/github/callback"
        );
        let dc = cfg.discord.as_ref().unwrap();
        assert_eq!(
            dc.signin_redirect_uri,
            "https://api.site.example/api/v1/auth/discord/callback"
        );
        assert_eq!(cfg.signin_url, "https://site.example/signin");
        assert!(!format!("{cfg:?}").contains(&secret));
        let half = lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_GOOGLE_CLIENT_ID", "1-abc.apps.example"),
        ]);
        assert!(matches!(
            AccountsConfig::from_lookup(half),
            Err(ConfigError::Invalid("FACTORY_GOOGLE_CLIENT_ID", _))
        ));
    }

    #[test]
    fn session_lifetimes_are_configurable() {
        let cfg = AccountsConfig::from_lookup(lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_SESSION_TTL_DAYS", "14"),
            ("FACTORY_SESSION_IDLE_DAYS", "3"),
        ]))
        .unwrap();
        assert_eq!(cfg.session_ttl.as_secs(), 14 * 86_400);
        assert_eq!(cfg.session_idle_ttl.as_secs(), 3 * 86_400);
        assert!(
            AccountsConfig::from_lookup(lookup(&[
                ("FACTORY_ENV", "development"),
                ("FACTORY_SESSION_TTL_DAYS", "0")
            ]))
            .is_err()
        );
        // Idle can never exceed the absolute lifetime.
        let cfg = AccountsConfig::from_lookup(lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_SESSION_TTL_DAYS", "2"),
        ]))
        .unwrap();
        assert_eq!(cfg.session_idle_ttl, cfg.session_ttl);
    }

    #[test]
    fn mail_is_off_in_production_without_smtp_or_when_disabled() {
        let prod = [("FACTORY_PUBLIC_URL", "https://example.org")];
        assert!(!AccountsConfig::from_lookup(lookup(&prod)).unwrap().mail_enabled);
        let smtp = [prod[0], ("FACTORY_SMTP_URL", "smtps://u:p@mail.example:465")];
        assert!(AccountsConfig::from_lookup(lookup(&smtp)).unwrap().mail_enabled);
        let off = [smtp[0], smtp[1], ("FACTORY_MAIL_DISABLED", "true")];
        assert!(!AccountsConfig::from_lookup(lookup(&off)).unwrap().mail_enabled);
        // Development keeps Mailpit unless switched off.
        let dev = [("FACTORY_ENV", "development")];
        assert!(AccountsConfig::from_lookup(lookup(&dev)).unwrap().mail_enabled);
        let dev_off = [dev[0], ("FACTORY_MAIL_DISABLED", "1")];
        assert!(!AccountsConfig::from_lookup(lookup(&dev_off)).unwrap().mail_enabled);
    }

    #[test]
    fn the_signup_allowlist_is_normalised_and_empty_means_open() {
        let open = AccountsConfig::from_lookup(lookup(&[("FACTORY_ENV", "development")])).unwrap();
        assert!(open.signup_allowed("anyone@example.org"));
        let closed = AccountsConfig::from_lookup(lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_SIGNUP_ALLOWLIST", " A@Example.org, ,b@example.org "),
        ]))
        .unwrap();
        assert_eq!(closed.signup_allowlist, ["a@example.org", "b@example.org"]);
        assert!(closed.signup_allowed("A@EXAMPLE.org") && !closed.signup_allowed("c@example.org"));
    }

    #[test]
    fn link_templates_need_a_token_placeholder() {
        let bad = AccountsConfig::from_lookup(lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_RESET_LINK", "https://x.example/reset"),
        ]));
        assert!(bad.is_err());
        let cfg = AccountsConfig::from_lookup(lookup(&[
            ("FACTORY_ENV", "development"),
            ("FACTORY_VERIFY_LINK", "https://x.example/s/?verify_token={token}"),
        ]))
        .unwrap();
        assert_eq!(cfg.verify_link("a b/c"), "https://x.example/s/?verify_token=a+b%2Fc");
        assert_eq!(cfg.reset_link("t1"), "http://localhost:8080/reset-password?token=t1");
    }

    #[test]
    fn origin_normalisation() {
        assert_eq!(origin_of("https://Example.org/path"), "https://example.org");
        assert_eq!(origin_of("http://localhost:5173/"), "http://localhost:5173");
    }
}
