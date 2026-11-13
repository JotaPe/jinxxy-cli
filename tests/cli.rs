use clap::{CommandFactory, Parser};
use httpmock::MockServer;
use jinxxy_cli::{
    api::{Api, Request},
    cli::Cli,
    output::{Color, Output},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, process::Command};

fn request_from_args(args: &[&str]) -> Request {
    Cli::try_parse_from(std::iter::once("jinxxy").chain(args.iter().copied()))
        .unwrap()
        .command
        .request()
        .unwrap()
}

const OPERATION_CASES: &[(&[&str], &str)] = &[
    (&["me"], "/me"),
    (&["products", "list"], "/products"),
    (&["products", "get", "123"], "/products/{id}"),
    (&["orders", "list"], "/orders"),
    (&["orders", "get", "123"], "/orders/{id}"),
    (&["licenses", "list"], "/licenses"),
    (&["licenses", "get", "123"], "/licenses/{id}"),
    (
        &["activations", "list", "123"],
        "/licenses/{id}/activations",
    ),
    (
        &["activations", "get", "123", "456"],
        "/licenses/{id}/activations/{activation_id}",
    ),
    (
        &["activations", "create", "123", "--description", "APP:FLAG"],
        "/licenses/{id}/activations",
    ),
    (
        &["activations", "delete", "123", "456"],
        "/licenses/{id}/activations/{activation_id}",
    ),
    (&["customers", "list"], "/customers"),
    (&["customers", "get", "123"], "/customers/{id}"),
    (&["discount-codes", "list"], "/discount_codes"),
    (&["discount-codes", "get", "123"], "/discount_codes/{id}"),
    (
        &[
            "discount-codes",
            "create",
            "--name",
            "Sale",
            "--code",
            "SALE",
            "--type",
            "PERCENTAGE",
            "--amount",
            "10",
            "--scope",
            "STORE",
        ],
        "/discount_codes",
    ),
    (
        &["discount-codes", "update", "123", "--name", "New name"],
        "/discount_codes/{id}",
    ),
    (&["discount-codes", "delete", "123"], "/discount_codes/{id}"),
];

#[test]
fn clap_configuration_is_valid() {
    Cli::command().debug_assert();
}

#[test]
fn every_api_operation_has_a_command() {
    let schema: Value =
        serde_json::from_str(include_str!("../jinxxy-openapi-13-10-2026.json")).unwrap();
    let schema_operations: BTreeSet<_> = schema["paths"]
        .as_object()
        .unwrap()
        .iter()
        .flat_map(|(path, methods)| {
            methods
                .as_object()
                .unwrap()
                .keys()
                .map(move |method| format!("{} {path}", method.to_uppercase()))
        })
        .collect();
    let mut command_operations = BTreeSet::new();
    let server = MockServer::start();
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    for &(args, path) in OPERATION_CASES {
        let api_request = request_from_args(args);
        let operation = format!("{} {path}", api_request.method);
        command_operations.insert(operation.clone());
        let operation_schema = &schema["paths"][path][api_request.method.as_str().to_lowercase()];
        assert!(operation_schema.is_object(), "{operation}");
        if let Some(body) = &api_request.body {
            let required = &operation_schema["requestBody"]["content"]["application/json"]["schema"]
                ["required"];
            if let Some(required) = required.as_array() {
                for name in required {
                    assert!(
                        body.get(name.as_str().unwrap()).is_some(),
                        "{operation}: {name}"
                    );
                }
            }
        }
        let request_path = format!(
            "/v1{}",
            path.replace("{id}", "123")
                .replace("{activation_id}", "456")
        );
        let mock = server.mock(|when, then| {
            let when = when
                .method(api_request.method.as_str())
                .path(&request_path)
                .header("x-api-key", "test-key")
                .header("accept", "application/json");
            if let Some(body) = &api_request.body {
                when.header("content-type", "application/json")
                    .json_body(body.clone());
            } else {
                when.header_missing("content-type");
            }
            then.status(200).json_body(json!({ "id": "123" }));
        });
        assert_eq!(api.execute(api_request).unwrap(), json!({ "id": "123" }));
        mock.assert_calls(1);
    }
    assert_eq!(command_operations, schema_operations);
}

