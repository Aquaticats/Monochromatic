//! What:
//!  Positive and negative controls for the connection-listening rule.
//! Why:
//!  Every listener API must be named outside tests,
//!  while comments,
//!  strings and tests produce no finding,
//!  and the configured allow list suppresses only named files and reports dead entries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('rust/only-the-library-takes-connections', () => { /* listener APIs, tests, allow list */ });
//! ```

/// Import the actual rule and its identifier.
use super::{
    RULE,
    check_only_the_library_takes_connections,
};
/// Import the finding shape.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the shared invocation fixture helpers.
use crate::run_test_support::{
    codes,
    records,
    run,
    write,
};
/// Import typed settings for selection controls.
use crate::rust_rule_settings::{
    ConnectionAllow,
    ConnectionRule,
    RustRuleSettings,
    rust_rule_settings,
};
/// Import the retained source context.
use crate::rust_source::RustSource;
/// Import the disposable fixture folder.
use crate::test_fs::Fixture;
/// Import the exact JSONC parser.
use monochromatic_jsonc_edit::{
    JsoncValue,
    parse_jsonc,
};
/// Import the exact parser interface so fixtures contain real Rust syntax.
use ra_ap_syntax::{
    Edition,
    Parse,
    SourceFile,
};

/// Parse one fixture under a chosen filename and return the rule's findings.
fn check_as(
    filename: &str,
    source: &str,
) -> Vec<Diagnostic> {
    let parsed: Parse<SourceFile> = SourceFile::parse(source, Edition::CURRENT);
    assert!(parsed.errors().is_empty(), "fixture must parse: {source}");
    let context: RustSource = RustSource::new(String::from(filename), String::from(source));
    return check_only_the_library_takes_connections(&context, Severity::Error);
}

/// Parse a fixture as an ordinary source file.
fn check(source: &str) -> Vec<Diagnostic> {
    return check_as("src/thing.rs", source);
}

/// Read one rule setting from a JSONC fixture.
fn settings(source: &str) -> RustRuleSettings {
    let value: JsoncValue = parse_jsonc(source).expect("JSONC fixture");
    return rust_rule_settings(&value).expect("valid rule settings");
}

/// Every standard,
/// Tokio,
/// rustix,
/// libc,
/// Wayland,
/// Windows and D-Bus listener call is reported with the library and decision named in its message.
#[test]
fn every_listener_api_is_reported_with_the_library_and_decision() {
    let sources: [(&str, &str); 12] = [
        (
            "std UNIX listener",
            "fn f() { let _ = std::os::unix::net::UnixListener::bind(\"/tmp/x\"); }",
        ),
        (
            "std TCP listener",
            "fn f() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); }",
        ),
        (
            "Tokio TCP listener",
            "async fn f() { let _ = tokio::net::TcpListener::bind(\"127.0.0.1:0\").await; }",
        ),
        (
            "Tokio UNIX listener from a descriptor",
            "fn f(fd: std::os::fd::OwnedFd) { let _ = tokio::net::UnixListener::from_std(fd); }",
        ),
        (
            "rustix listen",
            "use rustix::net::listen; fn f(fd: &rustix::fd::OwnedFd) { let _ = listen(fd, 16); }",
        ),
        (
            "libc listen",
            "fn f(fd: i32) { let _ = unsafe { libc::listen(fd, 16) }; }",
        ),
        (
            "rustix qualified listen",
            "fn f(fd: &rustix::fd::OwnedFd) { let _ = rustix::net::listen(fd, 16); }",
        ),
        (
            "Windows named pipe creation",
            "fn f() { let _ = CreateNamedPipeW(); }",
        ),
        (
            "Windows named pipe accept",
            "fn f(h: i32) { let _ = windows::Win32::System::Pipes::ConnectNamedPipe(h); }",
        ),
        (
            "Wayland listening socket",
            "fn f() { let _ = ListeningSocketSource::new_auto(); }",
        ),
        (
            "D-Bus object serving",
            "fn f(builder: Builder) { let _ = builder.serve_at(\"/x\", thing); }",
        ),
        (
            "Tokio socket listen",
            "fn f(mut socket: TcpSocket) { let _ = socket.listen(128); }",
        ),
    ];
    for (name, source) in sources {
        let findings: Vec<Diagnostic> = check(source);
        assert!(!findings.is_empty(), "{name}");
        for finding in findings {
            assert_eq!(finding.code, RULE, "{name}");
            assert_eq!(finding.severity, Severity::Error, "{name}");
            assert!(
                finding
                    .message
                    .contains("package/connection-between-a-client-and-its-server"),
                "{name}: {}",
                finding.message
            );
            assert!(
                finding
                    .message
                    .contains("doc/decision/no-server-of-ours-may-stop-taking-connections.md"),
                "{name}: {}",
                finding.message
            );
        }
    }
}

