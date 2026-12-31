//! What:
//!  Replays the captured real gate-slot CLI outcomes.
//! Why:
//!  The executable keeps the existing flags,
//!  exit statuses and released claim artifact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! node bin/gate-slot.ts --slot-count 1 --lock-dir <root> -- sh -c 'exit 7';
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_fixture_load.rs"]
mod gate_slot_fixture_load;
#[path = "gate_slot_support/gate_slot_fixture_strings.rs"]
mod gate_slot_fixture_strings;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

/// Replaces the fixture's `<root>` token with the disposable directory path.
fn expand_args(
    args: &[String],
    root: &Path,
) -> Vec<String> {
    let root_text: String = root.to_string_lossy().into_owned();
    return args
        .iter()
        .map(|argument| return argument.replace("<root>", root_text.as_str()))
        .collect();
}

/// Runs the real gate CLI and returns its output.
fn run_gate(args: &[String]) -> std::process::Output {
    return Command::new(env!("CARGO_BIN_EXE_gate_slot"))
        .args(args)
        .output()
        .expect("gate CLI runs");
}

/// Lists the disposable lock directory entries sorted by name.
fn listed_files(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root)
        .expect("lock directory listed")
        .map(|entry| {
            return entry
                .expect("lock entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    names.sort();
    return names;
}

/// Replays one captured CLI row.
fn check_row(row: &Value) {
    let id: &str = gate_slot_fixture_load::text(row, "id");
    let args: Vec<String> = gate_slot_fixture_strings::strings(&row["args"]);
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-cli-");
    let expanded: Vec<String> = expand_args(args.as_slice(), temp.path());
    let output = run_gate(expanded.as_slice());
    let expected: &Value = &row["expected"]["value"];
    let expected_status: i32 = expected["status"]
        .as_i64()
        .expect("expected status number")
        .try_into()
        .expect("status fits i32");
    assert_eq!(
        output.status.code(),
        Some(expected_status),
        "{id}: CLI status"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    if let Some(expected_stdout) = expected["stdout"].as_str() {
        assert_eq!(stdout, expected_stdout, "{id}: CLI stdout");
    }
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    if let Some(expected_stderr) = expected["stderr"].as_str() {
        assert_eq!(stderr.trim_end(), expected_stderr, "{id}: CLI stderr");
    }
    if let Some(expected_files) = expected["files"].as_array() {
        let actual: Vec<String> = listed_files(temp.path());
        let wanted: Vec<String> = expected_files
            .iter()
            .map(|item| return String::from(item.as_str().expect("file name")))
            .collect();
        assert_eq!(actual, wanted, "{id}: lock directory files");
    }
    if let Some(expected_claim) = expected["claimText"].as_str() {
        let claim = temp.path().join("slot-1.owner.1");
        let text: String = fs::read_to_string(claim.as_path()).expect("claim file readable");
        assert_eq!(text, expected_claim, "{id}: released claim text");
    }
}

/// Every captured CLI row matches the Rust executable.
#[test]
fn captured_cli_cases_match() {
    let fixture: Value = gate_slot_fixture_load::load_fixture("gate-slot-cli.json");
    assert_eq!(
        gate_slot_fixture_load::text(&fixture, "sourceCommit"),
        "392d0f685a746ea3fcd5407dd1d0f78d623cc1c1"
    );
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("CLI cases");
    for row in cases {
        check_row(row);
    }
}

/// A command that cannot start yields status 127 and releases its claim.
#[test]
fn cli_missing_command_program_reports_127_and_releases_claim() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-cli-missing-");
    let root_text: String = temp.path().to_string_lossy().into_owned();
    let output = run_gate(&[
        String::from("--slot-count"),
        String::from("1"),
        String::from("--lock-dir"),
        root_text,
        String::from("--"),
        String::from("/no/such/program"),
    ]);
    assert_eq!(output.status.code(), Some(127));
    let claim: String =
        fs::read_to_string(temp.path().join("slot-1.owner.1")).expect("claim file readable");
    assert_eq!(claim, "cargo-mutants owner-claim v1\nreleased\n");
}

/// Existing free legacy lock files are kept and the command still runs.
#[test]
fn cli_keeps_free_legacy_lock_files_and_runs() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-cli-free-lock-");
    let root_text: String = temp.path().to_string_lossy().into_owned();
    fs::write(temp.path().join("slot-1.lock"), "").expect("first legacy lock file");
    fs::write(temp.path().join("slot-2.lock"), "").expect("second legacy lock file");
    let output = run_gate(&[
        String::from("--slot-count"),
        String::from("2"),
        String::from("--lock-dir"),
        root_text,
        String::from("--"),
        String::from("true"),
    ]);
    assert_eq!(output.status.code(), Some(0));
    let files: Vec<String> = listed_files(temp.path());
    assert!(files.contains(&String::from("slot-1.lock")));
    assert!(files.contains(&String::from("slot-2.lock")));
}