#[test]
fn license_filters_keep_values_and_skip_missing_fields() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method("GET")
            .path("/v1/licenses")
            .query_param("key", "a+b & c")
            .query_param("short_key", "ABC-123")
            .query_param("page", "2")
            .query_param("limit", "10")
            .query_param("sort_field", "short_key")
            .query_param("sort_order", "desc")
            .query_param_missing("search_query");
        then.status(200).json_body(json!({ "results": [] }));
    });
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    api.execute(request_from_args(&[
        "licenses",
        "list",
        "--key",
        "a+b & c",
        "--short-key",
        "ABC-123",
        "--page",
        "2",
        "--limit",
        "10",
        "--sort-field",
        "short_key",
        "--sort-order",
        "desc",
    ]))
    .unwrap();
    mock.assert();
}

#[test]
fn special_characters_in_an_id_stay_in_one_path_part() {
    let server = MockServer::start();
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    let mock = server.mock(|when, then| {
        when.method("GET").path("/v1/products/a%2Fb%3Fc");
        then.status(200).json_body(json!({ "id": "a/b?c" }));
    });
    api.execute(request_from_args(&["products", "get", "a/b?c"]))
        .unwrap();
    mock.assert();
}

#[test]
fn discount_updates_send_null_and_skip_missing_fields() {
    let api_request = request_from_args(&[
        "discount-codes",
        "update",
        "123",
        "--use-limit",
        "null",
        "--expires-at",
        "null",
    ]);
    assert_eq!(
        api_request.body.unwrap(),
        json!({ "use_limit": null, "expires_at": null })
    );
}

#[test]
fn discount_updates_keep_the_expiration_date() {
    let api_request = request_from_args(&[
        "discount-codes",
        "update",
        "123",
        "--expires-at",
        "2026-12-31T23:59:59Z",
    ]);
    assert_eq!(
        api_request.body.unwrap(),
        json!({ "expires_at": "2026-12-31T23:59:59Z" })
    );
}

#[test]
fn invalid_arguments_fail_before_a_request() {
    let invalid_arguments: &[&[&str]] = &[
        &["products", "get"],
        &["products", "get", ".."],
        &["products", "list", "--page", "0"],
        &["products", "list", "--limit", "1.5"],
        &["licenses", "list", "--sort-field", "updated_at"],
        &["products", "list", "--unknown"],
        &["discount-codes", "create"],
        &["discount-codes", "update", "123"],
        &["discount-codes", "update", "123", "--amount", "0"],
        &[
            "discount-codes",
            "update",
            "123",
            "--expires-at",
            "not-a-date",
        ],
        &["discount-codes", "update", "123", "--use-limit", "-1"],
    ];
    for args in invalid_arguments {
        assert!(
            Cli::try_parse_from(std::iter::once("jinxxy").chain(args.iter().copied())).is_err(),
            "{args:?}"
        );
    }
}

#[test]
fn api_errors_include_request_details_and_do_not_retry() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method("GET").path("/v1/me");
        then.status(429)
            .header("x-request-id", "req-1")
            .header("retry-after", "45")
            .header("x-ratelimit-reset", "1704067260")
            .json_body(json!({ "code": "RATE_LIMIT_EXCEEDED" }));
    });
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    let error = api
        .execute(request_from_args(&["me"]))
        .unwrap_err()
        .to_string();
    let error: Value = serde_json::from_str(&error).unwrap();
    assert_eq!(error["status"], 429);
    assert_eq!(error["request_id"], "req-1");
    assert_eq!(error["retry_after"], "45");
    assert_eq!(error["rate_limit_reset"], "1704067260");
    mock.assert_calls(1);
}

#[test]
fn an_empty_success_response_returns_a_success_flag() {
    let server = MockServer::start();
    let empty_response = server.mock(|when, then| {
        when.method("DELETE").path("/v1/discount_codes/123");
        then.status(204);
    });
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    assert_eq!(
        api.execute(request_from_args(&["discount-codes", "delete", "123"]))
            .unwrap(),
        json!({ "success": true })
    );
    empty_response.assert();
}

#[test]
fn an_error_response_can_contain_plain_text() {
    let server = MockServer::start();
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    let unauthorized_response = server.mock(|when, then| {
        when.path("/v1/me");
        then.status(401).body("Unauthorized");
    });
    let error = api
        .execute(request_from_args(&["me"]))
        .unwrap_err()
        .to_string();
    assert!(error.contains("401") && error.contains("Unauthorized"));
    unauthorized_response.assert();
}

