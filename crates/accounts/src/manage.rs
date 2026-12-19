//! Account management for the signed-in account: change password, sessions, export, erasure.

use serde_json::{Value, json};

use crate::error::ApiError;
use crate::ids::{AccountId, SessionId};
use crate::model::Account;
use crate::password::PasswordHasher;
use crate::text::{normalize_avatar_color, normalize_display_name};
use crate::ratelimit;
use crate::service::{AccountsState, Principal};
use crate::store::SessionMeta;

fn is_foreign_key_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23503"))
}

fn session_json(meta: &SessionMeta, current: SessionId) -> Value {
    json!({
        "id": meta.id,
        "created_at": meta.created_at,
        "last_seen_at": meta.last_seen_at,
        "user_agent": meta.user_agent,
        "current": meta.id == current,
    })
}

impl AccountsState {
    /// Checks the account's own password. A wrong password and a missing one look the same.
    async fn check_own_password(
        &self,
        account: AccountId,
        password: String,
    ) -> Result<(), ApiError> {
        self.limit(ratelimit::SIGNIN_ACCOUNT, &format!("manage:{account}"))?;
        let row = self
            .inner
            .store
            .find_by_id(account)
            .await?
            .ok_or_else(ApiError::unauthenticated)?;
        if self.inner.hasher.verify(password, row.password_hash).await {
            Ok(())
        } else {
            Err(ApiError::invalid_credentials())
        }
    }

    /// Changes the display name and the avatar colour. A field left out stays as it is. An empty
    /// display name goes back to the address's local part, and `avatar_color: null` clears it.
    pub async fn update_profile(
        &self,
        principal: &Principal,
        display_name: Option<String>,
        avatar_color: Option<Option<String>>,
    ) -> Result<Account, ApiError> {
        let display_name = display_name
            .map(|name| normalize_display_name(Some(&name), &principal.account.email))
            .transpose()?;
        let avatar_color = match avatar_color {
            None => None,
            Some(None) => Some(None),
            Some(Some(raw)) => Some(Some(normalize_avatar_color(&raw)?)),
        };
        let row = self
            .inner
            .store
            .update_profile(
                principal.account_id(),
                display_name.as_deref(),
                avatar_color.as_ref().map(|c| c.as_deref()),
            )
            .await?
            .ok_or_else(ApiError::unauthenticated)?;
        Ok(row.view())
    }

    /// Sets a new password and ends every other session. The caller's own session stays.
    /// Returns how many other sessions ended.
    pub async fn change_password(
        &self,
        principal: &Principal,
        current_password: String,
        new_password: String,
    ) -> Result<u64, ApiError> {
        PasswordHasher::check_policy(&new_password)
            .map_err(|e| e.with_id("field", "new_password"))?;
        self.check_own_password(principal.account_id(), current_password)
            .await?;
        let hash = self.inner.hasher.hash(new_password).await?;
        self.inner
            .store
            .change_password(principal.account_id(), &hash, principal.session_id)
            .await
    }

    /// The account's live sessions, the caller's marked `current`.
    pub async fn list_sessions(&self, principal: &Principal) -> Result<Vec<Value>, ApiError> {
        let metas = self
            .inner
            .store
            .list_sessions(principal.account_id(), self.now())
            .await?;
        Ok(metas
            .iter()
            .map(|m| session_json(m, principal.session_id))
            .collect())
    }

    /// Ends one of the caller's sessions. Another account's session id is `not_found`.
    pub async fn revoke_session(
        &self,
        principal: &Principal,
        session: SessionId,
    ) -> Result<(), ApiError> {
        if self
            .inner
            .store
            .delete_session_by_id(principal.account_id(), session)
            .await?
        {
            Ok(())
        } else {
            Err(ApiError::not_found())
        }
    }

    /// Everything the service holds about the account, as one document.
    pub async fn export_account(&self, principal: &Principal) -> Result<Value, ApiError> {
        let account = principal.account_id();
        let sessions = self.list_sessions(principal).await?;
        let sync_projects = self.sync_list_projects(account).await?;
        let preferences = self.sync_get_preferences(account).await?;
        let factory_projects = self.scoped(account).list_projects(true).await?;
        let picture = self.picture_export(account).await?;
        Ok(json!({
            "exported_at": self.now(),
            "account": principal.account,
            "sessions": sessions,
            "sync_projects": sync_projects,
            "preferences": preferences,
            "picture": picture,
            "factory_projects": factory_projects,
        }))
    }

    /// Deletes the account and every row it owns, for good, in one transaction: sessions and
    /// tokens, sync rows, Factory projects (also those pending deletion) with everything that
    /// hangs off them, and its memberships. `password` is the account's password, or for an
    /// account without one `confirm_email` is its address.
    pub async fn delete_account(
        &self,
        principal: &Principal,
        password: Option<String>,
        confirm_email: Option<String>,
    ) -> Result<(), ApiError> {
        let account = principal.account_id();
        if principal.account.has_password {
            let password = password.ok_or_else(|| {
                ApiError::invalid_request("Send your password to delete the account.")
                    .with_id("field", "password")
            })?;
            self.check_own_password(account, password).await?;
        } else {
            let typed = confirm_email.unwrap_or_default();
            if !typed.trim().eq_ignore_ascii_case(&principal.account.email) {
                return Err(ApiError::invalid_request(
                    "Type the email address of the account to delete it.",
                )
                .with_id("field", "confirm_email"));
            }
        }
        let mut tx = self.scoped(account).begin().await?;
        sqlx::query("SELECT set_config('app.erasing_account', $1, true)")
            .bind(account.to_string())
            .execute(&mut *tx)
            .await?;
        let result: Result<(), sqlx::Error> = async {
            sqlx::query("DELETE FROM project_members WHERE account_id = $1")
                .bind(account.0)
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM projects WHERE owner_account_id = $1")
                .bind(account.0)
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM accounts WHERE id = $1")
                .bind(account.0)
                .execute(&mut *tx)
                .await?;
            Ok(())
        }
        .await;
        match result {
            Ok(()) => {
                tx.commit().await?;
                Ok(())
            }
            Err(e) if is_foreign_key_violation(&e) => {
                // Records of this account's actions on other people's projects (audit rows)
                // still refer to it. They stay with those projects, so the account stays.
                tracing::warn!(%account, "account erasure blocked by records on other projects");
                Err(ApiError::conflict(
                    "account_in_use",
                    "This account has recorded activity on projects owned by other accounts. \
                     Ask them to remove you from those projects first.",
                ))
            }
            Err(e) => Err(e.into()),
        }
    }
}
