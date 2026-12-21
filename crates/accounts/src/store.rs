//! Queries on the account-level tables: accounts, sessions, verification and reset tokens.
//!
//! These tables are not tenant data (they are what identifies the tenant), so they sit outside
//! row-level security. They are reachable only from this crate.

use chrono::{DateTime, Utc};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::ApiError;
use crate::ids::{AccountId, SessionId};
use crate::model::Account;
use crate::social::{Attach, Identity, Provider};

/// Everything about an account row, including the password hash. Never serialised.
#[derive(Clone)]
pub(crate) struct AccountRow {
    pub id: AccountId,
    pub email: String,
    pub email_verified_at: Option<DateTime<Utc>>,
    pub password_hash: Option<String>,
    pub github_user_id: Option<i64>,
    pub google_sub: Option<String>,
    pub display_name: String,
    pub picture_version: Option<i64>,
    pub discord_user_id: Option<String>,
    pub discord_username: Option<String>,
    pub discord_linked_at: Option<DateTime<Utc>>,
    pub support_sharing: bool,
    /// The linked Discord user may sign in: it was attached through a browser-bound flow
    /// (provider sign-in or `link=1`), not the older link route.
    pub discord_signin: bool,
    pub created_at: DateTime<Utc>,
    pub disabled_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl AccountRow {
    pub fn view(&self) -> Account {
        Account {
            id: self.id,
            email: self.email.clone(),
            email_verified: self.email_verified_at.is_some(),
            display_name: self.display_name.clone(),
            picture_version: self.picture_version,
            discord: match (&self.discord_user_id, self.discord_linked_at) {
                (Some(user_id), Some(linked_at)) => Some(crate::model::DiscordLink {
                    user_id: user_id.clone(),
                    username: self.discord_username.clone().unwrap_or_default(),
                    linked_at,
                }),
                _ => None,
            },
            support_sharing: self.support_sharing,
            github_linked: self.github_user_id.is_some(),
            google_linked: self.google_sub.is_some(),
            has_password: self.password_hash.is_some(),
            created_at: self.created_at,
        }
    }

    /// Neither disabled nor soft deleted.
    pub fn is_active(&self) -> bool {
        self.disabled_at.is_none() && self.deleted_at.is_none()
    }
}

/// Column list for queries over `accounts a`.
const ACCOUNT_COLUMNS: &str = "a.id, a.email, a.email_verified_at, a.password_hash, a.github_user_id, \
     a.display_name, a.picture_version, a.discord_user_id, a.discord_username, a.discord_linked_at, \
     a.support_sharing, a.discord_signin, a.google_sub, a.created_at, a.disabled_at, a.deleted_at";

fn map_account(row: &PgRow) -> Result<AccountRow, sqlx::Error> {
    Ok(AccountRow {
        id: AccountId(row.try_get::<Uuid, _>("id")?),
        email: row.try_get("email")?,
        email_verified_at: row.try_get("email_verified_at")?,
        password_hash: row.try_get("password_hash")?,
        github_user_id: row.try_get("github_user_id")?,
        google_sub: row.try_get("google_sub")?,
        display_name: row.try_get("display_name")?,
        picture_version: row.try_get("picture_version")?,
        discord_user_id: row.try_get("discord_user_id")?,
        discord_username: row.try_get("discord_username")?,
        discord_linked_at: row.try_get("discord_linked_at")?,
        support_sharing: row.try_get("support_sharing")?,
        discord_signin: row.try_get("discord_signin")?,
        created_at: row.try_get("created_at")?,
        disabled_at: row.try_get("disabled_at")?,
        deleted_at: row.try_get("deleted_at")?,
    })
}

/// What the account's own session list shows. Never the token.
pub(crate) struct SessionMeta {
    pub id: SessionId,
    pub created_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub user_agent: Option<String>,
}

/// A live session joined with its (active) account.
pub(crate) struct SessionRow {
    pub session_id: SessionId,
    pub last_seen_at: DateTime<Utc>,
    pub account: AccountRow,
}

fn unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

#[derive(Clone)]
pub(crate) struct Store {
    pool: PgPool,
}

impl Store {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // ----- accounts -------------------------------------------------------------------------

