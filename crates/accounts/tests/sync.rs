//! Setup sync: versions, conflicts, limits, isolation between accounts and an end-to-end run.

mod common;

use std::time::Duration;

use common::*;
use serde_json::{Value, json};
use uuid::Uuid;

fn project_body(name: &str, base_version: i64) -> Value {
    json!({"name": name, "mod_folder": "C:/mods/x", "git_remote": null,
           "config": {"k": 1}, "preferences": {"p": true}, "base_version": base_version})
}

fn path(id: Uuid) -> String {
    format!("/api/v1/sync/projects/{id}")
}

#[tokio::test]
async fn projects_are_created_listed_by_name_and_updated_with_versions() {
    let app = TestApp::new().await;
    let user = app.user("sync@example.org").await;
    let c = &user.client;
    let (b, a) = (Uuid::new_v4(), Uuid::new_v4());
    let r = c.put(&path(b), project_body("Beta", 0)).await;
    assert_eq!(r.status, 200, "{}", r.text);
    assert_eq!(r.body["version"], 1);
    assert_eq!(r.body["id"], b.to_string());
    for key in [
        "name",
        "mod_folder",
        "git_remote",
        "config",
        "preferences",
        "created_at",
        "updated_at",
    ] {
        assert!(r.body.get(key).is_some(), "missing {key}");
    }
    c.put(&path(a), project_body("Alpha", 0)).await;
    let list = c.get("/api/v1/sync/projects").await;
    let names: Vec<&str> = list.body["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Alpha", "Beta"]);

    let mut body = project_body("Beta renamed", 1);
    body["git_remote"] = json!("https://example.org/x.git");
    body["config"] = json!({"k": 2});
    let r = c.put(&path(b), body).await;
    assert_eq!(r.status, 200);
    assert_eq!(r.body["version"], 2);
    assert_eq!(r.body["name"], "Beta renamed");
    assert_eq!(r.body["git_remote"], "https://example.org/x.git");
    assert_eq!(r.body["config"], json!({"k": 2}));
    assert_eq!(r.body["created_at"], list.body["projects"][1]["created_at"]);
    // Unauthenticated callers see nothing.
    assert_eq!(app.client().get("/api/v1/sync/projects").await.status, 401);
}

#[tokio::test]
async fn a_stale_write_is_refused_with_the_stored_record() {
    let app = TestApp::new().await;
    let user = app.user("stale@example.org").await;
    let c = &user.client;
    let id = Uuid::new_v4();
    c.put(&path(id), project_body("One", 0)).await;
    let v2 = c.put(&path(id), project_body("Two", 1)).await;
    assert_eq!(v2.body["version"], 2);

    let stale = c.put(&path(id), project_body("Stale", 1)).await;
    assert_eq!(stale.status, 409);
    assert_eq!(stale.error_code(), "version_conflict");
    assert_eq!(stale.body["error"]["current"]["version"], 2);
    assert_eq!(stale.body["error"]["current"]["name"], "Two");
    // Creating over an existing id is a conflict too.
    let again = c.put(&path(id), project_body("Dup", 0)).await;
    assert_eq!(again.status, 409);
    assert_eq!(again.body["error"]["current"]["name"], "Two");
    // Updating a project another device deleted: the current record is null.
    let gone = c.put(&path(Uuid::new_v4()), project_body("Ghost", 3)).await;
    assert_eq!(gone.status, 409);
    assert!(gone.body["error"]["current"].is_null());
    // Nothing changed.
    let list = c.get("/api/v1/sync/projects").await;
    assert_eq!(list.body["projects"][0]["name"], "Two");
    assert_eq!(list.body["projects"][0]["version"], 2);
}

#[tokio::test]
async fn deleting_checks_the_version() {
    let app = TestApp::new().await;
    let user = app.user("del@example.org").await;
    let c = &user.client;
    let id = Uuid::new_v4();
    c.put(&path(id), project_body("Doomed", 0)).await;
    c.put(&path(id), project_body("Doomed", 1)).await;
    let no_version = c.delete(&path(id)).await;
    assert_eq!(no_version.status, 400);
    let stale = c.delete(&format!("{}?version=1", path(id))).await;
    assert_eq!(stale.status, 409);
    assert_eq!(stale.error_code(), "version_conflict");
    assert_eq!(stale.body["error"]["current"]["version"], 2);
    let ok = c.delete(&format!("{}?version=2", path(id))).await;
    assert_eq!(ok.status, 204);
    let absent = c.delete(&format!("{}?version=2", path(id))).await;
    assert_eq!(absent.status, 404);
    assert_eq!(
        c.get("/api/v1/sync/projects").await.body["projects"],
        json!([])
    );
}

