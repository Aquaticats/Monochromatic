//! What:
//!     Asks `file-enforcer outputs` for every whole-file path it generates,
//!     so the passage scan leaves those paths out.
//! Why:
//!     A generated copy such as `CLAUDE.md` repeats its source and must not be compared with it,
//!     and the scan may never go on without the list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // wholeFileGeneratedPaths(): Set<string>
//! ```

/// Import the JSON value type used to read one output line.
/// What:
///     `serde_json::Value` is a parsed JSON value that can be inspected by field name;
///     its sibling `serde_json::from_str::<OutputLine>` would require exact field types for every line kind.
/// Why:
///     The command prints lines of several kinds,
///     and only the `outputs` / `generated-path` lines are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(line).
/// ```
use serde_json::Value;
/// Import the set that holds the generated paths.
/// What:
///     `BTreeSet` is a sorted set of owned strings;
///     its siblings are `HashSet`,
/// which is unordered,
/// and `Vec`,
/// which keeps duplicates.
/// Why:
///     The scan asks membership for each tracked path and error-free ordering needs no sort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set<string>.
/// ```
use std::collections::BTreeSet;
/// Import the borrowed path type for the checkout root.
/// What:
///     `std::path::Path` is a borrowed file system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The command runs at the checkout root supplied by the caller,
///     whatever folder the tool started in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;
/// Import the type that runs a child program and reads its streams.
/// What:
///     `std::process::Command` starts another program with arguments and environment,
///     and `Output` is its captured status and output.
///     Its sibling `Child` is a program still running.
/// Why:
///     The list comes from the `file-enforcer outputs` command,
///     and its exit status and stderr decide whether the list can be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     The command and subcommand whose lines name every generated path.
/// Why:
///     Spelling them once keeps the error messages and the spawn call from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND = 'file-enforcer outputs';
/// ```
const COMMAND: &str = "file-enforcer outputs";

/// What:
///     Runs `file-enforcer outputs` at the checkout root and returns the paths whose output lines say `"wholeFile":true`.
/// Why:
///     Running at the root makes `file-enforcer` read the root configuration from any starting folder,
///     and a missing command,
///     a failing command or a malformed line must stop the run with a message naming the command and what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeFileGeneratedPaths(root: string): Set<string>
/// ```
pub(crate) fn whole_file_generated_paths(root: &Path) -> Result<BTreeSet<String>, String> {
    // `Command::new("file-enforcer").arg("outputs")` describes the producer command to run.
    let output = Command::new("file-enforcer")
        .arg("outputs")
        .current_dir(root)
        .output()
        .map_err(|error| {
            return format!(
                "{COMMAND}: cannot run the command: {error}; install file-enforcer so it is on PATH, then run duplicate-prose again"
            );
        })?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_string();
        return Err(format!(
            "{COMMAND}: exited with status {}: {stderr}; fix file-enforcer outputs so it lists the generated paths, then run duplicate-prose again",
            output.status
        ));
    }
    // `String::from_utf8` checks that stdout is UTF-8 text before line parsing.
    let stdout: String = String::from_utf8(output.stdout).map_err(|error| {
        return format!(
            "{COMMAND}: its output is not UTF-8 text: {error}; fix file-enforcer outputs so it prints UTF-8 JSON lines, then run duplicate-prose again"
        );
    })?;
    return parse_outputs_lines(stdout.as_str());
}

/// What:
///     Reads the JSON lines of `file-enforcer outputs`.
/// Why:
///     Separating line parsing from spawning lets unit tests check whole-file filtering and malformed lines directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOutputsLines(stdout: string): Set<string>
/// ```
pub(crate) fn parse_outputs_lines(stdout: &str) -> Result<BTreeSet<String>, String> {
    // `BTreeSet::new()` makes the empty result set.
    let mut whole_file_paths: BTreeSet<String> = BTreeSet::new();
    // `lines().enumerate()` gives each line's 1-based position for a useful error.
    for (index, line) in stdout.lines().enumerate() {
        let line_number: usize = index + 1;
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // `serde_json::from_str` reads one JSON value from the line.
        let value: Value = serde_json::from_str(trimmed).map_err(|error| {
            return format!(
                "{COMMAND}: line {line_number} is not JSON ({error}): {trimmed}; fix file-enforcer outputs so every line is one JSON object, then run duplicate-prose again"
            );
        })?;
        // The line must be an object so its fields can be inspected by name.
        let Some(object) = value.as_object() else {
            return Err(format!(
                "{COMMAND}: line {line_number} is not a JSON object: {trimmed}; fix file-enforcer outputs so every line is one JSON object, then run duplicate-prose again"
            ));
        };
        let line_type: Option<&str> = object.get("type").and_then(Value::as_str);
        let line_code: Option<&str> = object.get("code").and_then(Value::as_str);
        if line_type == Some("error") {
            let message: String = object
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("no message was given")
                .to_string();
            return Err(format!(
                "{COMMAND}: reported an error: {message}; fix file-enforcer outputs so it lists the generated paths, then run duplicate-prose again"
            ));
        }
        if line_type != Some("outputs") || line_code != Some("generated-path") {
            continue;
        }
        let path: &str = object.get("path").and_then(Value::as_str).ok_or_else(|| {
            return format!(
                "{COMMAND}: line {line_number} has no string path: {trimmed}; fix file-enforcer outputs so every generated-path line names its path, then run duplicate-prose again"
            );
        })?;
        let whole_file: bool = object
            .get("wholeFile")
            .and_then(Value::as_bool)
            .ok_or_else(|| {
                return format!(
                    "{COMMAND}: line {line_number} has no boolean wholeFile: {trimmed}; fix file-enforcer outputs so every generated-path line says whether it replaces a whole file, then run duplicate-prose again"
                );
            })?;
        if whole_file {
            whole_file_paths.insert(path.to_string());
        }
    }
    return Ok(whole_file_paths);
}

/// What:
///     The unit controls of output-line parsing.
/// Why:
///     They check whole-file filtering and every malformed-line refusal without a stand-in program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // generated_paths.test.ts
/// ```
#[cfg(test)]
#[path = "generated_paths_tests.rs"]
mod tests;