    pub async fn insert_password_account(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
        now: DateTime<Utc>,
    ) -> Result<AccountRow, ApiError> {
        let id = AccountId::new();
        let result = sqlx::query(&format!(
            "INSERT INTO accounts AS a (id, email, password_hash, display_name, created_at)
             VALUES ($1, $2, $3, $4, $5) RETURNING {ACCOUNT_COLUMNS}"
        ))
        .bind(id.0)
        .bind(email)
        .bind(password_hash)
        .bind(display_name)
        .bind(now)
        .fetch_one(&self.pool)
        .await;
        match result {
            Ok(row) => Ok(map_account(&row)?),
            Err(e) if unique_violation(&e) => Err(ApiError::conflict(
                "email_taken",
                "An account with this email address already exists.",
            )),
            Err(e) => Err(e.into()),
        }
    }

    /// An account made by a provider sign-in. The provider verified the address, so the row is
    /// created verified. A Discord sign-in also writes the Discord link.
    pub async fn insert_identity_account(
        &self,
        identity: &Identity,
        email: &str,
        display_name: &str,
        now: DateTime<Utc>,
    ) -> Result<AccountRow, ApiError> {
        let id = AccountId::new();
        let insert = match identity.provider {
            Provider::GitHub => {
                "INSERT INTO accounts AS a (id, email, email_verified_at, display_name, created_at, github_user_id)
                 VALUES ($1, $2, $3, $4, $3, $5::bigint)"
            }
            Provider::Google => {
                "INSERT INTO accounts AS a (id, email, email_verified_at, display_name, created_at, google_sub)
                 VALUES ($1, $2, $3, $4, $3, $5)"
            }
            Provider::Discord => {
                "INSERT INTO accounts AS a (id, email, email_verified_at, display_name, created_at,
                     discord_user_id, discord_username, discord_linked_at, discord_signin)
                 VALUES ($1, $2, $3, $4, $3, $5, $6, $3, true)"
            }
        };
        let sql = format!("{insert} RETURNING {ACCOUNT_COLUMNS}");
        let mut query = sqlx::query(&sql)
            .bind(id.0)
            .bind(email)
            .bind(now)
            .bind(display_name)
            .bind(&identity.subject);
        if identity.provider == Provider::Discord {
            query = query.bind(identity.username.as_deref().unwrap_or_default());
        }
        match query.fetch_one(&self.pool).await {
            Ok(row) => Ok(map_account(&row)?),
            Err(e) if unique_violation(&e) => Err(ApiError::conflict(
                "account_exists",
                format!(
                    "An account for this {} user or email address already exists.",
                    identity.provider.label()
                ),
            )),
            Err(e) => Err(e.into()),
        }
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<AccountRow>, ApiError> {
        let row = sqlx::query(&format!(
            "SELECT {ACCOUNT_COLUMNS} FROM accounts a WHERE lower(a.email) = lower($1)"
        ))
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.as_ref().map(map_account).transpose()?)
    }

