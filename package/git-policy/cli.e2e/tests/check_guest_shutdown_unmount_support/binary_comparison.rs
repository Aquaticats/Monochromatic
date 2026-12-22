//! What:
//!  Converting a binary run's captured outcome into the captured corpus shape.
//! Why:
//!  The binary prints console lines and one refusal on standard error,
//!  and the comparison keeps those apart from stack traces.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const consoleLines = lines.filter((line) => line.startsWith('git-policy '));
//! ```

/// Import the shared binary outcome record.
/// What:
///     `GuestHostCommandOutcome` carries the binary's status,
///     both streams,
///     timeout flag and start problem.
/// Why:
///     The binary comparison reads the captured streams and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runGateCommand(...);
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::GuestHostCommandOutcome;

/// Import the common run record and collection helpers.
/// What:
///     `ActualRun` is the common observed shape,
///     and the collection helpers read calls,
///     logs,
///     stores and normalized text.
/// Why:
///     Binary and library runs are compared through one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = { status, stdout, consoleStderr, error, calls, logs, checkHomeStore, startedHomeStore };
/// ```
use super::case_comparison::{
    ActualRun,
    collect_calls,
    collect_logs,
    collect_stores,
    normalize_text,
};

/// Import the case workspace.
/// What:
///     `CaseWorkspace` holds the case paths used for normalization.
/// Why:
///     The captured corpus uses `<case>` and `<repo>` placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caseDir = workspace.caseDir;
/// ```
use super::case_workspace::CaseWorkspace;

/// What:
///  Parse a binary run's stderr into console lines and one refusal.
/// Why:
///  The corpus compares the console lines separately from the error name and
///  message and excludes stack traces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const consoleLines = lines.filter((line) => line.startsWith('git-policy '));
/// const errorLine = lines.find((line) => /^(GuestDriverError|Error): /.test(line));
/// ```
fn parse_binary_stderr(
    stderr: &str,
    workspace: &CaseWorkspace,
) -> (String, Option<(String, String)>) {
    let mut lines: Vec<&str> = stderr.split('\n').collect();
    if lines.last().copied() == Some("") {
        lines.pop();
    }
    let mut console_lines: Vec<String> = Vec::new();
    let mut error_name: Option<String> = None;
    let mut error_parts: Vec<String> = Vec::new();
    let mut in_error: bool = false;
    for line in lines {
        if !in_error {
            if line.starts_with("git-policy ") {
                console_lines.push(normalize_text(line, workspace));
                continue;
            }
            if let Some(rest) = line.strip_prefix("GuestDriverError: ") {
                error_name = Some(String::from("GuestDriverError"));
                error_parts.push(rest.to_owned());
                in_error = true;
                continue;
            }
            if let Some(rest) = line.strip_prefix("Error: ") {
                error_name = Some(String::from("Error"));
                error_parts.push(rest.to_owned());
                in_error = true;
                continue;
            }
            continue;
        }
        if line.starts_with("    at ") {
            break;
        }
        error_parts.push(line.to_owned());
    }
    while error_parts.last().map(String::as_str) == Some("") {
        error_parts.pop();
    }
    let console_text: String = console_lines.join("\n");
    return match error_name {
        Some(name) => {
            let message: String = normalize_text(error_parts.join("\n").as_str(), workspace);
            (console_text, Some((name, message)))
        }
        None => (console_text, None),
    };
}

/// What:
///  Turn one actual binary outcome and workspace into the common run record.
/// Why:
///  The binary caller test compares the real process boundary with the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = actualFromOutcome({ outcome, workspace });
/// ```
pub fn actual_from_binary(
    outcome: &GuestHostCommandOutcome,
    workspace: &CaseWorkspace,
) -> ActualRun {
    let (console_stderr, error) = parse_binary_stderr(outcome.stderr.as_str(), workspace);
    let (check_home_store, started_home_store) = collect_stores(workspace);
    return ActualRun {
        status: outcome.status,
        stdout: normalize_text(outcome.stdout.as_str(), workspace),
        console_stderr,
        error,
        calls: collect_calls(workspace),
        logs: collect_logs(workspace),
        check_home_store,
        started_home_store,
    };
}
