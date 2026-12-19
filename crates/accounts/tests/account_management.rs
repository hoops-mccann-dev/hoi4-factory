//! Bearer tokens, password change, session management, export, erasure and the no-mail mode.

mod common;

use common::*;
use serde_json::json;

const NEW_PASSWORD: &str = "a brand new passphrase";

/// Signs up with `session_token: true` on a fresh client and returns the token.
async fn signup_token(app: &TestApp, email: &str) -> (Client, String, String) {
    let client = app.client();
    let resp = client
        .post(
            "/api/v1/auth/signup",
            json!({"email": email, "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    assert_eq!(resp.status, 201, "{}", resp.text);
    let token = resp.body["session_token"].as_str().unwrap().to_owned();
    let id = resp.body["account"]["id"].as_str().unwrap().to_owned();
    (client, token, id)
}

#[tokio::test]
async fn bearer_token_authenticates_and_signs_out() {
    let app = TestApp::new().await;
    let (client, token, id) = signup_token(&app, "bearer@example.org").await;
    // The cookie is still set as before.
    assert!(client.cookie("hf_session").is_some());

    // A client without cookies uses only the header.
    let other = app.client();
    let me = other.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert_eq!(me.status, 200, "{}", me.text);
    assert_eq!(me.body["account"]["id"], id.as_str());
    assert_eq!(me.body["account"]["email"], "bearer@example.org");

    // Without the flag no token is returned. Wrong tokens and other schemes are refused.
    let plain = app.client();
    let resp = plain
        .post(
            "/api/v1/auth/signin",
            json!({"email": "bearer@example.org", "password": GOOD_PASSWORD}),
        )
        .await;
    assert_eq!(resp.status, 200);
    assert!(resp.body.get("session_token").is_none());
    let bad = app.client();
    assert_eq!(
        bad.bearer("GET", "/api/v1/auth/me", "not-a-token", None)
            .await
            .status,
        401
    );
    let basic = app
        .client()
        .send(
            "GET",
            "/api/v1/auth/me",
            None,
            &[("authorization", "Basic abc")],
        )
        .await;
    assert_eq!(basic.status, 401);

    // The header wins: a stale cookie does not break a token client.
    let mixed = app.client();
    mixed.set_cookie("hf_session", "stale");
    assert_eq!(
        mixed
            .bearer("GET", "/api/v1/auth/me", &token, None)
            .await
            .status,
        200
    );
    // Sign-in with the flag returns another token. Sign-out with a bearer ends that session only.
    let second = app.client();
    let resp = second
        .post(
            "/api/v1/auth/signin",
            json!({"email": "bearer@example.org", "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    let token2 = resp.body["session_token"].as_str().unwrap().to_owned();
    assert_ne!(token, token2);
    let out = app
        .client()
        .bearer("POST", "/api/v1/auth/signout", &token2, None)
        .await;
    assert_eq!(out.status, 204);
    let probe = app.client();
    assert_eq!(
        probe
            .bearer("GET", "/api/v1/auth/me", &token2, None)
            .await
            .status,
        401
    );
    assert_eq!(
        probe
            .bearer("GET", "/api/v1/auth/me", &token, None)
            .await
            .status,
        200
    );
    // Only a hash of the token is stored.
    assert_eq!(
        app.count(&format!(
            "SELECT count(*) FROM sessions WHERE encode(token_hash, 'escape') = '{token}'"
        ))
        .await,
        0
    );
}

#[tokio::test]
async fn changing_the_password_ends_every_other_session() {
    let app = TestApp::new().await;
    let (c1, t1, _) = signup_token(&app, "pw@example.org").await;
    let c2 = app.client();
    let resp = c2
        .post(
            "/api/v1/auth/signin",
            json!({"email": "pw@example.org", "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    let t2 = resp.body["session_token"].as_str().unwrap().to_owned();

    // Wrong current password and weak new password are refused and change nothing.
    let wrong = c1
        .post(
            "/api/v1/account/password",
            json!({"current_password": "not the password", "new_password": NEW_PASSWORD}),
        )
        .await;
    assert_eq!(wrong.status, 401);
    let weak = c1
        .post(
            "/api/v1/account/password",
            json!({"current_password": GOOD_PASSWORD, "new_password": "short"}),
        )
        .await;
    assert_eq!(weak.status, 400);
    assert_eq!(
        app.client()
            .bearer("GET", "/api/v1/auth/me", &t2, None)
            .await
            .status,
        200
    );

    let ok = c1
        .post(
            "/api/v1/account/password",
            json!({"current_password": GOOD_PASSWORD, "new_password": NEW_PASSWORD}),
        )
        .await;
    assert_eq!(ok.status, 204, "{}", ok.text);
    assert_eq!(
        c1.get("/api/v1/auth/me").await.status,
        200,
        "own session stays"
    );
    let probe = app.client();
    assert_eq!(
        probe
            .bearer("GET", "/api/v1/auth/me", &t1, None)
            .await
            .status,
        200
    );
    assert_eq!(
        probe
            .bearer("GET", "/api/v1/auth/me", &t2, None)
            .await
            .status,
        401
    );

    let old = app
        .client()
        .post(
            "/api/v1/auth/signin",
            json!({"email": "pw@example.org", "password": GOOD_PASSWORD}),
        )
        .await;
    assert_eq!(old.status, 401);
    let new = app
        .client()
        .post(
            "/api/v1/auth/signin",
            json!({"email": "pw@example.org", "password": NEW_PASSWORD}),
        )
        .await;
    assert_eq!(new.status, 200);
    // Not signed in at all.
    let anon = app
        .client()
        .post(
            "/api/v1/account/password",
            json!({"current_password": "x", "new_password": NEW_PASSWORD}),
        )
        .await;
    assert_eq!(anon.status, 401);
}

#[tokio::test]
async fn sessions_can_be_listed_and_revoked_but_only_your_own() {
    let app = TestApp::new().await;
    let (c1, t1, _) = signup_token(&app, "sess@example.org").await;
    let c2 = app.client();
    let resp = c2
        .post(
            "/api/v1/auth/signin",
            json!({"email": "sess@example.org", "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    let t2 = resp.body["session_token"].as_str().unwrap().to_owned();

    let list = app
        .client()
        .bearer("GET", "/api/v1/account/sessions", &t1, None)
        .await;
    assert_eq!(list.status, 200, "{}", list.text);
    let sessions = list.body["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions.iter().filter(|s| s["current"] == true).count(), 1);
    for s in sessions {
        for key in ["id", "created_at", "last_seen_at", "user_agent", "current"] {
            assert!(s.get(key).is_some(), "missing {key}");
        }
    }
    assert!(!list.text.contains(&t1) && !list.text.contains(&t2));
    let other_id = sessions.iter().find(|s| s["current"] == false).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // Another account cannot end it.
    let (_, intruder_token, _) = signup_token(&app, "intruder@example.org").await;
    let denied = app
        .client()
        .bearer(
            "DELETE",
            &format!("/api/v1/account/sessions/{other_id}"),
            &intruder_token,
            None,
        )
        .await;
    assert_eq!(denied.status, 404);
    assert_eq!(
        app.client()
            .bearer("GET", "/api/v1/auth/me", &t2, None)
            .await
            .status,
        200
    );

    let ended = c1
        .delete(&format!("/api/v1/account/sessions/{other_id}"))
        .await;
    assert_eq!(ended.status, 204);
    assert_eq!(
        app.client()
            .bearer("GET", "/api/v1/auth/me", &t2, None)
            .await
            .status,
        401
    );
    assert_eq!(
        c1.delete("/api/v1/account/sessions/not-a-uuid")
            .await
            .status,
        404
    );

    // Ending the current session clears the cookie.
    let current_id = c1.get("/api/v1/account/sessions").await.body["sessions"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let own = c1
        .delete(&format!("/api/v1/account/sessions/{current_id}"))
        .await;
    assert_eq!(own.status, 204);
    assert!(own.set_cookie("hf_session").unwrap().contains("Max-Age=0"));
}

#[tokio::test]
async fn export_holds_everything_and_no_secret() {
    let app = TestApp::new().await;
    let (client, token, _) = signup_token(&app, "export@example.org").await;
    let project = Uuid::new_v4();
    let put = client
        .put(
            &format!("/api/v1/sync/projects/{project}"),
            json!({"name": "My Mod", "mod_folder": "C:/mods/my", "git_remote": null,
                   "config": {"a": 1}, "preferences": {"b": 2}, "base_version": 0}),
        )
        .await;
    assert_eq!(put.status, 200, "{}", put.text);
    client
        .put(
            "/api/v1/sync/preferences",
            json!({"preferences": {"theme": "dark"}, "base_version": 0}),
        )
        .await;
    client
        .post("/api/v1/projects", json!({"name": "Factory One"}))
        .await;

    let export = app
        .client()
        .bearer("GET", "/api/v1/account/export", &token, None)
        .await;
    assert_eq!(export.status, 200, "{}", export.text);
    let doc = &export.body;
    assert_eq!(doc["account"]["email"], "export@example.org");
    assert_eq!(doc["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(doc["sync_projects"][0]["name"], "My Mod");
    assert_eq!(doc["sync_projects"][0]["config"], json!({"a": 1}));
    assert_eq!(doc["preferences"]["preferences"], json!({"theme": "dark"}));
    assert_eq!(doc["factory_projects"][0]["name"], "Factory One");
    assert!(doc["exported_at"].is_string());
    for secret in [token.as_str(), "argon2", "password_hash", "token_hash"] {
        assert!(!export.text.contains(secret), "export leaks {secret}");
    }
}

async fn row_counts(app: &TestApp, account: &str) -> Vec<(&'static str, i64)> {
    let mut out = Vec::new();
    for (name, sql) in [
        (
            "accounts",
            "SELECT count(*) FROM accounts WHERE id = $1::uuid",
        ),
        (
            "sessions",
            "SELECT count(*) FROM sessions WHERE account_id = $1::uuid",
        ),
        (
            "email_verification_tokens",
            "SELECT count(*) FROM email_verification_tokens WHERE account_id = $1::uuid",
        ),
        (
            "password_reset_tokens",
            "SELECT count(*) FROM password_reset_tokens WHERE account_id = $1::uuid",
        ),
        (
            "projects",
            "SELECT count(*) FROM projects WHERE owner_account_id = $1::uuid",
        ),
        (
            "project_members",
            "SELECT count(*) FROM project_members WHERE account_id = $1::uuid OR project_owner_id = $1::uuid",
        ),
        (
            "sync_projects",
            "SELECT count(*) FROM sync_projects WHERE account_id = $1::uuid",
        ),
        (
            "account_preferences",
            "SELECT count(*) FROM account_preferences WHERE account_id = $1::uuid",
        ),
    ] {
        let n: i64 = sqlx::query_scalar(sql)
            .bind(account)
            .fetch_one(&app.db.admin)
            .await
            .unwrap();
        out.push((name, n));
    }
    out
}

use uuid::Uuid;

#[tokio::test]
async fn deleting_the_account_removes_every_row_it_owns() {
    let app = TestApp::new().await;
    let (client, token, id) = signup_token(&app, "gone@example.org").await;
    let keeper = app.user("keeper@example.org").await;
    keeper.create_project("Keeper One").await;
    keeper
        .client
        .put(
            &format!("/api/v1/sync/projects/{}", Uuid::new_v4()),
            json!({"name": "Keep", "mod_folder": "", "base_version": 0}),
        )
        .await;

    client
        .put(
            &format!("/api/v1/sync/projects/{}", Uuid::new_v4()),
            json!({"name": "Mine", "mod_folder": "x", "base_version": 0}),
        )
        .await;
    client
        .put(
            "/api/v1/sync/preferences",
            json!({"preferences": {"k": "v"}, "base_version": 0}),
        )
        .await;
    let live = client
        .post("/api/v1/projects", json!({"name": "Live"}))
        .await
        .body["project"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let pending = client
        .post("/api/v1/projects", json!({"name": "Pending"}))
        .await
        .body["project"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        client
            .delete(&format!("/api/v1/projects/{pending}"))
            .await
            .status,
        202
    );
    let _ = live;
    // A reset token and a second session exist too.
    let _ = client
        .post(
            "/api/v1/auth/password-reset/request",
            json!({"email": "gone@example.org"}),
        )
        .await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let before = row_counts(&app, &id).await;
    assert!(before.iter().all(|(_, n)| *n >= 1), "{before:?}");

    // Wrong password or no password deletes nothing.
    let wrong = client
        .delete_with("/api/v1/account", json!({"password": "wrong wrong wrong"}))
        .await;
    assert_eq!(wrong.status, 401, "{}", wrong.text);
    let missing = client.delete_with("/api/v1/account", json!({})).await;
    assert_eq!(missing.status, 400);
    assert_eq!(row_counts(&app, &id).await, before);

    let done = app
        .client()
        .send(
            "DELETE",
            "/api/v1/account",
            Some(json!({"password": GOOD_PASSWORD})),
            &[("authorization", format!("Bearer {token}").as_str())],
        )
        .await;
    assert_eq!(done.status, 204, "{}", done.text);
    for (table, n) in row_counts(&app, &id).await {
        assert_eq!(n, 0, "{table} still holds rows of the deleted account");
    }
    assert_eq!(
        app.client()
            .bearer("GET", "/api/v1/auth/me", &token, None)
            .await
            .status,
        401
    );
    let again = app
        .client()
        .post(
            "/api/v1/auth/signin",
            json!({"email": "gone@example.org", "password": GOOD_PASSWORD}),
        )
        .await;
    assert_eq!(again.status, 401);
    // The other account is untouched.
    assert_eq!(app.count("SELECT count(*) FROM sync_projects").await, 1);
    assert_eq!(app.count("SELECT count(*) FROM projects").await, 1);
    // The address can register again.
    let (_, _, _) = signup_token(&app, "gone@example.org").await;
}

#[tokio::test]
async fn an_account_without_a_password_confirms_with_its_email() {
    let app = TestApp::new().await;
    let user = app.user("hub@example.org").await;
    sqlx::query("UPDATE accounts SET github_user_id = 4242, password_hash = NULL WHERE id = $1")
        .bind(user.id.0)
        .execute(&app.db.admin)
        .await
        .unwrap();
    let wrong = user
        .client
        .delete_with(
            "/api/v1/account",
            json!({"confirm_email": "other@example.org"}),
        )
        .await;
    assert_eq!(wrong.status, 400, "{}", wrong.text);
    let ok = user
        .client
        .delete_with(
            "/api/v1/account",
            json!({"confirm_email": "HUB@example.org"}),
        )
        .await;
    assert_eq!(ok.status, 204, "{}", ok.text);
    assert_eq!(app.count("SELECT count(*) FROM accounts").await, 0);
}

#[tokio::test]
async fn one_account_cannot_delete_another_accounts_rows() {
    let app = TestApp::new().await;
    let a = app.user("a@example.org").await;
    let b = app.user("b@example.org").await;
    let pa = a.create_project("A project").await;
    // B, signed in, cannot touch A's project through the erasure policies.
    let mut tx = app.db.app.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.account_id', $1, true)")
        .bind(b.id.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('app.erasing_account', $1, true)")
        .bind(b.id.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let removed = sqlx::query("DELETE FROM projects WHERE id = $1::uuid")
        .bind(&pa)
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(removed, 0);
    let removed = sqlx::query("DELETE FROM project_members WHERE account_id = $1")
        .bind(a.id.0)
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(removed, 0);
    tx.rollback().await.unwrap();
    assert_eq!(app.count("SELECT count(*) FROM projects").await, 1);
}

#[tokio::test]
async fn without_mail_password_reset_is_unavailable_but_signup_works() {
    let app = TestApp::builder().no_mail().build().await;
    let client = app.client();
    let resp = client
        .post(
            "/api/v1/auth/signup",
            json!({"email": "nomail@example.org", "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    assert_eq!(resp.status, 201, "{}", resp.text);
    assert_eq!(resp.body["verification_email_sent"], false);
    assert!(resp.body["session_token"].is_string());
    assert_eq!(
        app.count("SELECT count(*) FROM email_verification_tokens")
            .await,
        0
    );

    let reset = app
        .client()
        .post(
            "/api/v1/auth/password-reset/request",
            json!({"email": "nomail@example.org"}),
        )
        .await;
    assert_eq!(reset.status, 503);
    assert_eq!(reset.error_code(), "mail_unavailable");
    assert_eq!(
        reset.body["error"]["message"],
        "Password reset is not available yet."
    );
    assert_eq!(
        app.count("SELECT count(*) FROM password_reset_tokens")
            .await,
        0
    );
    assert!(app.mailer.sent().is_empty());

    // With mail the same request is accepted.
    let with_mail = TestApp::new().await;
    let ok = with_mail
        .client()
        .post(
            "/api/v1/auth/password-reset/request",
            json!({"email": "nobody@example.org"}),
        )
        .await;
    assert_eq!(ok.status, 202);
}

#[tokio::test]
async fn an_allowlist_makes_sign_up_invite_only() {
    let app = TestApp::builder()
        .config(|c| c.signup_allowlist = vec!["invited@example.org".to_owned()])
        .build()
        .await;
    let denied = app
        .client()
        .post(
            "/api/v1/auth/signup",
            json!({"email": "stranger@example.org", "password": GOOD_PASSWORD}),
        )
        .await;
    assert_eq!(denied.status, 403);
    assert_eq!(denied.error_code(), "signup_closed");
    assert_eq!(
        denied.body["error"]["message"],
        "Sign-up is invite-only for now."
    );
    assert_eq!(app.count("SELECT count(*) FROM accounts").await, 0);
    let ok = app
        .client()
        .post(
            "/api/v1/auth/signup",
            json!({"email": "Invited@Example.org", "password": GOOD_PASSWORD}),
        )
        .await;
    assert_eq!(ok.status, 201, "{}", ok.text);
    // Existing accounts keep signing in.
    let again = app
        .client()
        .post(
            "/api/v1/auth/signin",
            json!({"email": "invited@example.org", "password": GOOD_PASSWORD}),
        )
        .await;
    assert_eq!(again.status, 200);
}

#[tokio::test]
async fn sign_out_ends_the_bearer_session_and_the_cookie_session() {
    let app = TestApp::new().await;
    // Client A holds a cookie session (from sign-up) and a second, token-only session.
    let (client, cookie_session_token, _) = signup_token(&app, "both@example.org").await;
    let cookie = client.cookie("hf_session").unwrap();
    assert_eq!(cookie, cookie_session_token);
    let other = app.client();
    let r = other
        .post(
            "/api/v1/auth/signin",
            json!({"email": "both@example.org", "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    let bearer_token = r.body["session_token"].as_str().unwrap().to_owned();
    let third = app.client();
    let r = third
        .post(
            "/api/v1/auth/signin",
            json!({"email": "both@example.org", "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    let untouched = r.body["session_token"].as_str().unwrap().to_owned();

    // One request sends both. Both sessions end. The third stays.
    let value = format!("Bearer {bearer_token}");
    let out = client
        .send(
            "POST",
            "/api/v1/auth/signout",
            None,
            &[("authorization", value.as_str())],
        )
        .await;
    assert_eq!(out.status, 204);
    let probe = app.client();
    for dead in [&cookie, &bearer_token] {
        assert_eq!(
            probe
                .bearer("GET", "/api/v1/auth/me", dead, None)
                .await
                .status,
            401
        );
    }
    assert_eq!(
        probe
            .bearer("GET", "/api/v1/auth/me", &untouched, None)
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn configured_link_templates_reach_the_mails() {
    let app = TestApp::builder()
        .config(|c| {
            c.reset_link_template = Some("https://example.org/setup/?reset_token={token}".into());
            c.verify_link_template = Some("https://example.org/setup/?verify_token={token}".into());
        })
        .build()
        .await;
    app.client()
        .post(
            "/api/v1/auth/signup",
            json!({"email": "links@example.org", "password": GOOD_PASSWORD}),
        )
        .await;
    let verify = app.mailer.last_to("links@example.org").unwrap();
    assert!(
        verify
            .text
            .contains("https://example.org/setup/?verify_token="),
        "{}",
        verify.text
    );
    assert!(!verify.text.contains("?token="));
    app.client()
        .post(
            "/api/v1/auth/password-reset/request",
            json!({"email": "links@example.org"}),
        )
        .await;
    let mut reset = None;
    for _ in 0..100 {
        reset = app
            .mailer
            .last_to("links@example.org")
            .filter(|m| m.subject.contains("Reset"));
        if reset.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let reset = reset.expect("reset mail");
    assert!(
        reset
            .text
            .contains("https://example.org/setup/?reset_token="),
        "{}",
        reset.text
    );
    assert!(!reset.text.contains("?token="));
}

#[tokio::test]
async fn the_profile_changes_its_name_and_colour_and_nothing_else() {
    let app = TestApp::new().await;
    let (client, token, id) = signup_token(&app, "profile@example.org").await;
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert_eq!(me.body["account"]["display_name"], "profile");
    assert!(me.body["account"]["avatar_color"].is_null());

    let patch = |body| {
        let client = &client;
        let token = token.clone();
        async move { client.bearer("PATCH", "/api/v1/account/profile", &token, Some(body)).await }
    };

    // Both fields at once. The colour is a palette name in any case.
    let resp = patch(json!({"display_name": "  Field Marshal  ", "avatar_color": " Teal "})).await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["account"]["id"], id.as_str());
    assert_eq!(resp.body["account"]["display_name"], "Field Marshal");
    assert_eq!(resp.body["account"]["avatar_color"], "teal");

    // A field left out stays. Null clears the colour. An empty name goes back to the default.
    let resp = patch(json!({"avatar_color": "purple"})).await;
    assert_eq!(resp.body["account"]["display_name"], "Field Marshal");
    assert_eq!(resp.body["account"]["avatar_color"], "purple");
    let resp = patch(json!({"avatar_color": null})).await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert!(resp.body["account"]["avatar_color"].is_null());
    let resp = patch(json!({"display_name": "   "})).await;
    assert_eq!(resp.body["account"]["display_name"], "profile");

    // What is stored is what /auth/me and the export show.
    patch(json!({"display_name": "Kim", "avatar_color": "amber"})).await;
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert_eq!(me.body["account"]["display_name"], "Kim");
    assert_eq!(me.body["account"]["avatar_color"], "amber");
    let export = client.bearer("GET", "/api/v1/account/export", &token, None).await;
    assert_eq!(export.status, 200, "{}", export.text);
    assert!(export.text.contains("amber"), "{}", export.text);

    // Refusals change nothing.
    for (body, field) in [
        (json!({"avatar_color": "#ff0000"}), "avatar_color"),
        (json!({"avatar_color": "chartreuse"}), "avatar_color"),
        (json!({"display_name": "x".repeat(81)}), "display_name"),
    ] {
        let resp = patch(body).await;
        assert_eq!(resp.status, 400, "{}", resp.text);
        assert_eq!(resp.body["error"]["affected_ids"]["field"], field, "{}", resp.text);
    }
    let resp = patch(json!({"email": "other@example.org"})).await;
    assert_eq!(resp.status, 400, "unknown fields are refused: {}", resp.text);
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert_eq!(me.body["account"]["display_name"], "Kim");
    assert_eq!(me.body["account"]["avatar_color"], "amber");
    assert_eq!(me.body["account"]["email"], "profile@example.org");

    // Signed out, nothing changes. Another account's profile is untouched.
    let stranger = app.client();
    let resp = stranger
        .send("PATCH", "/api/v1/account/profile", Some(json!({"display_name": "x"})), &[])
        .await;
    assert_eq!(resp.status, 401);
    let (other, other_token, _) = signup_token(&app, "other-profile@example.org").await;
    let theirs = other.bearer("GET", "/api/v1/auth/me", &other_token, None).await;
    assert_eq!(theirs.body["account"]["display_name"], "other-profile");
    assert!(theirs.body["account"]["avatar_color"].is_null());
}
