//! What:
//!  Operation and binary runners with documented normalization for the planted reports tests.
//! Why:
//!  Both runners compare status and output against the same captured expectations.

/// Import the fixture tree and inspector helpers.
use crate::planted_reports_command_fixture::{
    inspect_states,
    mark_unreadable,
    materialize,
    restore_permissions,
    scratch,
};
/// Import the shared unit state record the inspector returns.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the writer of a program that only exits,
/// which stands in for `systemctl` first on `PATH`.
use git_policy_cli_container_tests::stand_in_program_that_only_exits::write_a_program_that_only_exits;
/// Import the planted-evidence refusal type.
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import the reusable reconcile operation under test.
use git_policy_cli_mutation::planted_reports_command_reconcile::reconcile_planted_controls_into;
/// Import parsed JSON values.
use serde_json::Value;
/// Import the sorted map keyed by unit name.
use std::collections::BTreeMap;
/// Import the directory calls the binary runner needs.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process builder for the real binary check.
use std::process::Command;
/// Import the disposable directory builder.
use tempfile::TempDir;

/// What:
///  `ObservedCase` holds the normalized status and text one run produced.
/// Why:
///  Fixture replay compares operation and binary runs on the same three fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedCase {
    /// Exit status the run produced.
    pub status: i64,
    /// Standard output after the documented normalization.
    pub stdout: String,
    /// Standard error after the documented normalization.
    pub stderr: String,
}

/// Replace the disposable root path with `<root>`.
///
/// What:
///  Performs the documented root replacement on one text.
/// Why:
///  Captured paths must not name a scratch directory from this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>');
/// ```
fn normalize_root(
    root: &Path,
    text: &str,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    if root_text.is_empty() {
        return text.to_string();
    }
    return text.replace(root_text.as_str(), "<root>");
}

/// Normalize one JSON parse refusal inside a manifest invalid reason line.
///
/// What:
///  Replaces non-empty text between `cannot be read as a JSON object (` and the line's last `)` with `<runtime-error>`.
/// Why:
///  Node and Rust JSON parsers word syntax failures differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.replace(/cannot be read as a JSON object \(.+\)/, 'cannot be read as a JSON object (<runtime-error>)');
/// ```
fn normalize_json_parse_detail(line: &str) -> String {
    let marker: &str = "cannot be read as a JSON object (";
    let at: usize = match line.find(marker) {
        Some(found) => found,
        None => return line.to_string(),
    };
    let open_end: usize = at + marker.len();
    let close: usize = match line.rfind(')') {
        Some(found) => found,
        None => return line.to_string(),
    };
    if close <= open_end {
        return line.to_string();
    }
    let mut built: String = String::new();
    built.push_str(&line[..open_end]);
    built.push_str("<runtime-error>");
    built.push_str(&line[close..]);
    return built;
}

/// Normalize stdout text under the fixture's documented replacements.
///
/// What:
///  Replaces the root and then normalizes every line's JSON parse refusal detail.
/// Why:
///  Rust replay compares stdout byte for byte after only these transformations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>').split('\n').map(normalizeJsonLine).join('\n');
/// ```
pub fn normalize_stdout(
    root: &Path,
    text: &str,
) -> String {
    let replaced: String = normalize_root(root, text);
    let mut lines: Vec<String> = Vec::new();
    for line in replaced.split('\n') {
        lines.push(normalize_json_parse_detail(line));
    }
    return lines.join("\n");
}

/// Normalize filesystem error detail after a Node code marker.
///
/// What:
///  Replaces everything after the first known code marker with `<runtime-error>`.
/// Why:
///  Node and Rust spell the operating-system detail differently while name and code match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/\b(ENOENT|ENOTDIR|EISDIR|EEXIST|EACCES|EPERM): .*$/, '$1: <runtime-error>');
/// ```
fn normalize_filesystem_detail(text: &str) -> String {
    let codes: [&str; 6] = ["ENOENT", "ENOTDIR", "EISDIR", "EEXIST", "EACCES", "EPERM"];
    let mut earliest: Option<usize> = None;
    for code in codes.iter() {
        let marker: String = format!("{code}: ");
        if let Some(position) = text.find(marker.as_str()) {
            earliest = match earliest {
                Some(current) => Some(current.min(position)),
                None => Some(position),
            };
        }
    }
    return match earliest {
        Some(position) => {
            let marker_length: usize = text[position..]
                .find(": ")
                .expect("code marker holds a colon")
                + 2;
            let prefix: &str = &text[..position + marker_length];
            format!("{prefix}<runtime-error>")
        }
        None => text.to_string(),
    };
}

