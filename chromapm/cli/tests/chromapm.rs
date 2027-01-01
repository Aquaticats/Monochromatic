//! Exercise the public package manager without relying on any installed tools.
//! A launcher with a record is exercised separately by the launcher suite.

use monochromatic_empty_home as _;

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

/// Without `--compile-on-this-computer` the built program starts no `cargo install`,
/// and with it the same row does:
/// the option reaches the installer.
/// The `cargo` on `PATH` is a script that records its arguments and fails.
#[cfg(unix)]
#[test]
fn only_the_compile_option_lets_an_install_start_a_build() {
    /// The execute bits of the stand-in.
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("workspace");
    let home = directory.path().join("home");
    let programs = directory.path().join("programs");
    let calls = directory.path().join("calls");
    fs::create_dir(&home).expect("home");
    fs::create_dir(&programs).expect("programs");
    let cargo = programs.join("cargo");
    fs::write(
        &cargo,
        format!("#!/bin/sh\necho \"$@\" >> '{}'\nexit 1\n", calls.display()),
    )
    .expect("write the stand-in");
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).expect("make it run");
    fs::write(
        directory.path().join("chromapm.plan.jsonc"),
        r#"{"schemaVersion":1,"tools":{"built":{"request":"git:https://git.example.invalid/built@ref:abc123","route":"cargo-git","packageId":"built","bins":["built"]}}}"#,
    )
    .expect("a plan with one row built from source");
    let install = |arguments: &[&str]| {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &programs)
            .current_dir(directory.path())
            .args(arguments)
            .output()
            .expect("start chromapm");
    };
    let without = install(&["install"]);
    let refusal = String::from_utf8_lossy(&without.stdout).to_string()
        + &String::from_utf8_lossy(&without.stderr);
    assert!(refusal.contains("--compile-on-this-computer"), "{refusal}");
    assert!(!calls.exists(), "cargo was started: {refusal}");
    let with = install(&["install", "--compile-on-this-computer"]);
    let said =
        String::from_utf8_lossy(&with.stdout).to_string() + &String::from_utf8_lossy(&with.stderr);
    let started = fs::read_to_string(&calls).unwrap_or_default();
    assert!(started.starts_with("install --git "), "{started:?}: {said}");
}