#[test]
fn a_success_response_must_contain_valid_json() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method("GET").path("/v1/me");
        then.status(200).body("not JSON");
    });
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    let error = api.execute(request_from_args(&["me"])).unwrap_err();
    assert!(error.to_string().contains("Jinxxy returned invalid JSON."));
    mock.assert_calls(1);
}

#[test]
fn responses_larger_than_ten_megabytes_are_not_truncated() {
    let server = MockServer::start();
    let data = json!({ "description": "a".repeat(10 * 1024 * 1024 + 1) });
    let mock = server.mock(|when, then| {
        when.method("GET").path("/v1/products/123");
        then.status(200).json_body(data.clone());
    });
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    assert_eq!(
        api.execute(request_from_args(&["products", "get", "123"]))
            .unwrap(),
        data
    );
    mock.assert_calls(1);
}

#[test]
fn connection_errors_do_not_expose_the_key_or_request_url() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    drop(listener);
    let api = Api::with_base_url("private-api-key", &url).unwrap();
    let error = api
        .execute(request_from_args(&[
            "licenses",
            "list",
            "--key",
            "private-license-key",
        ]))
        .unwrap_err();
    let message = format!("{error:#}");
    assert!(message.contains("The request failed to reach the Jinxxy API"));
    for private in ["private-api-key", "private-license-key", &url] {
        assert!(!message.contains(private));
    }
}

#[test]
fn a_redirect_returns_an_error_without_a_second_request() {
    let server = MockServer::start();
    let redirect = server.mock(|when, then| {
        when.method("GET").path("/v1/me");
        then.status(302)
            .header("location", server.url("/redirected"));
    });
    let destination = server.mock(|when, then| {
        when.method("GET").path("/redirected");
        then.status(200).json_body(json!({ "id": "123" }));
    });
    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    let error = api
        .execute(request_from_args(&["me"]))
        .unwrap_err()
        .to_string();
    let error: Value = serde_json::from_str(&error).unwrap();
    assert_eq!(error["status"], 302);
    redirect.assert_calls(1);
    destination.assert_calls(0);
}

#[test]
fn help_succeeds_without_an_api_key() {
    let binary = env!("CARGO_BIN_EXE_jinxxy");
    let help = Command::new(binary)
        .arg("--help")
        .env_remove("JINXXY_API_KEY")
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .contains("discount-codes")
    );
    assert!(help.stderr.is_empty());
}

#[test]
fn auth_status_reports_an_environment_override_without_printing_the_key() {
    let binary = env!("CARGO_BIN_EXE_jinxxy");
    let status = Command::new(binary)
        .args(["auth", "status"])
        .env("JINXXY_API_KEY", "private-test-key")
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/jinxxy-no-session-bus",
        )
        .output()
        .unwrap();
    assert!(status.status.success());
    assert!(status.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&status.stdout).unwrap(),
        json!({ "source": "environment" })
    );
}

#[test]
fn json_output_is_compact_by_default_and_pretty_with_either_global_flag() {
    let cases: &[(&[&str], &str)] = &[
        (&["auth", "status"], "{\"source\":\"environment\"}\n"),
        (
            &["--pretty-print", "auth", "status"],
            "{\n  \"source\": \"environment\"\n}\n",
        ),
        (
            &["auth", "status", "--pretty-print"],
            "{\n  \"source\": \"environment\"\n}\n",
        ),
        (
            &["--pp", "auth", "status"],
            "{\n  \"source\": \"environment\"\n}\n",
        ),
        (
            &["auth", "status", "--pp"],
            "{\n  \"source\": \"environment\"\n}\n",
        ),
    ];
    for (args, expected) in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_jinxxy"))
            .args(*args)
            .env("JINXXY_API_KEY", "private-test-key")
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}");
        assert!(output.stderr.is_empty());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            *expected,
            "{args:?}"
        );
    }
}