    /// The account a provider identity is attached to.
    pub async fn find_by_identity(
        &self,
        provider: Provider,
        subject: &str,
    ) -> Result<Option<AccountRow>, ApiError> {
        let condition = match provider {
            Provider::GitHub => "a.github_user_id = $1::bigint",
            Provider::Google => "a.google_sub = $1",
            Provider::Discord => "a.discord_user_id = $1",
        };
        let row = sqlx::query(&format!(
            "SELECT {ACCOUNT_COLUMNS} FROM accounts a WHERE {condition}"
        ))
        .bind(subject)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.as_ref().map(map_account).transpose()?)
    }

    pub async fn find_by_id(&self, id: AccountId) -> Result<Option<AccountRow>, ApiError> {
        let row = sqlx::query(&format!(
            "SELECT {ACCOUNT_COLUMNS} FROM accounts a WHERE a.id = $1"
        ))
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.as_ref().map(map_account).transpose()?)
    }

    pub async fn mark_verified(&self, id: AccountId, now: DateTime<Utc>) -> Result<(), ApiError> {
        sqlx::query(
            "UPDATE accounts SET email_verified_at = COALESCE(email_verified_at, $2) WHERE id = $1",
        )
        .bind(id.0)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Attaches a provider identity to an existing account. A Discord identity is the Discord
    /// link, and a different Discord user than before turns support sharing off. Returns false
    /// when the account already holds a different identity of the same provider, which is never
    /// replaced (checked here, so two callbacks at once cannot race past the caller's check).
    ///
    /// [`Attach::Link`] leaves the address as it is: the provider proved nothing about it.
    /// [`Attach::VerifiedEmail`] marks it verified, because the provider verified the same
    /// address. [`Attach::TakeOver`] does that for an account that never proved the address:
    /// the password and every other provider identity are removed and every session and mail
    /// token ended, so whoever registered the address before its real owner signed in loses
    /// every way in.
    pub async fn attach_identity(
        &self,
        id: AccountId,
        identity: &Identity,
        now: DateTime<Utc>,
        attach: Attach,
    ) -> Result<bool, ApiError> {
        let (set_identity, free) = match identity.provider {
            Provider::GitHub => (
                "github_user_id = $2::bigint",
                "(github_user_id IS NULL OR github_user_id = $2::bigint)",
            ),
            Provider::Google => ("google_sub = $2", "(google_sub IS NULL OR google_sub = $2)"),
            Provider::Discord => (
                "support_sharing = CASE WHEN discord_user_id = $2 THEN support_sharing ELSE false END,
                 assistant_context = CASE WHEN discord_user_id = $2 THEN assistant_context ELSE NULL END,
                 assistant_context_at = CASE WHEN discord_user_id = $2 THEN assistant_context_at ELSE NULL END,
                 discord_user_id = $2, discord_username = $4, discord_linked_at = $3, discord_signin = true",
                "(discord_user_id IS NULL OR discord_user_id = $2)",
            ),
        };
        let set_email = match attach {
            Attach::Link => "",
            Attach::VerifiedEmail => ", email_verified_at = COALESCE(email_verified_at, $3)",
            Attach::TakeOver => ", email_verified_at = $3, password_hash = NULL",
        };
        let clear_others = match (attach, identity.provider) {
            (Attach::TakeOver, Provider::GitHub) => {
                ", google_sub = NULL, discord_user_id = NULL, discord_username = NULL,
                 discord_linked_at = NULL, support_sharing = false, discord_signin = false,
                 assistant_context = NULL, assistant_context_at = NULL"
            }
            (Attach::TakeOver, Provider::Google) => {
                ", github_user_id = NULL, discord_user_id = NULL, discord_username = NULL,
                 discord_linked_at = NULL, support_sharing = false, discord_signin = false,
                 assistant_context = NULL, assistant_context_at = NULL"
            }
            (Attach::TakeOver, Provider::Discord) => ", github_user_id = NULL, google_sub = NULL",
            _ => "",
        };
        let sql = format!(
            "UPDATE accounts SET {set_identity}{set_email}{clear_others}
             WHERE id = $1 AND {free} AND $3::timestamptz IS NOT NULL"
        );
        let mut tx = self.pool.begin().await?;
        let mut query = sqlx::query(&sql)
            .bind(id.0)
            .bind(&identity.subject)
            .bind(now);
        if identity.provider == Provider::Discord {
            query = query.bind(identity.username.as_deref().unwrap_or_default());
        }
        let updated = match query.execute(&mut *tx).await {
            Ok(done) => done.rows_affected() == 1,
            Err(e) if unique_violation(&e) => {
                return Err(identity.provider.already_linked());
            }
            Err(e) => return Err(e.into()),
        };
        if !updated {
            return Ok(false);
        }
        if attach == Attach::TakeOver {
            for table in [
                "sessions",
                "email_verification_tokens",
                "password_reset_tokens",
            ] {
                sqlx::query(&format!("DELETE FROM {table} WHERE account_id = $1"))
                    .bind(id.0)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        tx.commit().await?;
        Ok(true)
    }

    /// Lets the linked Discord user sign in, once a browser-bound flow proved the link.
    pub async fn allow_discord_signin(
        &self,
        id: AccountId,
        discord_user_id: &str,
    ) -> Result<(), ApiError> {
        sqlx::query(
            "UPDATE accounts SET discord_signin = true WHERE id = $1 AND discord_user_id = $2",
        )
        .bind(id.0)
        .bind(discord_user_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ----- sessions -------------------------------------------------------------------------

    pub async fn insert_session(
        &self,
        account: AccountId,
        token_hash: &[u8],
        now: DateTime<Utc>,
        expires_at: DateTime<Utc>,
        user_agent: Option<&str>,
    ) -> Result<SessionId, ApiError> {
        let id = SessionId::new();
        sqlx::query(
            "INSERT INTO sessions (id, account_id, token_hash, created_at, expires_at, last_seen_at, user_agent)
             VALUES ($1, $2, $3, $4, $5, $4, $6)",
        )
        .bind(id.0)
        .bind(account.0)
        .bind(token_hash)
        .bind(now)
        .bind(expires_at)
        .bind(user_agent.map(|ua| ua.chars().take(256).collect::<String>()))
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    /// The session behind `token_hash`, if it has neither expired nor idled out and its account
    /// is active.
    pub async fn find_live_session(
        &self,
        token_hash: &[u8],
        now: DateTime<Utc>,
        idle_cutoff: DateTime<Utc>,
    ) -> Result<Option<SessionRow>, ApiError> {
        let row = sqlx::query(&format!(
            "SELECT s.id AS session_id, s.last_seen_at, {ACCOUNT_COLUMNS}
             FROM sessions s JOIN accounts a ON a.id = s.account_id
             WHERE s.token_hash = $1 AND s.expires_at > $2 AND s.last_seen_at > $3
               AND a.disabled_at IS NULL AND a.deleted_at IS NULL"
        ))
        .bind(token_hash)
        .bind(now)
        .bind(idle_cutoff)
        .fetch_optional(&self.pool)
        .await?;
        let Some(row) = row else { return Ok(None) };
        Ok(Some(SessionRow {
            session_id: SessionId(row.try_get::<Uuid, _>("session_id")?),
            last_seen_at: row.try_get("last_seen_at")?,
            account: map_account(&row)?,
        }))
    }

    pub async fn touch_session(&self, id: SessionId, now: DateTime<Utc>) -> Result<(), ApiError> {
        sqlx::query("UPDATE sessions SET last_seen_at = $2 WHERE id = $1")
            .bind(id.0)
            .bind(now)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn delete_session(&self, token_hash: &[u8]) -> Result<(), ApiError> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(token_hash)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Ends every session of the account. Returns how many were ended.
    pub async fn delete_sessions(&self, account: AccountId) -> Result<u64, ApiError> {
        let done = sqlx::query("DELETE FROM sessions WHERE account_id = $1")
            .bind(account.0)
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected())
    }

    /// Removes expired sessions and spent or expired tokens.
    pub async fn purge_expired(
        &self,
        now: DateTime<Utc>,
        idle_cutoff: DateTime<Utc>,
    ) -> Result<u64, ApiError> {
        let mut removed = 0;
        removed += sqlx::query("DELETE FROM sessions WHERE expires_at <= $1 OR last_seen_at <= $2")
            .bind(now)
            .bind(idle_cutoff)
            .execute(&self.pool)
            .await?
            .rows_affected();
        for table in ["email_verification_tokens", "password_reset_tokens"] {
            removed += sqlx::query(&format!(
                "DELETE FROM {table} WHERE expires_at <= $1 OR consumed_at IS NOT NULL"
            ))
            .bind(now)
            .execute(&self.pool)
            .await?
            .rows_affected();
        }
        for table in ["oauth_signin_states", "oauth_handoffs"] {
            removed += sqlx::query(&format!("DELETE FROM {table} WHERE expires_at <= $1"))
                .bind(now)
                .execute(&self.pool)
                .await?
                .rows_affected();
        }
        Ok(removed)
    }

    // ----- email verification ---------------------------------------------------------------

    /// Replaces any outstanding verification token of the account with a new one.
    pub async fn replace_verification_token(
        &self,
        account: AccountId,
        email: &str,
        token_hash: &[u8],
        now: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<(), ApiError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "DELETE FROM email_verification_tokens WHERE account_id = $1 AND consumed_at IS NULL",
        )
        .bind(account.0)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO email_verification_tokens (id, account_id, email, token_hash, created_at, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::new_v4())
        .bind(account.0)
        .bind(email)
        .bind(token_hash)
        .bind(now)
        .bind(expires_at)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Single-use: marks the token consumed and returns its account and address, or `None` when
    /// it is unknown, expired or already used.
    pub async fn consume_verification_token(
        &self,
        token_hash: &[u8],
        now: DateTime<Utc>,
    ) -> Result<Option<(AccountId, String)>, ApiError> {
        let row = sqlx::query(
            "UPDATE email_verification_tokens SET consumed_at = $2
             WHERE token_hash = $1 AND consumed_at IS NULL AND expires_at > $2
             RETURNING account_id, email",
        )
        .bind(token_hash)
        .bind(now)
        .fetch_optional(&self.pool)
        .await?;
        let Some(row) = row else { return Ok(None) };
        Ok(Some((
            AccountId(row.try_get::<Uuid, _>("account_id")?),
            row.try_get("email")?,
        )))
    }

    // ----- password reset and change --------------------------------------------------------

    /// Stores a new reset token, which invalidates every earlier unused one.
    pub async fn replace_reset_token(
        &self,
        account: AccountId,
        token_hash: &[u8],
        now: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<(), ApiError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "DELETE FROM password_reset_tokens WHERE account_id = $1 AND consumed_at IS NULL",
        )
        .bind(account.0)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO password_reset_tokens (id, account_id, token_hash, created_at, expires_at)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::new_v4())
        .bind(account.0)
        .bind(token_hash)
        .bind(now)
        .bind(expires_at)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Redeems a reset token in one transaction: marks it used, sets the new password hash,
    /// marks the address verified (the link proved control of the mailbox), drops every other
    /// reset token and ends every session. Returns the account's id and address, or `None` when
    /// the token is unknown, expired, used, or its account is disabled.
    pub async fn apply_password_reset(
        &self,
        token_hash: &[u8],
        new_password_hash: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<(AccountId, String)>, ApiError> {
        let mut tx = self.pool.begin().await?;
        let consumed = sqlx::query(
            "UPDATE password_reset_tokens SET consumed_at = $2
             WHERE token_hash = $1 AND consumed_at IS NULL AND expires_at > $2
             RETURNING account_id",
        )
        .bind(token_hash)
        .bind(now)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(consumed) = consumed else {
            return Ok(None);
        };
        let account = AccountId(consumed.try_get::<Uuid, _>("account_id")?);
        let updated = sqlx::query(
            // An address proved here for the first time also removes every provider identity:
            // whoever registered it before its owner may have linked their own.
            "UPDATE accounts SET password_hash = $2,
                 github_user_id = CASE WHEN email_verified_at IS NULL THEN NULL ELSE github_user_id END,
                 google_sub = CASE WHEN email_verified_at IS NULL THEN NULL ELSE google_sub END,
                 discord_user_id = CASE WHEN email_verified_at IS NULL THEN NULL ELSE discord_user_id END,
                 discord_username = CASE WHEN email_verified_at IS NULL THEN NULL ELSE discord_username END,
                 discord_linked_at = CASE WHEN email_verified_at IS NULL THEN NULL ELSE discord_linked_at END,
                 support_sharing = CASE WHEN email_verified_at IS NULL THEN false ELSE support_sharing END,
                 discord_signin = CASE WHEN email_verified_at IS NULL THEN false ELSE discord_signin END,
                 assistant_context = CASE WHEN email_verified_at IS NULL THEN NULL ELSE assistant_context END,
                 assistant_context_at = CASE WHEN email_verified_at IS NULL THEN NULL ELSE assistant_context_at END,
                 email_verified_at = COALESCE(email_verified_at, $3)
             WHERE id = $1 AND disabled_at IS NULL AND deleted_at IS NULL
             RETURNING email",
        )
        .bind(account.0)
        .bind(new_password_hash)
        .bind(now)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(updated) = updated else {
            return Ok(None);
        };
        sqlx::query("DELETE FROM password_reset_tokens WHERE account_id = $1")
            .bind(account.0)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM sessions WHERE account_id = $1")
            .bind(account.0)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(Some((account, updated.try_get("email")?)))
    }

    // ----- account management ---------------------------------------------------------------

    /// Live sessions of the account, newest first.
    pub async fn list_sessions(
        &self,
        account: AccountId,
        now: DateTime<Utc>,
    ) -> Result<Vec<SessionMeta>, ApiError> {
        let rows = sqlx::query(
            "SELECT id, created_at, last_seen_at, user_agent FROM sessions
             WHERE account_id = $1 AND expires_at > $2 ORDER BY created_at DESC, id",
        )
        .bind(account.0)
        .bind(now)
        .fetch_all(&self.pool)
        .await?;
        rows.iter()
            .map(|row| {
                Ok(SessionMeta {
                    id: SessionId(row.try_get::<Uuid, _>("id")?),
                    created_at: row.try_get("created_at")?,
                    last_seen_at: row.try_get("last_seen_at")?,
                    user_agent: row.try_get("user_agent")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()
            .map_err(Into::into)
    }

    /// Ends one session of `account`. False when it is not one of the account's.
    pub async fn delete_session_by_id(
        &self,
        account: AccountId,
        session: SessionId,
    ) -> Result<bool, ApiError> {
        let done = sqlx::query("DELETE FROM sessions WHERE id = $1 AND account_id = $2")
            .bind(session.0)
            .bind(account.0)
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected() > 0)
    }

    /// Sets the display name when it is `Some`.
    pub async fn update_profile(
        &self,
        account: AccountId,
        display_name: Option<&str>,
    ) -> Result<Option<AccountRow>, ApiError> {
        let row = sqlx::query(&format!(
            "UPDATE accounts AS a SET display_name = COALESCE($2, a.display_name)
             WHERE a.id = $1 AND a.deleted_at IS NULL AND a.disabled_at IS NULL
             RETURNING {ACCOUNT_COLUMNS}"
        ))
        .bind(account.0)
        .bind(display_name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.as_ref().map(map_account).transpose()?)
    }

    /// Sets a new password hash and ends every session except `keep`, in one transaction.
    pub async fn change_password(
        &self,
        account: AccountId,
        new_hash: &str,
        keep: SessionId,
    ) -> Result<u64, ApiError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE accounts SET password_hash = $2 WHERE id = $1")
            .bind(account.0)
            .bind(new_hash)
            .execute(&mut *tx)
            .await?;
        let ended = sqlx::query("DELETE FROM sessions WHERE account_id = $1 AND id <> $2")
            .bind(account.0)
            .bind(keep.0)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        sqlx::query("DELETE FROM password_reset_tokens WHERE account_id = $1")
            .bind(account.0)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(ended)
    }
}
