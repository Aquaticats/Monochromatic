//! Sidecar tests for the captured refusal-line and Cargo argument cases.

use super::*;
use crate::sidecar_locks_types::LockedPackage;
use serde_json::Value;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/sidecar-lock-checks")
        .join(name);
}

fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> = std::fs::read(fixture_path(name)).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

#[test]
fn refusal_line_matches_the_captured_cases() {
    let fixture: Value = read_fixture_json("pure-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let mut seen: usize = 0;
    for case in cases {
        if case.get("operation").and_then(Value::as_str) != Some("refusalLine") {
            continue;
        }
        seen += 1;
        let stderr: &str = case
            .get("input")
            .and_then(|input| -> Option<&Value> {
                return input.get("stderr");
            })
            .and_then(Value::as_str)
            .expect("refusal case holds stderr");
        let expected: &str = case
            .get("expected")
            .and_then(|expected| -> Option<&Value> {
                return expected.get("value");
            })
            .and_then(Value::as_str)
            .expect("refusal case holds expected text");
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        assert_eq!(refusal_line(stderr), expected, "{id}");
    }
    assert!(seen > 0, "captured refusal cases ran");
}

#[test]
fn resolution_arguments_match_metadata_and_dependency_tree_commands() {
    let directory: &Path = Path::new("/work/package/git-policy/cli");
    let mut expected_metadata: Vec<String> = vec![
        "metadata".to_string(),
        "--format-version".to_string(),
        "1".to_string(),
        "--locked".to_string(),
        "--offline".to_string(),
        "--manifest-path".to_string(),
        "/work/package/git-policy/cli/Cargo.toml".to_string(),
    ];
    assert_eq!(resolution_arguments(directory, false), expected_metadata);
    expected_metadata = vec![
        "tree".to_string(),
        "--edges".to_string(),
        "normal,build".to_string(),
        "--target".to_string(),
        "all".to_string(),
        "--prefix".to_string(),
        "none".to_string(),
        "--format".to_string(),
        "{p}".to_string(),
        "--color".to_string(),
        "never".to_string(),
        "--locked".to_string(),
        "--offline".to_string(),
        "--manifest-path".to_string(),
        "/work/package/git-policy/cli/Cargo.toml".to_string(),
    ];
    assert_eq!(resolution_arguments(directory, true), expected_metadata);
}

/// Write an executable Cargo stand-in script into one scratch folder.
fn write_cargo_script(
    folder: &Path,
    body: &str,
) -> PathBuf {
    let path: PathBuf = folder.join("cargo");
    std::fs::write(path.as_path(), format!("#!/bin/sh\n{body}"))
        .expect("the stand-in script is written");
    let mut permissions = std::fs::metadata(path.as_path())
        .expect("the stand-in script has metadata")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(path.as_path(), permissions)
        .expect("the stand-in script is executable");
    return path;
}

#[test]
fn refusal_names_missing_download_separates_a_cold_cache_from_a_stale_lock() {
    assert!(refusal_names_missing_download(
        "error: no matching package named `libfuzzer-sys` found"
    ));
    assert!(refusal_names_missing_download(
        "error: failed to download `libfuzzer-sys v0.4.13`"
    ));
    assert!(!refusal_names_missing_download(
        "error: cannot update the lock file /work/cli.fuzz/Cargo.lock because --locked was passed to prevent this"
    ));
    assert!(!refusal_names_missing_download(
        "error: failed to parse lock file at: /work/cli.fuzz/Cargo.lock"
    ));
}

#[test]
fn fetch_arguments_name_the_sidecars_manifest_with_only_locked() {
    assert_eq!(
        fetch_arguments(Path::new("/work/package/git-policy/cli.fuzz")),
        vec![
            "fetch".to_string(),
            "--locked".to_string(),
            "--manifest-path".to_string(),
            "/work/package/git-policy/cli.fuzz/Cargo.toml".to_string(),
        ]
    );
}

#[test]
fn read_sidecar_resolution_fetches_a_missing_locked_package_and_reads_again() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let directory: PathBuf = scratch.path().join("cli.fuzz");
    std::fs::create_dir_all(directory.as_path()).expect("sidecar folder exists");
    let lock_path: PathBuf = directory.join("Cargo.lock");
    std::fs::write(lock_path.as_path(), "# sentinel lock\n").expect("lock sentinel written");
    let calls: PathBuf = scratch.path().join("calls.txt");
    let fetched: PathBuf = scratch.path().join("fetched");
    let script: PathBuf = write_cargo_script(
        scratch.path(),
        format!(
            "printf '%s\\n' \"$*\" >> '{calls}'\nif test \"$1\" = fetch; then\n  : > '{fetched}'\n  exit 0\nfi\nif test -f '{fetched}'; then\n  printf '%s\\n' '{{\"packages\":[{{\"name\":\"cli-fuzz\",\"version\":\"0.1.0\"}},{{\"name\":\"libfuzzer-sys\",\"version\":\"0.4.13\"}}]}}'\n  exit 0\nfi\nprintf '%s\\n' 'error: no matching package named `libfuzzer-sys` found' >&2\nexit 101\n",
            calls = calls.to_string_lossy(),
            fetched = fetched.to_string_lossy(),
        )
        .as_str(),
    );
    let resolution = read_sidecar_resolution_with_program_and_environment(
        directory.as_path(),
        script.as_path(),
        None,
    )
    .expect("the stand-in answers metadata");
    assert!(resolution.refusal.is_empty());
    assert_eq!(
        resolution.packages,
        vec![
            LockedPackage {
                name: "cli-fuzz".to_string(),
                version: "0.1.0".to_string(),
            },
            LockedPackage {
                name: "libfuzzer-sys".to_string(),
                version: "0.4.13".to_string(),
            },
        ]
    );
    let recorded: String = std::fs::read_to_string(calls.as_path()).expect("calls were recorded");
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(
        lines[0].starts_with("metadata --format-version 1 --locked --offline --manifest-path ")
    );
    assert!(lines[1].starts_with("fetch --locked --manifest-path "));
    assert!(
        lines[2].starts_with("metadata --format-version 1 --locked --offline --manifest-path ")
    );
    assert_eq!(
        std::fs::read_to_string(lock_path.as_path()).expect("lock sentinel remains"),
        "# sentinel lock\n"
    );
}