#[test]
fn output_formats_work_before_and_after_commands() {
    for format in ["json", "json5", "cbor"] {
        for args in [
            vec!["--output", format, "auth", "status"],
            vec!["auth", "--output", format, "status"],
            vec!["auth", "status", "--output", format],
            vec!["--pp", "auth", "status", "--output", format],
            vec!["--output", format, "auth", "status", "--pretty-print"],
        ] {
            let output = Command::new(env!("CARGO_BIN_EXE_jinxxy"))
                .args(&args)
                .env("JINXXY_API_KEY", "private-test-key")
                .output()
                .unwrap();
            assert!(output.status.success(), "{args:?}");
            assert!(output.stderr.is_empty(), "{args:?}");
            let value: Value = match format {
                "cbor" => {
                    assert_eq!(output.stdout, b"\xa1\x66source\x6benvironment");
                    ciborium::from_reader(output.stdout.as_slice()).unwrap()
                }
                "json5" => {
                    let text = String::from_utf8(output.stdout).unwrap();
                    let expected = if args.contains(&"--pp") || args.contains(&"--pretty-print") {
                        "{\n  source: \"environment\",\n}\n"
                    } else {
                        "{source:\"environment\",}\n"
                    };
                    assert_eq!(text, expected);
                    json5::from_str(&text).unwrap()
                }
                _ => serde_json::from_slice(&output.stdout).unwrap(),
            };
            assert_eq!(value, json!({ "source": "environment" }), "{args:?}");
        }
    }
}

#[test]
fn compact_json5_keeps_nested_values_and_string_spacing() {
    let value = json!({
        "items": [{ "message": " keep  spaces ", "number": 1.25 }],
        "quoted key": "say \"hello\""
    });
    let mut bytes = Vec::new();
    Output::Json5
        .write(&mut bytes, &value, false, Color::Never)
        .unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    assert_eq!(
        text,
        concat!(
            r#"{items:[{message:" keep  spaces ",number:1.25,},],"quoted key":'say "hello"',}"#,
            "\n"
        )
    );
    assert_eq!(json5::from_str::<Value>(text).unwrap(), value);
}

#[test]
fn pretty_json_colors_follow_the_global_flag() {
    for (args, no_color, colored) in [
        (
            vec!["--color", "always", "auth", "status", "--pp"],
            "",
            true,
        ),
        (
            vec!["auth", "--color", "always", "status", "--pp"],
            "",
            true,
        ),
        (
            vec!["auth", "status", "--pp", "--color", "always"],
            "1",
            true,
        ),
        (
            vec!["--color", "never", "auth", "status", "--pp"],
            "",
            false,
        ),
        (
            vec!["auth", "status", "--pretty-print", "--color", "never"],
            "1",
            false,
        ),
        (vec!["auth", "status", "--pp", "--color", "auto"], "", false),
        (vec!["auth", "status", "--pp"], "1", false),
        (vec!["auth", "status", "--color", "always"], "", false),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_jinxxy"))
            .args(&args)
            .env("JINXXY_API_KEY", "private-test-key")
            .env("NO_COLOR", no_color)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}");
        assert!(output.stderr.is_empty(), "{args:?}");
        assert_eq!(output.stdout.contains(&0x1b), colored, "{args:?}");
        let plain = strip_ansi_escapes::strip(&output.stdout);
        assert_eq!(
            serde_json::from_slice::<Value>(&plain).unwrap(),
            json!({ "source": "environment" })
        );
        let expected = if args.contains(&"--pp") || args.contains(&"--pretty-print") {
            "{\n  \"source\": \"environment\"\n}\n"
        } else {
            "{\"source\":\"environment\"}\n"
        };
        assert_eq!(plain, expected.as_bytes(), "{args:?}");
    }
}

#[test]
fn json5_colors_follow_the_global_flag() {
    for (args, no_color, colored) in [
        (vec!["--color", "always", "auth", "status"], "", false),
        (vec!["auth", "--color", "always", "status"], "", false),
        (vec!["auth", "status", "--color", "always"], "1", false),
        (
            vec!["--pretty-print", "--color", "always", "auth", "status"],
            "",
            true,
        ),
        (
            vec!["auth", "status", "--pp", "--color", "always"],
            "",
            true,
        ),
        (vec!["auth", "status", "--color", "never"], "", false),
        (vec!["auth", "status", "--color", "auto"], "", false),
        (vec!["auth", "status"], "1", false),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_jinxxy"))
            .args(&args)
            .args(["--output", "json5"])
            .env("JINXXY_API_KEY", "private-test-key")
            .env("NO_COLOR", no_color)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty(), "{args:?}");
        assert_eq!(output.stdout.contains(&0x1b), colored, "{args:?}");
        let plain = strip_ansi_escapes::strip(&output.stdout);
        let expected = if args.contains(&"--pp") || args.contains(&"--pretty-print") {
            "{\n  source: \"environment\",\n}\n"
        } else {
            "{source:\"environment\",}\n"
        };
        assert_eq!(plain, expected.as_bytes(), "{args:?}");
        assert_eq!(
            json5::from_str::<Value>(std::str::from_utf8(&plain).unwrap()).unwrap(),
            json!({ "source": "environment" })
        );
    }
}