/// Normalize stderr text under the fixture's documented replacements.
///
/// What:
///  Replaces the root,
///  drops shared gate-record-reader diagnostic lines and normalizes filesystem detail per line.
/// Why:
///  Shared reader diagnostics are omitted in the corpus and filesystem wording differs by runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeRoot(text).split('\n').filter(dropSharedReaderLine).map(normalizeFsDetail).join('\n');
/// ```
pub fn normalize_stderr(
    root: &Path,
    text: &str,
) -> String {
    let replaced: String = normalize_root(root, text);
    let mut lines: Vec<String> = Vec::new();
    for line in replaced.split('\n') {
        if line.starts_with("Evidence record ") && line.contains(" is not usable as proof: ") {
            continue;
        }
        lines.push(normalize_filesystem_detail(line));
    }
    return lines.join("\n");
}

/// Run one fixture case through the reusable operation with injected inspector and streams.
///
/// What:
///  Materializes the case,
///  invokes `reconcile_planted_controls_into`,
///  restores permissions and returns the normalized status and text.
/// Why:
///  Captured cases test the operation directly for every inspector state without any real unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validatePlanted({ evidence, evidenceRoot, evidencePrefix, inspect: async (unit) => inspect.get(unit) ?? { state: '', invocation: '' } });
/// ```
pub fn observe_operation(case: &Value) -> ObservedCase {
    let root: TempDir = scratch("reconcile-operation-");
    let input: &Value = &case["input"];
    materialize(root.path(), input);
    let unreadable: Vec<PathBuf> = mark_unreadable(root.path(), input);
    let states: BTreeMap<String, UnitState> = inspect_states(input);
    let mut inspect = |unit: &str| -> Result<UnitState, PlantedEvidenceError> {
        let answer: UnitState = match states.get(unit) {
            Some(found) => found.clone(),
            None => UnitState {
                state: String::new(),
                invocation: String::new(),
            },
        };
        return Ok(answer);
    };
    let evidence: PathBuf = root.path().join("target").join("verification");
    let evidence_text: String = evidence.to_string_lossy().into_owned();
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let result = reconcile_planted_controls_into(
        evidence_text.as_str(),
        "native-mutation-",
        &mut inspect,
        &mut stdout,
        &mut stderr,
    );
    restore_permissions(unreadable.as_slice());
    let stdout_text: String = String::from_utf8_lossy(stdout.as_slice()).into_owned();
    let stderr_text: String = String::from_utf8_lossy(stderr.as_slice()).into_owned();
    return match result {
        Ok(outcome) => ObservedCase {
            status: i64::from(outcome.exit_code()),
            stdout: normalize_stdout(root.path(), stdout_text.as_str()),
            stderr: normalize_stderr(root.path(), stderr_text.as_str()),
        },
        Err(error) => {
            let line: String = format!("{}\n", error.js_string());
            ObservedCase {
                status: 1,
                stdout: normalize_stdout(root.path(), stdout_text.as_str()),
                stderr: normalize_stderr(root.path(), line.as_str()),
            }
        }
    };
}

/// Run one fixture case through the real binary in a disposable working directory.
///
/// What:
///  Places a `systemctl` that only succeeds first on `PATH`,
///  runs the binary with an isolated home and runtime directory,
///  restores permissions and returns the normalized status and text.
/// Why:
///  The binary's working-directory resolution and exit code are tested without touching host units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCaptured({ program: binary, args: [], workingDirectory: root, environment: { PATH: standInBin + ':' + PATH, HOME: root } });
/// ```
pub fn observe_binary(case: &Value) -> ObservedCase {
    let root: TempDir = scratch("reconcile-binary-");
    let input: &Value = &case["input"];
    materialize(root.path(), input);
    let unreadable: Vec<PathBuf> = mark_unreadable(root.path(), input);
    let bin_directory: PathBuf = root.path().join("stand-in-bin");
    let runtime_directory: PathBuf = root.path().join("runtime");
    fs::create_dir_all(bin_directory.as_path()).expect("stand-in bin directory is made");
    fs::create_dir_all(runtime_directory.as_path()).expect("runtime directory is made");
    write_a_program_that_only_exits(bin_directory.join("systemctl").as_path(), 0);
    let existing_path: String = std::env::var("PATH").unwrap_or_default();
    let bin_text: String = bin_directory.to_string_lossy().into_owned();
    let path_value: String = if existing_path.is_empty() {
        bin_text
    } else {
        format!("{bin_text}:{existing_path}")
    };
    let output = Command::new(env!("CARGO_BIN_EXE_reconcile_planted_controls"))
        .current_dir(root.path())
        .env("PATH", path_value)
        .env("HOME", root.path())
        .env("XDG_RUNTIME_DIR", runtime_directory.as_path())
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .output()
        .expect("reconcile planted controls binary starts");
    restore_permissions(unreadable.as_slice());
    let status: i64 = match output.status.code() {
        Some(code) => i64::from(code),
        None => -1,
    };
    let stdout_text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    return ObservedCase {
        status,
        stdout: normalize_stdout(root.path(), stdout_text.as_str()),
        stderr: normalize_stderr(root.path(), stderr_text.as_str()),
    };
}