#[test]
fn read_sidecar_resolution_does_not_fetch_for_a_stale_lock_refusal() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let directory: PathBuf = scratch.path().join("cli.fuzz");
    std::fs::create_dir_all(directory.as_path()).expect("sidecar folder exists");
    let calls: PathBuf = scratch.path().join("calls.txt");
    let script: PathBuf = write_cargo_script(
        scratch.path(),
        format!(
            "printf '%s\\n' \"$*\" >> '{calls}'\nprintf '%s\\n' 'error: cannot update the lock file /work/cli.fuzz/Cargo.lock because --locked was passed to prevent this' >&2\nexit 101\n",
            calls = calls.to_string_lossy(),
        )
        .as_str(),
    );
    let resolution = read_sidecar_resolution_with_program_and_environment(
        directory.as_path(),
        script.as_path(),
        None,
    )
    .expect("the stand-in answers metadata");
    assert_eq!(
        resolution.refusal,
        "error: cannot update the lock file /work/cli.fuzz/Cargo.lock because --locked was passed to prevent this"
    );
    let recorded: String = std::fs::read_to_string(calls.as_path()).expect("calls were recorded");
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].starts_with("metadata --format-version 1 --locked --offline --manifest-path ")
    );
}

#[test]
fn read_sidecar_resolution_reports_a_failed_fetch_without_reading_again() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let directory: PathBuf = scratch.path().join("cli.fuzz");
    std::fs::create_dir_all(directory.as_path()).expect("sidecar folder exists");
    let calls: PathBuf = scratch.path().join("calls.txt");
    let script: PathBuf = write_cargo_script(
        scratch.path(),
        format!(
            "printf '%s\\n' \"$*\" >> '{calls}'\nif test \"$1\" = fetch; then\n  printf '%s\\n' 'error: failed to download `libfuzzer-sys v0.4.13`' >&2\n  exit 101\nfi\nprintf '%s\\n' 'error: no matching package named `libfuzzer-sys` found' >&2\nexit 101\n",
            calls = calls.to_string_lossy(),
        )
        .as_str(),
    );
    let resolution = read_sidecar_resolution_with_program_and_environment(
        directory.as_path(),
        script.as_path(),
        None,
    )
    .expect("the stand-in answers metadata");
    assert_eq!(
        resolution.refusal,
        "error: failed to download `libfuzzer-sys v0.4.13`"
    );
    let recorded: String = std::fs::read_to_string(calls.as_path()).expect("calls were recorded");
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(
        lines[0].starts_with("metadata --format-version 1 --locked --offline --manifest-path ")
    );
    assert!(lines[1].starts_with("fetch --locked --manifest-path "));
}

#[test]
fn a_missing_cargo_program_is_a_start_refusal_for_both_queries() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let missing: PathBuf = scratch.path().join("missing-cargo-program");
    for (as_dependency, step) in [(false, "cargo metadata"), (true, "cargo tree")] {
        match read_resolution_with_program(scratch.path(), as_dependency, missing.as_path()) {
            Ok(_) => {
                panic!("missing Cargo program is refused");
            }
            Err(error) => {
                assert_eq!(error.name(), "NativeVerificationError");
                assert_eq!(
                    error.to_string(),
                    format!("{step} could not start or its output could not be read.")
                );
            }
        }
    }
}