#[test]
fn colors_preserve_serialized_json_and_json5() {
    let values = [
        json!(null),
        json!([]),
        json!({}),
        json!(-0.0),
        json!("á雪🦊\n\"quoted\"\t\u{1b}[31m"),
        json!({
            "text": "á雪🦊\n\"quoted\"\t\u{1b}[31m",
            "values": [true, false, null, i64::MIN, u64::MAX, 1.25, -0.0],
            "empty": { "array": [], "object": {} }
        }),
    ];
    for value in values {
        for format in [Output::Json, Output::Json5] {
            let mut colored = Vec::new();
            format
                .write(&mut colored, &value, true, Color::Always)
                .unwrap();
            let mut plain = Vec::new();
            format
                .write(&mut plain, &value, true, Color::Never)
                .unwrap();
            assert_eq!(
                strip_ansi_escapes::strip(&colored),
                strip_ansi_escapes::strip(&plain),
                "{format:?}: {value}"
            );
        }
    }
}

#[test]
fn compact_output_stays_plain() {
    let value = json!({
        "text": "á雪🦊\n\"quoted\"\t\u{1b}[31m",
        "values": [true, false, null, i64::MIN, u64::MAX, 1.25, -0.0],
        "empty": { "array": [], "object": {} }
    });
    for format in [Output::Json, Output::Json5, Output::Cbor] {
        let mut forced = Vec::new();
        format
            .write(&mut forced, &value, false, Color::Always)
            .unwrap();
        let mut plain = Vec::new();
        format
            .write(&mut plain, &value, false, Color::Never)
            .unwrap();
        assert_eq!(forced, plain, "{format:?}");
    }
}

#[test]
fn output_formats_preserve_json_values() {
    let values = [
        json!(null),
        json!([]),
        json!({}),
        json!([true, false, 0, i64::MIN, u64::MAX, 1.25]),
        json!({
            "results": [{ "id": "123", "name": "á雪🦊", "optional": null }],
            "page_count": 1,
            "not an identifier": "\"quotes\", 'apostrophes', \\slashes\n\r\t\u{0}\u{1f}\u{2028}\u{2029}",
            "": { "true": false }
        }),
    ];
    for value in values {
        for pretty in [false, true] {
            for format in [Output::Json, Output::Json5, Output::Cbor] {
                let mut bytes = Vec::new();
                format
                    .write(&mut bytes, &value, pretty, Color::Never)
                    .unwrap();
                let decoded: Value = match format {
                    Output::Json => serde_json::from_slice(&bytes).unwrap(),
                    Output::Json5 => json5::from_str(std::str::from_utf8(&bytes).unwrap()).unwrap(),
                    Output::Cbor => {
                        let mut reader = std::io::Cursor::new(&bytes);
                        let decoded = ciborium::from_reader(&mut reader).unwrap();
                        assert_eq!(reader.position() as usize, bytes.len());
                        decoded
                    }
                };
                assert_eq!(decoded, value, "{format:?}, pretty={pretty}");
            }
        }
    }
}

#[test]
fn json5_preserves_negative_zero_for_json_readers() {
    let mut bytes = Vec::new();
    Output::Json5
        .write(&mut bytes, &json!(-0.0), false, Color::Never)
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!(-0.0)
    );
}

#[test]
fn output_errors_keep_stdout_empty() {
    for (args, code, message) in [
        (vec!["me", "--output", "invalid"], 2, "invalid value"),
        (vec!["me", "--output"], 2, "a value is required"),
        (vec!["me", "--color", "invalid"], 2, "invalid value"),
        (vec!["me", "--color"], 2, "a value is required"),
        (vec!["me", "--output", "json5"], 1, "The API key is empty."),
        (vec!["me", "--output", "cbor"], 1, "The API key is empty."),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_jinxxy"))
            .args(&args)
            .env("JINXXY_API_KEY", "")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(
            String::from_utf8(output.stderr).unwrap().contains(message),
            "{args:?}"
        );
    }
}