/// Comments,
/// strings and calls that use the shared library or client connections are not findings.
#[test]
fn comments_strings_and_library_and_client_calls_are_not_findings() {
    let source: &str = r#"
fn f(address: &Address) {
    // std::net::TcpListener::bind("127.0.0.1:0")
    /* libc::listen(fd, 16); */
    let _ = "UnixListener::bind(path)";
    let _ = connection::listen(address);
    let _ = std::net::TcpStream::connect("127.0.0.1:0");
    let _ = something.listen();
}
"#;
    assert!(check(source).is_empty());
}

/// Test builds,
/// test functions and sidecar files are outside the rule.
#[test]
fn test_builds_and_sidecar_files_are_not_findings() {
    for source in [
        "#[cfg(test)]\nmod tests { fn t() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); } }",
        "#[test]\nfn t() { let _ = std::os::unix::net::UnixListener::bind(\"/tmp/x\"); }",
        "#[tokio::test]\nasync fn t() { let _ = tokio::net::TcpListener::bind(\"127.0.0.1:0\").await; }",
    ] {
        assert!(check(source).is_empty(), "{source}");
    }
    let listener: &str = "fn f() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); }";
    for filename in [
        "src/thing_tests.rs",
        "src/tests.rs",
        "tests/api.rs",
        "package/tests/support/mod.rs",
        "src\\thing_tests.rs",
    ] {
        assert!(check_as(filename, listener).is_empty(), "{filename}");
    }
}

