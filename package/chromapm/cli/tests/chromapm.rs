//! Exercise the public package manager without relying on any installed tools.
//! A launcher with a record is exercised separately by the launcher suite.

/// File operations for this test's private command directory.
use std::fs;
/// Run the same executable a user would start.
use std::process::Command;

/// An empty project can create and check its lock without network access.
#[test]
fn update_and_offline_install_use_only_the_native_plan_and_lock() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("workspace");
    let home = directory.path().join("home");
    fs::create_dir(&home).expect("home");
    fs::write(
        directory.path().join("chromapm.plan.jsonc"),
        r#"{"schemaVersion":1,"tools":{}}"#,
    )
    .expect("empty plan");
    for args in [
        &["update"][..],
        &["install", "--lockfile-only", "--offline"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &home)
            .current_dir(directory.path())
            .args(args)
            .output()
            .expect("start chromapm");
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let lock =
        fs::read_to_string(directory.path().join("chromapm.lock.json")).expect("native lockfile");
    let parsed: serde_json::Value = serde_json::from_str(&lock).expect("lockfile JSON");
    assert_eq!(parsed["generatedFrom"], "chromapm.plan.jsonc");
}

/// The example is the id of the bootstrap entry in the project lock.
#[test]
fn store_status_help_names_the_native_tool_id() {
    let answer = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .args(["store", "status", "--help"])
        .output()
        .expect("print the usage");
    assert!(answer.status.success());
    let help = String::from_utf8_lossy(&answer.stdout);
    assert!(help.contains("for example chromapm"), "{help}");
}