#[tokio::test]
async fn limits_are_enforced() {
    let app = TestApp::new().await;
    let user = app.user("limits@example.org").await;
    let c = &user.client;
    let id = Uuid::new_v4();
    let big = json!({"blob": "x".repeat(65 * 1024)});
    let mut body = project_body("Big", 0);
    body["config"] = big.clone();
    assert_eq!(c.put(&path(id), body).await.status, 413);
    let mut body = project_body("Big", 0);
    body["preferences"] = big.clone();
    let r = c.put(&path(id), body).await;
    assert_eq!(r.status, 413);
    assert_eq!(r.error_code(), "payload_too_large");
    // Just under the limit is fine.
    let mut body = project_body("Fits", 0);
    body["config"] = json!({"blob": "x".repeat(60 * 1024)});
    assert_eq!(c.put(&path(id), body).await.status, 200);

    let mut body = project_body("Array", 0);
    body["config"] = json!([1, 2]);
    assert_eq!(c.put(&path(Uuid::new_v4()), body).await.status, 400);
    assert_eq!(
        c.put(&path(Uuid::new_v4()), project_body(&"n".repeat(201), 0))
            .await
            .status,
        400
    );
    assert_eq!(
        c.put(&path(Uuid::new_v4()), project_body("  ", 0))
            .await
            .status,
        400
    );
    let mut body = project_body("Folder", 0);
    body["mod_folder"] = json!("f".repeat(201));
    assert_eq!(c.put(&path(Uuid::new_v4()), body).await.status, 400);
    let mut body = project_body("Remote", 0);
    body["git_remote"] = json!("g".repeat(501));
    assert_eq!(c.put(&path(Uuid::new_v4()), body).await.status, 400);
    let mut body = project_body("Edge", 0);
    body["name"] = json!("n".repeat(200));
    body["mod_folder"] = json!("f".repeat(200));
    body["git_remote"] = json!("g".repeat(500));
    assert_eq!(c.put(&path(Uuid::new_v4()), body).await.status, 200);
    assert_eq!(
        c.put(&path(Uuid::new_v4()), json!({"name": "x"}))
            .await
            .status,
        400
    );

    // 200 projects per account: two exist, so 198 more fit and the next one does not.
    for i in 0..198 {
        let r = c
            .put(&path(Uuid::new_v4()), project_body(&format!("P{i}"), 0))
            .await;
        assert_eq!(r.status, 200, "project {i}: {}", r.text);
    }
    let over = c.put(&path(Uuid::new_v4()), project_body("Over", 0)).await;
    assert_eq!(over.status, 422);
    assert_eq!(over.error_code(), "project_limit");
    // An existing project can still be updated at the cap.
    assert_eq!(c.put(&path(id), project_body("Fits", 1)).await.status, 200);
    // Another account has its own allowance.
    let other = app.user("limits2@example.org").await;
    assert_eq!(
        other
            .client
            .put(&path(Uuid::new_v4()), project_body("Mine", 0))
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn preferences_are_versioned_and_limited() {
    let app = TestApp::new().await;
    let user = app.user("prefs@example.org").await;
    let c = &user.client;
    let empty = c.get("/api/v1/sync/preferences").await;
    assert_eq!(empty.status, 200);
    assert_eq!(empty.body["version"], 0);
    assert_eq!(empty.body["preferences"], json!({}));

    let put = |prefs: Value, base: i64| {
        c.put(
            "/api/v1/sync/preferences",
            json!({"preferences": prefs, "base_version": base}),
        )
    };
    let r = put(json!({"theme": "dark"}), 0).await;
    assert_eq!(r.status, 200, "{}", r.text);
    assert_eq!(r.body["version"], 1);
    assert_eq!(put(json!({"theme": "light"}), 0).await.status, 409);
    let r = put(json!({"theme": "light"}), 1).await;
    assert_eq!(r.body["version"], 2);
    let stale = put(json!({"theme": "stale"}), 1).await;
    assert_eq!(stale.status, 409);
    assert_eq!(stale.error_code(), "version_conflict");
    assert_eq!(
        stale.body["error"]["current"]["preferences"],
        json!({"theme": "light"})
    );
    assert_eq!(stale.body["error"]["current"]["version"], 2);
    assert_eq!(
        put(json!({"blob": "x".repeat(65 * 1024)}), 2).await.status,
        413
    );
    assert_eq!(put(json!("text"), 2).await.status, 400);
    let now = c.get("/api/v1/sync/preferences").await;
    assert_eq!(now.body["preferences"], json!({"theme": "light"}));
    assert!(now.body["updated_at"].is_string());
}

#[tokio::test]
async fn one_account_never_sees_or_changes_another_accounts_rows() {
    let app = TestApp::new().await;
    let a = app.user("iso-a@example.org").await;
    let b = app.user("iso-b@example.org").await;
    let shared_id = Uuid::new_v4();
    a.client.put(&path(shared_id), project_body("A's", 0)).await;
    a.client
        .put(
            "/api/v1/sync/preferences",
            json!({"preferences": {"owner": "a"}, "base_version": 0}),
        )
        .await;

    // B sees nothing of A's, and cannot reach it by id.
    assert_eq!(
        b.client.get("/api/v1/sync/projects").await.body["projects"],
        json!([])
    );
    assert_eq!(
        b.client.get("/api/v1/sync/preferences").await.body["version"],
        0
    );
    let update = b
        .client
        .put(&path(shared_id), project_body("Hijack", 1))
        .await;
    assert_eq!(update.status, 409);
    assert!(
        update.body["error"]["current"].is_null(),
        "no leak of A's record"
    );
    assert_eq!(
        b.client
            .delete(&format!("{}?version=1", path(shared_id)))
            .await
            .status,
        404
    );
    assert_eq!(
        b.client
            .put(
                "/api/v1/sync/preferences",
                json!({"preferences": {}, "base_version": 1})
            )
            .await
            .status,
        409
    );
    // B may use the same client-generated id for its own project without touching A's.
    let own = b.client.put(&path(shared_id), project_body("B's", 0)).await;
    assert_eq!(own.status, 200);
    let a_view = a.client.get("/api/v1/sync/projects").await;
    assert_eq!(a_view.body["projects"][0]["name"], "A's");
    assert_eq!(a_view.body["projects"][0]["version"], 1);

    // Direct database access as the application role, through the tenant setting.
    let rows = |account: Option<String>| {
        let pool = app.db.app.clone();
        async move {
            let mut tx = pool.begin().await.unwrap();
            if let Some(id) = account {
                sqlx::query("SELECT set_config('app.account_id', $1, true)")
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .unwrap();
            }
            let n: i64 = sqlx::query_scalar("SELECT count(*) FROM sync_projects")
                .fetch_one(&mut *tx)
                .await
                .unwrap();
            let p: i64 = sqlx::query_scalar("SELECT count(*) FROM account_preferences")
                .fetch_one(&mut *tx)
                .await
                .unwrap();
            tx.rollback().await.unwrap();
            (n, p)
        }
    };
    assert_eq!(rows(None).await, (0, 0), "no scope sees nothing");
    assert_eq!(rows(Some(a.id.to_string())).await, (1, 1));
    assert_eq!(rows(Some(b.id.to_string())).await, (1, 0));

    // Under A's scope, B's row can be neither updated nor deleted, and a row cannot be written
    // for B.
    let mut tx = app.db.app.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.account_id', $1, true)")
        .bind(a.id.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let changed = sqlx::query("UPDATE sync_projects SET name = 'pwned' WHERE account_id = $1")
        .bind(b.id.0)
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(changed, 0);
    let removed = sqlx::query("DELETE FROM sync_projects WHERE account_id = $1")
        .bind(b.id.0)
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(removed, 0);
    let forged = sqlx::query(
        "INSERT INTO sync_projects (account_id, id, name, mod_folder, version, created_at, updated_at)
         VALUES ($1, $2, 'x', '', 1, now(), now())",
    )
    .bind(b.id.0)
    .bind(Uuid::new_v4())
    .execute(&mut *tx)
    .await;
    assert!(
        forged.is_err(),
        "WITH CHECK refuses a row for another account"
    );
    tx.rollback().await.unwrap();
    let truth: String = sqlx::query_scalar("SELECT name FROM sync_projects WHERE account_id = $1")
        .bind(b.id.0)
        .fetch_one(&app.db.admin)
        .await
        .unwrap();
    assert_eq!(truth, "B's");
}

async fn wait_for_mail(app: &TestApp, to: &str) -> OutgoingMail {
    for _ in 0..100 {
        if let Some(mail) = app.mailer.last_to(to) {
            if mail.subject.contains("Reset") {
                return mail;
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no reset mail arrived");
}

use factory_accounts::OutgoingMail;

#[tokio::test]
async fn two_clients_sync_one_account_end_to_end() {
    let app = TestApp::new().await;
    let email = "e2e@example.org";

    // Client A registers and keeps the token.
    let client_a = app.client();
    let r = client_a
        .post(
            "/api/v1/auth/signup",
            json!({"email": email, "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    assert_eq!(r.status, 201);
    let token_a = r.body["session_token"].as_str().unwrap().to_owned();
    let account_id = r.body["account"]["id"].as_str().unwrap().to_owned();
    let a = |method: &'static str, path: String, body: Option<Value>| {
        let (c, t) = (app.client(), token_a.clone());
        async move { c.bearer(method, &path, &t, body).await }
    };

    // Client B signs in with the same account.
    let client_b = app.client().with_ip("198.51.100.77");
    let r = client_b
        .post(
            "/api/v1/auth/signin",
            json!({"email": email, "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    let token_b = r.body["session_token"].as_str().unwrap().to_owned();
    let b = |method: &'static str, path: String, body: Option<Value>| {
        let (c, t) = (app.client(), token_b.clone());
        async move { c.bearer(method, &path, &t, body).await }
    };

    // A creates a project, B sees it and changes it.
    let id = Uuid::new_v4();
    let created = a("PUT", path(id), Some(project_body("Shared", 0))).await;
    assert_eq!(created.status, 200, "{}", created.text);
    let seen = b("GET", "/api/v1/sync/projects".into(), None).await;
    assert_eq!(seen.body["projects"][0]["name"], "Shared");
    let changed = b("PUT", path(id), Some(project_body("Changed on B", 1))).await;
    assert_eq!(changed.body["version"], 2);

    // A's stale write is refused and carries B's record. A merges and retries.
    let stale = a("PUT", path(id), Some(project_body("Changed on A", 1))).await;
    assert_eq!(stale.status, 409);
    assert_eq!(stale.body["error"]["current"]["name"], "Changed on B");
    let retry = a("PUT", path(id), Some(project_body("Changed on A", 2))).await;
    assert_eq!(retry.status, 200);
    assert_eq!(retry.body["version"], 3);

    // Password reset by mail ends every session, then A signs in again with the new password.
    let req = app
        .client()
        .post(
            "/api/v1/auth/password-reset/request",
            json!({"email": email}),
        )
        .await;
    assert_eq!(req.status, 202);
    let token = token_from_mail(&wait_for_mail(&app, email).await);
    let confirm = app
        .client()
        .post(
            "/api/v1/auth/password-reset/confirm",
            json!({"token": token, "password": "the reset passphrase"}),
        )
        .await;
    assert_eq!(confirm.status, 200, "{}", confirm.text);
    assert_eq!(a("GET", "/api/v1/auth/me".into(), None).await.status, 401);
    assert_eq!(b("GET", "/api/v1/auth/me".into(), None).await.status, 401);
    let again = app
        .client()
        .post(
            "/api/v1/auth/signin",
            json!({"email": email, "password": "the reset passphrase", "session_token": true}),
        )
        .await;
    assert_eq!(again.status, 200);
    let token_c = again.body["session_token"].as_str().unwrap().to_owned();
    let c = app.client();
    let list = c
        .bearer("GET", "/api/v1/sync/projects", &token_c, None)
        .await;
    assert_eq!(list.body["projects"][0]["name"], "Changed on A");

    // Delete the account: every row is gone and the token is dead.
    let gone = c
        .send(
            "DELETE",
            "/api/v1/account",
            Some(json!({"password": "the reset passphrase"})),
            &[("authorization", format!("Bearer {token_c}").as_str())],
        )
        .await;
    assert_eq!(gone.status, 204, "{}", gone.text);
    for table in [
        "accounts",
        "sessions",
        "sync_projects",
        "account_preferences",
        "password_reset_tokens",
        "email_verification_tokens",
    ] {
        let col = if table == "accounts" {
            "id"
        } else {
            "account_id"
        };
        let n: i64 = sqlx::query_scalar(&format!(
            "SELECT count(*) FROM {table} WHERE {col} = $1::uuid"
        ))
        .bind(&account_id)
        .fetch_one(&app.db.admin)
        .await
        .unwrap();
        assert_eq!(n, 0, "{table}");
    }
    assert_eq!(
        app.client()
            .bearer("GET", "/api/v1/auth/me", &token_c, None)
            .await
            .status,
        401
    );
}
