use jinxxy_cli::auth;

#[test]
fn empty_and_invalid_keys_are_rejected() {
    assert!(auth::validate_key("").is_err());
    assert!(auth::validate_key("  ").is_err());
    assert!(auth::validate_key("key\nwith-newline").is_err());
    assert!(auth::validate_key("test-key").is_ok());
}

#[test]
#[cfg_attr(not(windows), ignore = "requires an unlocked credential store")]
fn credential_store_saves_loads_and_removes_the_key() {
    use httpmock::MockServer;
    use jinxxy_api::Method;
    use jinxxy_cli::{
        api::{Api, Request},
        auth,
    };
    use keyring::Entry;
    use serde_json::json;
    use std::time::{SystemTime, UNIX_EPOCH};

    // A unique test entry leaves the user's saved credential untouched.
    let user = format!(
        "test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let entry = Entry::new("jinxxy-cli-tests", &user).unwrap();
    struct Cleanup(Entry);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = self.0.delete_credential();
        }
    }
    let cleanup = Cleanup(entry);
    let entry = &cleanup.0;
    assert_eq!(
        auth::status(None, entry).unwrap(),
        json!({ "source": "none" })
    );
    assert!(
        auth::resolve_key(None, entry)
            .unwrap_err()
            .to_string()
            .contains("jinxxy auth login")
    );
    auth::save_key(entry, "stored-test-key").unwrap();
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "another_process_reads_the_saved_key"])
        .env("JINXXY_TEST_CREDENTIAL_NAME", &user)
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
    let reopened = Entry::new("jinxxy-cli-tests", &user).unwrap();
    assert_eq!(
        auth::resolve_key(None, &reopened).unwrap(),
        "stored-test-key"
    );
    assert_eq!(
        auth::status(None, entry).unwrap(),
        json!({ "source": "saved" })
    );
    assert_eq!(
        auth::resolve_key(Some("environment-key".into()), entry).unwrap(),
        "environment-key"
    );
    assert!(auth::resolve_key(Some(String::new()), entry).is_err());

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method("GET")
            .path("/v1/me")
            .header("x-api-key", "stored-test-key");
        then.status(200).json_body(json!({ "id": "123" }));
    });
    let key = auth::resolve_key(None, &reopened).unwrap();
    Api::with_base_url(&key, &server.url("/v1"))
        .unwrap()
        .execute(Request::new(Method::GET, &["me"]))
        .unwrap();
    mock.assert_calls(1);
    auth::save_key(entry, "replacement-key").unwrap();
    assert_eq!(auth::resolve_key(None, entry).unwrap(), "replacement-key");
    assert!(auth::logout(entry).unwrap());
    assert!(!auth::logout(entry).unwrap());
    assert_eq!(
        auth::status(None, entry).unwrap(),
        json!({ "source": "none" })
    );
}

#[test]
fn another_process_reads_the_saved_key() {
    let Ok(user) = std::env::var("JINXXY_TEST_CREDENTIAL_NAME") else {
        return;
    };
    let entry = keyring::Entry::new("jinxxy-cli-tests", &user).unwrap();
    assert_eq!(auth::resolve_key(None, &entry).unwrap(), "stored-test-key");
}
