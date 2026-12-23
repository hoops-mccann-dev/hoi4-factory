//! Setup project and preference sync: one record per project, one preference record per
//! account, both under row-level security (migration 0102) and an optimistic version check.

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use sqlx::postgres::PgRow;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

use crate::error::{ApiError, RetryClass};
use crate::ids::AccountId;
use crate::service::AccountsState;

pub const MAX_JSON_BYTES: usize = 64 * 1024;
pub const MAX_PROJECTS: i64 = 200;
pub const MAX_NAME_CHARS: usize = 200;
pub const MAX_FOLDER_CHARS: usize = 200;
pub const MAX_REMOTE_CHARS: usize = 500;
/// Preference keys: at most this many per account, each 1 to 64 of `A-Z a-z 0-9 _ . -`.
pub const MAX_PREFERENCE_KEYS: usize = 100;
pub const MAX_PREFERENCE_KEY_CHARS: usize = 64;

fn preference_key(key: &str) -> Result<(), ApiError> {
    let ok = !key.is_empty()
        && key.len() <= MAX_PREFERENCE_KEY_CHARS
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
    if ok {
        Ok(())
    } else {
        Err(ApiError::invalid_request(format!(
            "A preference key is 1 to {MAX_PREFERENCE_KEY_CHARS} letters, digits, '_', '.' or '-'."
        ))
        .with_id("field", "preferences"))
    }
}

pub const MAX_CLIENT_ID_CHARS: usize = 100;

/// How a client names a synced project: by a UUID, or by its own id such as the mod id
/// `new_mod`. The table's key is a UUID either way. A name's key is derived from the name, so
/// the same name always finds the same row of an account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectKey {
    id: Uuid,
    client_id: Option<String>,
}

impl ProjectKey {
    /// `None` for a text that is neither a UUID nor 1 to 100 of `A-Z a-z 0-9 _ . -`.
    pub fn parse(raw: &str) -> Option<Self> {
        if let Ok(id) = raw.parse::<Uuid>() {
            return Some(Self {
                id,
                client_id: None,
            });
        }
        let ok = raw.len() <= MAX_CLIENT_ID_CHARS
            && raw.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            && raw
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        if !ok {
            return None;
        }
        let digest = Sha256::digest(format!("hoi4-setup-sync-project:{raw}").as_bytes());
        let mut bytes = [0u8; 16];
        bytes.copy_from_slice(&digest[..16]);
        Some(Self {
            id: uuid::Builder::from_custom_bytes(bytes).into_uuid(),
            client_id: Some(raw.to_owned()),
        })
    }

    pub(crate) fn id(&self) -> Uuid {
        self.id
    }
}

/// One synced Setup project as clients see it.
#[derive(Debug, Clone, Serialize)]
pub struct SyncProject {
    /// The id the client wrote it with: its own name, or the UUID.
    pub id: String,
    pub name: String,
    pub mod_folder: String,
    pub git_remote: Option<String>,
    pub config: Value,
    pub preferences: Value,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Setup's support state for this project, written apart from the project itself.
    pub support_state: Option<Value>,
}

/// The fields a client writes.
#[derive(Debug, Clone)]
pub struct ProjectInput {
    pub name: String,
    pub mod_folder: String,
    pub git_remote: Option<String>,
    pub config: Value,
    pub preferences: Value,
}

const PROJECT_COLUMNS: &str =
    "id, client_id, name, mod_folder, git_remote, config, preferences, version, created_at, updated_at, support_state";

fn map_project(row: &PgRow) -> Result<SyncProject, sqlx::Error> {
    Ok(SyncProject {
        id: match row.try_get::<Option<String>, _>("client_id")? {
            Some(name) => name,
            None => row.try_get::<Uuid, _>("id")?.to_string(),
        },
        name: row.try_get("name")?,
        mod_folder: row.try_get("mod_folder")?,
        git_remote: row.try_get("git_remote")?,
        config: row.try_get("config")?,
        preferences: row.try_get("preferences")?,
        version: row.try_get("version")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
        support_state: row.try_get("support_state")?,
    })
}

