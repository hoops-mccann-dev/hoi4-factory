//! The profile picture (upload, type and size checks, owner-only fetch, deletion, export) and
//! preference keys merged one at a time.

mod common;

use common::*;
use serde_json::json;

async fn signup_token(app: &TestApp, email: &str) -> (Client, String) {
    let client = app.client();
    let resp = client
        .post(
            "/api/v1/auth/signup",
            json!({"email": email, "password": GOOD_PASSWORD, "session_token": true}),
        )
        .await;
    assert_eq!(resp.status, 201, "{}", resp.text);
    let token = resp.body["session_token"].as_str().unwrap().to_owned();
    (client, token)
}

/// A minimal still PNG header of the given size. The server reads only the header.
fn png(w: u32, h: u32, animated: bool) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    b.extend_from_slice(&13u32.to_be_bytes());
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    if animated {
        b.extend_from_slice(&8u32.to_be_bytes());
        b.extend_from_slice(b"acTL");
        b.extend_from_slice(&[0; 12]);
    }
    b.extend_from_slice(&4u32.to_be_bytes());
    b.extend_from_slice(b"IDAT");
    b.extend_from_slice(&[1, 2, 3, 4, 0, 0, 0, 0]);
    b
}

#[tokio::test]
async fn a_picture_is_checked_stored_served_to_its_owner_and_deleted() {
    let app = TestApp::new().await;
    let (client, token) = signup_token(&app, "picture@example.org").await;
    let auth = format!("Bearer {token}");
    let h = [("authorization", auth.as_str())];

    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert!(me.body["account"]["picture_version"].is_null());
    let (status, _, _) = client
        .raw("GET", "/api/v1/account/picture", vec![], &h)
        .await;
    assert_eq!(status, 404);

    // The declared type is ignored: an SVG sent as image/png is refused, as are animations,
    // oversized pictures and anything that is not PNG, JPEG or WebP.
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>".to_vec();
    let with_type = [
        ("authorization", auth.as_str()),
        ("content-type", "image/png"),
    ];
    for (body, expected) in [
        (svg, 415),
        (png(256, 256, true), 415),
        (png(4096, 4096, false), 415),
        (b"GIF89a".to_vec(), 415),
        (
            {
                let mut b = png(256, 256, false);
                b.resize(64 * 1024 + 1, 0);
                b
            },
            413,
        ),
    ] {
        let (status, _, bytes) = client
            .raw("PUT", "/api/v1/account/picture", body, &with_type)
            .await;
        assert_eq!(status, expected, "{}", String::from_utf8_lossy(&bytes));
    }
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert!(
        me.body["account"]["picture_version"].is_null(),
        "a refusal stores nothing"
    );

    // A still PNG is stored and served back byte for byte with safe headers.
    let picture = png(256, 256, false);
    let (status, _, bytes) = client
        .raw("PUT", "/api/v1/account/picture", picture.clone(), &h)
        .await;
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
    let put: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let version = put["picture_version"].as_i64().unwrap();
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert_eq!(
        me.body["account"]["picture_version"].as_i64(),
        Some(version)
    );

    let path = format!("/api/v1/account/picture?v={version}");
    let (status, headers, served) = client.raw("GET", &path, vec![], &h).await;
    assert_eq!(status, 200);
    assert_eq!(served, picture);
    assert_eq!(headers["content-type"], "image/png");
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert!(
        headers["cache-control"]
            .to_str()
            .unwrap()
            .contains("immutable")
    );
    assert!(
        headers["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("sandbox")
    );
    let (_, headers, _) = client
        .raw("GET", "/api/v1/account/picture?v=1", vec![], &h)
        .await;
    assert_eq!(
        headers["cache-control"], "private, no-cache",
        "a stale version is not cached"
    );

    // A second upload gets a higher version. Signed out there is nothing to fetch, and another
    // account never sees this picture.
    let (_, _, bytes) = client
        .raw("PUT", "/api/v1/account/picture", png(128, 128, false), &h)
        .await;
    let second: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert!(second["picture_version"].as_i64().unwrap() > version);
    let (status, _, _) = app
        .client()
        .raw("GET", "/api/v1/account/picture", vec![], &[])
        .await;
    assert_eq!(status, 401);
    let (other, other_token) = signup_token(&app, "other-picture@example.org").await;
    let other_auth = format!("Bearer {other_token}");
    let (status, _, _) = other
        .raw(
            "GET",
            "/api/v1/account/picture",
            vec![],
            &[("authorization", other_auth.as_str())],
        )
        .await;
    assert_eq!(status, 404);

    // The export carries it. Delete goes back to the colour avatar.
    let export = client
        .bearer("GET", "/api/v1/account/export", &token, None)
        .await;
    assert_eq!(export.body["picture"]["content_type"], "image/png");
    assert!(
        export.body["picture"]["data_base64"]
            .as_str()
            .unwrap()
            .len()
            > 10
    );
    let (status, _, _) = client
        .raw("DELETE", "/api/v1/account/picture", vec![], &h)
        .await;
    assert_eq!(status, 204);
    let me = client.bearer("GET", "/api/v1/auth/me", &token, None).await;
    assert!(me.body["account"]["picture_version"].is_null());
    let (status, _, _) = client
        .raw("GET", "/api/v1/account/picture", vec![], &h)
        .await;
    assert_eq!(status, 404);

    // Deleting the account removes the picture row too.
    client
        .raw("PUT", "/api/v1/account/picture", png(64, 64, false), &h)
        .await;
    let resp = client
        .bearer(
            "DELETE",
            "/api/v1/account",
            &token,
            Some(json!({"password": GOOD_PASSWORD})),
        )
        .await;
    assert_eq!(resp.status, 204, "{}", resp.text);
    assert_eq!(app.count("SELECT count(*) FROM account_pictures").await, 0);
}

#[tokio::test]
async fn preference_keys_merge_one_at_a_time() {
    let app = TestApp::new().await;
    let (client, token) = signup_token(&app, "prefs@example.org").await;
    let patch = |body| {
        let client = &client;
        let token = token.clone();
        async move {
            client
                .bearer("PATCH", "/api/v1/sync/preferences", &token, Some(body))
                .await
        }
    };

    // Two clients write different keys without reading first: both survive.
    let resp = patch(json!({"set": {"assistant": "claude"}})).await;
    assert_eq!(resp.status, 200, "{}", resp.text);
    assert_eq!(resp.body["version"], 1);
    let resp = patch(json!({"set": {"defaultClient": "codex"}})).await;
    assert_eq!(resp.body["version"], 2);
    assert_eq!(
        resp.body["preferences"],
        json!({"assistant": "claude", "defaultClient": "codex"})
    );

    // Remove and set in one call. A whole-object PUT with the old version now conflicts.
    let resp = patch(json!({"set": {"assistant": "free"}, "remove": ["defaultClient"]})).await;
    assert_eq!(resp.body["preferences"], json!({"assistant": "free"}));
    let put = client
        .bearer(
            "PUT",
            "/api/v1/sync/preferences",
            &token,
            Some(json!({"preferences": {}, "base_version": 2})),
        )
        .await;
    assert_eq!(put.status, 409, "{}", put.text);

    // Bad keys, too many keys and too much data are refused and change nothing.
    for body in [
        json!({"set": {"": 1}}),
        json!({"set": {"has space": 1}}),
        json!({"set": {"x".repeat(65): 1}}),
        json!({"remove": ["bad/key"]}),
    ] {
        let resp = patch(body).await;
        assert_eq!(resp.status, 400, "{}", resp.text);
    }
    let many: serde_json::Map<String, serde_json::Value> =
        (0..101).map(|i| (format!("k{i}"), json!(i))).collect();
    assert_eq!(patch(json!({"set": many})).await.status, 400);
    let big = "x".repeat(70 * 1024);
    assert_eq!(patch(json!({"set": {"big": big}})).await.status, 413);
    let get = client
        .bearer("GET", "/api/v1/sync/preferences", &token, None)
        .await;
    assert_eq!(get.body["preferences"], json!({"assistant": "free"}));
    assert_eq!(get.body["version"], 3);

    // Another account's preferences are separate.
    let (other, other_token) = signup_token(&app, "prefs-other@example.org").await;
    let theirs = other
        .bearer("GET", "/api/v1/sync/preferences", &other_token, None)
        .await;
    assert_eq!(theirs.body["preferences"], json!({}));
}
