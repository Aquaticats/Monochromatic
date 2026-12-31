//! The CLI should need a signing program only when a selected scenario uses SSH.
//! Exercise setup failures through the compiled entry with its own home and an empty executable search path.

use monochromatic_empty_home as _;

use std::path::Path;
use std::process::{
    Command,
    Output,
};

/// Limit tool lookup in the child without changing any other test's environment.
fn run_without_signing(
    home: &Path,
    binary: &Path,
    selection: &str,
) -> Output {
    let empty = home.join("empty");
    std::fs::create_dir(&empty).expect("an empty PATH");
    return Command::new(env!("CARGO_BIN_EXE_measure_git"))
        .args(["--only", selection, "--binary"])
        .arg(binary)
        .arg("--output")
        .arg(home.join("report.json"))
        .current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("PATH", &empty)
        .output()
        .expect("launch the measurement CLI");
}

/// Each run owns every name inside the disposable scratch parent.
fn assert_retired(home: &Path) {
    let parent = home.join("temp/agent");
    let Some(mut entries) = parent
        .is_dir()
        .then(|| return std::fs::read_dir(parent).expect("read scratch"))
    else {
        return;
    };
    assert!(
        entries.next().is_none(),
        "a benchmark folder survived setup"
    );
}

/// The same compiled stand-in serves every wrapped command in this fixture.
fn fixture_program() -> &'static Path {
    return Path::new(env!("CARGO_BIN_EXE_measure_git_stand_in"));
}

/// A read-only scenario never needs a signing key or a commit service.
#[test]
fn a_missing_signer_cannot_block_rev_parse() {
    let home = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("disposable home");
    let output = run_without_signing(home.path(), fixture_program(), "rev-parse");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(
        &std::fs::read(home.path().join("report.json")).expect("report exists"),
    )
    .expect("valid report");
    let measured = report["report"].as_array().expect("measurements");
    assert_eq!(measured.len(), 1);
    assert_eq!(measured[0]["scenario"], "rev-parse");
    assert_eq!(
        measured[0]["rawDirect"].as_array().expect("samples").len() as u64,
        report["samplesPerScenario"]
    );
    assert_retired(home.path());
}

/// A failed signed setup still reports the unavailable signing program and retires its repository.
#[test]
fn a_selected_signature_failure_leaves_no_partial_repositories() {
    let home = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("disposable home");
    let output = run_without_signing(home.path(), fixture_program(), "commit-signed-service");
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("ssh-keygen"), "{error}");
    assert_retired(home.path());
}

/// The wrapper may disappear between reading the options and copying the executable.
#[test]
fn a_missing_wrapper_cannot_leave_a_partly_populated_folder() {
    let home = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("disposable home");
    let output = run_without_signing(home.path(), &home.path().join("missing"), "rev-parse");
    assert!(!output.status.success());
    assert_retired(home.path());
}

/// If signing is requested its failure must remain visible alongside an independent result.
#[test]
fn a_mixed_run_reports_the_unsigned_result_and_the_signing_failure() {
    let home = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("disposable home");
    let output = run_without_signing(
        home.path(),
        fixture_program(),
        "rev-parse,commit-signed-service",
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("commit-signed-service") && error.contains("ssh-keygen"),
        "{error}"
    );
    assert!(
        error.contains("rev-parse") && error.contains("added p95"),
        "{error}"
    );
    assert!(
        !home
            .path()
            .join("report.json")
            .try_exists()
            .expect("inspect report")
    );
    assert_retired(home.path());
}