fn too_many_keys() -> ApiError {
    ApiError::invalid_request(format!(
        "An account may keep at most {MAX_PREFERENCE_KEYS} preference keys."
    ))
    .with_id("field", "preferences")
}

fn too_large(field: &'static str) -> ApiError {
    ApiError::new(
        StatusCode::PAYLOAD_TOO_LARGE,
        "payload_too_large",
        format!("`{field}` may hold at most 64 KiB of JSON."),
        RetryClass::Terminal,
    )
    .with_id("field", field)
}

fn json_object(value: &Value, field: &'static str) -> Result<(), ApiError> {
    if !value.is_object() {
        return Err(
            ApiError::invalid_request(format!("`{field}` must be a JSON object."))
                .with_id("field", field),
        );
    }
    if serde_json::to_vec(value).map_or(true, |bytes| bytes.len() > MAX_JSON_BYTES) {
        return Err(too_large(field));
    }
    Ok(())
}

fn text_field(
    value: &str,
    field: &'static str,
    max: usize,
    required: bool,
) -> Result<(), ApiError> {
    let n = value.chars().count();
    if (required && value.trim().is_empty()) || n > max || value.chars().any(|c| c == '\0') {
        return Err(ApiError::invalid_request(format!(
            "`{field}` must be {}at most {max} characters.",
            if required { "1 to " } else { "" }
        ))
        .with_id("field", field));
    }
    Ok(())
}

impl ProjectInput {
    fn validate(&self) -> Result<(), ApiError> {
        text_field(&self.name, "name", MAX_NAME_CHARS, true)?;
        text_field(&self.mod_folder, "mod_folder", MAX_FOLDER_CHARS, false)?;
        if let Some(remote) = &self.git_remote {
            text_field(remote, "git_remote", MAX_REMOTE_CHARS, false)?;
        }
        json_object(&self.config, "config")?;
        json_object(&self.preferences, "preferences")?;
        Ok(())
    }
}

fn record_json(record: &SyncProject) -> Value {
    serde_json::to_value(record).unwrap_or(Value::Null)
}

fn preferences_json(preferences: Value, version: i32, updated_at: Option<DateTime<Utc>>) -> Value {
    let mut out = Map::new();
    out.insert("preferences".into(), preferences);
    out.insert("version".into(), version.into());
    out.insert(
        "updated_at".into(),
        updated_at.map_or(Value::Null, |t| {
            serde_json::to_value(t).unwrap_or(Value::Null)
        }),
    );
    Value::Object(out)
}

async fn fetch_project(
    tx: &mut Transaction<'static, Postgres>,
    account: AccountId,
    id: Uuid,
) -> Result<Option<SyncProject>, ApiError> {
    let row = sqlx::query(&format!(
        "SELECT {PROJECT_COLUMNS} FROM sync_projects WHERE account_id = $1 AND id = $2"
    ))
    .bind(account.0)
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.as_ref().map(map_project).transpose()?)
}

async fn fetch_preferences(
    tx: &mut Transaction<'static, Postgres>,
    account: AccountId,
) -> Result<Option<(Value, i32, DateTime<Utc>)>, ApiError> {
    let row = sqlx::query(
        "SELECT preferences, version, updated_at FROM account_preferences WHERE account_id = $1",
    )
    .bind(account.0)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(|r| {
        Ok((
            r.try_get("preferences")?,
            r.try_get("version")?,
            r.try_get("updated_at")?,
        ))
    })
    .transpose()
    .map_err(|e: sqlx::Error| e.into())
}

impl AccountsState {
    pub async fn sync_list_projects(&self, account: AccountId) -> Result<Vec<Value>, ApiError> {
        let mut tx = self.scoped(account).begin().await?;
        let rows = sqlx::query(&format!(
            "SELECT {PROJECT_COLUMNS} FROM sync_projects WHERE account_id = $1 ORDER BY name, id"
        ))
        .bind(account.0)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let projects = rows
            .iter()
            .map(map_project)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(projects.iter().map(record_json).collect())
    }