/// The rule takes a severity and a list of files or packages with their reasons.
#[test]
fn the_rule_carries_its_severity_and_allow_entries() {
    assert_eq!(
        settings(r#"{"rust/only-the-library-takes-connections":{"severity":"off"}}"#)
            .only_the_library_takes_connections,
        None
    );
    let selected: RustRuleSettings = settings(
        r#"{"rust/only-the-library-takes-connections":{"severity":"warn","allow":[{"path":"package/a","reason":"the shared library"}]}}"#,
    );
    assert_eq!(
        selected.only_the_library_takes_connections,
        Some(ConnectionRule {
            severity: Severity::Warn,
            allow: vec![ConnectionAllow {
                path: String::from("package/a"),
                reason: String::from("the shared library"),
            }],
        })
    );
}

/// Invalid allow entries are configuration errors.
#[test]
fn invalid_allow_entries_are_refused() {
    for source in [
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":"a"}}"#,
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":[{}]}}"#,
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":[{"path":"a"}]}}"#,
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":[{"reason":"r"}]}}"#,
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":[{"path":"","reason":"r"}]}}"#,
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":[{"path":"a","reason":""}]}}"#,
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":[{"path":"a","reason":"r","extra":1}]}}"#,
        r#"{"rust/only-the-library-takes-connections":{"severity":"error","allow":[{"path":"a","reason":"r"},{"path":"a","reason":"again"}]}}"#,
    ] {
        let value: JsoncValue = parse_jsonc(source).expect("JSONC fixture");
        assert!(rust_rule_settings(&value).is_err(), "{source}");
    }
}

/// An allowed file or package suppresses its listener findings,
/// and an entry that matches no listener in this run is reported.
#[test]
fn allow_entries_suppress_listeners_and_report_dead_entries() {
    let fixture: Fixture = Fixture::new();
    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        r#"[{ "files": ["**/*.rs"], "rules": { "rust/only-the-library-takes-connections": { "severity": "error", "allow": [{ "path": "src/allowed.rs", "reason": "the shared library" }] } } }]"#,
    );
    write(
        &fixture.path,
        "src/allowed.rs",
        "fn f() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); }\n",
    );
    let clean = run(&fixture.path, &[], "");
    assert_eq!(clean.exit_code, 0, "{}", clean.stdout);
    assert_eq!(clean.stdout, "");

    write(&fixture.path, "src/allowed.rs", "fn f() {}\n");
    let dead = run(&fixture.path, &[], "");
    assert_eq!(dead.exit_code, 1);
    let found: Vec<serde_json::Value> = records(dead.stdout.as_str());
    assert_eq!(codes(dead.stdout.as_str()), [String::from(RULE)]);
    assert!(
        found[0]["message"]
            .as_str()
            .expect("message")
            .contains("src/allowed.rs")
    );

    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        r#"[{ "files": ["**/*.rs"], "rules": { "rust/only-the-library-takes-connections": { "severity": "error", "allow": [{ "path": "src/missing.rs", "reason": "the shared library" }] } } }]"#,
    );
    let missing = run(&fixture.path, &[], "");
    assert_eq!(missing.exit_code, 1, "{}", missing.stdout);
    let missing_found: Vec<serde_json::Value> = records(missing.stdout.as_str());
    assert_eq!(codes(missing.stdout.as_str()), [String::from(RULE)]);
    assert!(
        missing_found[0]["message"]
            .as_str()
            .expect("message")
            .contains("src/missing.rs")
    );
    assert!(
        missing_found[0]["message"]
            .as_str()
            .expect("message")
            .contains("the shared library")
    );
}

/// An unallowed listener beside an allowed file is still reported.
#[test]
fn an_unallowed_listener_is_still_reported() {
    let fixture: Fixture = Fixture::new();
    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        r#"[{ "files": ["**/*.rs"], "rules": { "rust/only-the-library-takes-connections": { "severity": "error", "allow": [{ "path": "src/allowed.rs", "reason": "the shared library" }] } } }]"#,
    );
    write(
        &fixture.path,
        "src/allowed.rs",
        "fn f() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); }\n",
    );
    write(
        &fixture.path,
        "src/other.rs",
        "fn f() { let _ = std::net::UnixListener::bind(\"/tmp/x\"); }\n",
    );
    let output = run(&fixture.path, &[], "");
    assert_eq!(output.exit_code, 1);
    assert_eq!(codes(output.stdout.as_str()), [String::from(RULE)]);
    let found: Vec<serde_json::Value> = records(output.stdout.as_str());
    assert_eq!(found[0]["filename"], "src/other.rs");
}

/// A file module declared under a test configuration is test code and no finding.
#[test]
fn a_module_declared_for_tests_is_not_a_finding() {
    let fixture: Fixture = Fixture::new();
    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        r#"[{ "files": ["**/*.rs"], "rules": { "rust/only-the-library-takes-connections": { "severity": "error" } } }]"#,
    );
    write(&fixture.path, "src/lib.rs", "#[cfg(test)]\nmod helper;\n");
    write(
        &fixture.path,
        "src/helper.rs",
        "fn f() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); }\n",
    );
    let output = run(&fixture.path, &[], "");
    assert_eq!(output.exit_code, 0, "{}", output.stdout);
    assert_eq!(output.stdout, "");
}