    /// Creates (`base_version` 0) or updates a project. A stale `base_version` is a
    /// `version_conflict` carrying the stored record (null when it no longer exists).
    pub async fn sync_put_project(
        &self,
        account: AccountId,
        key: ProjectKey,
        input: ProjectInput,
        base_version: i32,
    ) -> Result<Value, ApiError> {
        input.validate()?;
        let ProjectKey { id, client_id } = key;
        if base_version < 0 {
            return Err(ApiError::invalid_request(
                "`base_version` cannot be negative.",
            ));
        }
        let now = self.now();
        let mut tx = self.scoped(account).begin().await?;
        let written = if base_version == 0 {
            // Serialise creations of one account so the project cap cannot be raced.
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 7102))")
                .bind(account.to_string())
                .execute(&mut *tx)
                .await?;
            let count: i64 =
                sqlx::query_scalar("SELECT count(*) FROM sync_projects WHERE account_id = $1")
                    .bind(account.0)
                    .fetch_one(&mut *tx)
                    .await?;
            if count >= MAX_PROJECTS && fetch_project(&mut tx, account, id).await?.is_none() {
                return Err(ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "project_limit",
                    format!("An account can sync at most {MAX_PROJECTS} projects."),
                    RetryClass::Terminal,
                ));
            }
            sqlx::query(&format!(
                "INSERT INTO sync_projects
                   (account_id, id, name, mod_folder, git_remote, config, preferences, version, created_at, updated_at, client_id)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, 1, $8, $8, $9)
                 ON CONFLICT (account_id, id) DO NOTHING
                 RETURNING {PROJECT_COLUMNS}"
            ))
            .bind(account.0)
            .bind(id)
            .bind(&input.name)
            .bind(&input.mod_folder)
            .bind(&input.git_remote)
            .bind(&input.config)
            .bind(&input.preferences)
            .bind(now)
            .bind(&client_id)
            .fetch_optional(&mut *tx)
            .await?
        } else {
            sqlx::query(&format!(
                "UPDATE sync_projects SET name = $4, mod_folder = $5, git_remote = $6, config = $7,
                        preferences = $8, version = version + 1, updated_at = $9
                 WHERE account_id = $1 AND id = $2 AND version = $3
                 RETURNING {PROJECT_COLUMNS}"
            ))
            .bind(account.0)
            .bind(id)
            .bind(base_version)
            .bind(&input.name)
            .bind(&input.mod_folder)
            .bind(&input.git_remote)
            .bind(&input.config)
            .bind(&input.preferences)
            .bind(now)
            .fetch_optional(&mut *tx)
            .await?
        };
        match written {
            Some(row) => {
                let record = map_project(&row)?;
                tx.commit().await?;
                Ok(record_json(&record))
            }
            None => {
                let current = fetch_project(&mut tx, account, id).await?;
                Err(ApiError::version_conflict(
                    current.as_ref().map_or(Value::Null, record_json),
                ))
            }
        }
    }

    /// Deletes a project at `version`. `not_found` when absent, a conflict when it moved on.
    pub async fn sync_delete_project(
        &self,
        account: AccountId,
        key: ProjectKey,
        version: i32,
    ) -> Result<(), ApiError> {
        let id = key.id;
        let mut tx = self.scoped(account).begin().await?;
        let done = sqlx::query(
            "DELETE FROM sync_projects WHERE account_id = $1 AND id = $2 AND version = $3",
        )
        .bind(account.0)
        .bind(id)
        .bind(version)
        .execute(&mut *tx)
        .await?;
        if done.rows_affected() > 0 {
            tx.commit().await?;
            return Ok(());
        }
        match fetch_project(&mut tx, account, id).await? {
            None => Err(ApiError::not_found()),
            Some(current) => Err(ApiError::version_conflict(record_json(&current))),
        }
    }

    /// Version 0 and `{}` when nothing was saved yet.
    pub async fn sync_get_preferences(&self, account: AccountId) -> Result<Value, ApiError> {
        let mut tx = self.scoped(account).begin().await?;
        let found = fetch_preferences(&mut tx, account).await?;
        tx.commit().await?;
        Ok(match found {
            Some((prefs, version, at)) => preferences_json(prefs, version, Some(at)),
            None => preferences_json(Value::Object(Map::new()), 0, None),
        })
    }

    pub async fn sync_put_preferences(
        &self,
        account: AccountId,
        preferences: Value,
        base_version: i32,
    ) -> Result<Value, ApiError> {
        json_object(&preferences, "preferences")?;
        if base_version < 0 {
            return Err(ApiError::invalid_request(
                "`base_version` cannot be negative.",
            ));
        }
        let now = self.now();
        let mut tx = self.scoped(account).begin().await?;
        let written = if base_version == 0 {
            sqlx::query(
                "INSERT INTO account_preferences (account_id, preferences, version, updated_at)
                 VALUES ($1, $2, 1, $3) ON CONFLICT (account_id) DO NOTHING
                 RETURNING preferences, version, updated_at",
            )
            .bind(account.0)
            .bind(&preferences)
            .bind(now)
            .fetch_optional(&mut *tx)
            .await?
        } else {
            sqlx::query(
                "UPDATE account_preferences SET preferences = $2, version = version + 1, updated_at = $3
                 WHERE account_id = $1 AND version = $4
                 RETURNING preferences, version, updated_at",
            )
            .bind(account.0)
            .bind(&preferences)
            .bind(now)
            .bind(base_version)
            .fetch_optional(&mut *tx)
            .await?
        };
        match written {
            Some(row) => {
                let out = preferences_json(
                    row.try_get("preferences")?,
                    row.try_get("version")?,
                    Some(row.try_get("updated_at")?),
                );
                tx.commit().await?;
                Ok(out)
            }
            None => {
                let current = fetch_preferences(&mut tx, account).await?;
                Err(ApiError::version_conflict(match current {
                    Some((p, v, at)) => preferences_json(p, v, Some(at)),
                    None => Value::Null,
                }))
            }
        }
    }

    /// Sets and removes single keys in one statement, merged with what is stored.
    pub async fn sync_patch_preferences(
        &self,
        account: AccountId,
        set: Map<String, Value>,
        remove: Vec<String>,
    ) -> Result<Value, ApiError> {
        if set.is_empty() && remove.is_empty() {
            return self.sync_get_preferences(account).await;
        }
        for key in set.keys().chain(remove.iter()) {
            preference_key(key)?;
        }
        if set.len() > MAX_PREFERENCE_KEYS {
            return Err(too_many_keys());
        }
        let set = Value::Object(set);
        if serde_json::to_vec(&set).map_or(true, |bytes| bytes.len() > MAX_JSON_BYTES) {
            return Err(too_large("preferences"));
        }
        let now = self.now();
        let mut tx = self.scoped(account).begin().await?;
        let row = sqlx::query(
            "INSERT INTO account_preferences AS p (account_id, preferences, version, updated_at)
             VALUES ($1, $2, 1, $4)
             ON CONFLICT (account_id) DO UPDATE
                 SET preferences = (p.preferences - $3::text[]) || EXCLUDED.preferences,
                     version = p.version + 1, updated_at = EXCLUDED.updated_at
             RETURNING preferences, version, updated_at",
        )
        .bind(account.0)
        .bind(&set)
        .bind(&remove)
        .bind(now)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            // The table's CHECK holds the 64 KiB cap on the merged object.
            if matches!(&e, sqlx::Error::Database(db) if db.code().as_deref() == Some("23514")) {
                too_large("preferences")
            } else {
                e.into()
            }
        })?;
        let merged: Value = row.try_get("preferences")?;
        if merged.as_object().map_or(0, Map::len) > MAX_PREFERENCE_KEYS {
            return Err(too_many_keys());
        }
        let out = preferences_json(merged, row.try_get("version")?, Some(row.try_get("updated_at")?));
        tx.commit().await?;
        Ok(out)
    }
}
