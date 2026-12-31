//! What:
//!  Expectations that a repository with configured hooks runs no external hook
//!  program and warns with `external-hooks-unsupported` on every commit.
//! Why:
//!  The wrapper supports no external hook program;
//!  the suite leaves its hook program installed as a canary and expects the
//!  canary's log to stay empty while each attempt's stderr carries the warning event.
//!  The TypeScript reads the canary log and extracts JSONL policy events from stderr;
//!  this module keeps the same expectations,
//!  excerpts and rejection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './hooks-ignored-fixture.ts': EXTERNAL_HOOKS_CODE, hooksIgnored
//! ```

/// What:
///  `trim_javascript_whitespace` removes from both ends of a string the whitespace
///  JavaScript's `String.prototype.trim` removes,
///  and it is visible across this crate only.
///  Its sibling `trim_javascript` in the wrapper library trims the same characters.
/// Why:
///  `hooks_ignored` below trims the canary log before it decides whether the hook program ran,
///  so a log holding only whitespace counts as empty as the TypeScript check did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trimJavascriptWhitespace } from './seeded-random-number-text.ts';
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// What:
///  `Serialize` is the `serde` trait through which a type describes itself as JSON.
///  Its sibling `Deserialize` rebuilds a value from JSON text.
///  `serde` is the most used Rust serialisation library,
///  and its sibling approach is hand-writing the JSON text.
/// Why:
///  `HookExpectation` below derives it so a scenario runner reads each expectation's name,
///  holds flag and detail as one JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface HookExpectation { name: string; holds: boolean; detail: string }
/// JSON.stringify(expectation)
/// ```
use serde::Serialize;
/// What:
///  `Value` is `serde_json`'s tree for any JSON value,
///  with `Object`,
///  `Array`,
///  `String`,
///  `Number`,
///  `Bool` and `Null` variants.
///  Its sibling in that crate is the `from_str` function that parses text into it.
///  `serde_json` is the standard JSON crate beside `serde`;
///  the sibling approach is a typed struct that fails on any unknown field.
/// Why:
///  `line_warns_about_hooks` below parses a candidate stderr line into this tree and reads `schemaVersion`,
///  `type`,
///  `sequence` and `code` from it,
///  because an unrelated stderr line may hold any JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed: unknown = JSON.parse(line);
/// ```
use serde_json::Value;
/// What:
///  `fs` is the standard filesystem module,
///  which holds `fs::read` for a file's whole bytes.
///  Its sibling `std::io` holds the `io::Result` type it answers.
/// Why:
///  `read_optional_text` below reads the canary log through this module and treats only a missing file as empty text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  `io` is the standard input/output module,
///  which holds `io::Result` and `io::Error` with its `ErrorKind` categories.
///  Its sibling `std::fs` holds the read function whose failure it reports.
/// Why:
///  `read_optional_text` and `hooks_ignored` below answer `io::Result`,
///  and the missing-file rule reads `ErrorKind::NotFound` from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (error) { if (error.code === 'ENOENT') return ''; throw error; }
/// ```
use std::io;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  `read_optional_text` and `hooks_ignored` below take the log folder and the log file path as borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;

/// What:
///  Code of the warning the wrapper gives for a configured hook.
/// Why:
///  Every attempt in a repository with configured hooks must carry this code in
///  a `configuration-warning` policy event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const EXTERNAL_HOOKS_CODE = 'external-hooks-unsupported';
/// ```
pub const EXTERNAL_HOOKS_CODE: &str = "external-hooks-unsupported";

/// What:
///  Maximum length of a diagnostic excerpt in UTF-16 code units.
/// Why:
///  A failure detail quotes the start of the canary log and of the first silent attempt's stderr,
///  as the TypeScript `String.prototype.slice(0, 400)` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STDERR_EXCERPT_CHARACTERS = 400;
/// ```
pub const STDERR_EXCERPT_CHARACTERS: usize = 400;

/// What:
///  The canary log file name a scenario writes under its log directory.
/// Why:
///  The hook program appends one JSON line per run to this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = join(repository.logDir, 'hooks.jsonl');
/// ```
pub const HOOKS_LOG_FILE_NAME: &str = "hooks.jsonl";

/// What:
///  One finished attempt reduced to what the hooks expectation reads.
/// Why:
///  The TypeScript takes an `AttemptRecord` and reads only its label and stderr;
///  a small typed view keeps this module independent of other scenario modules.
#[derive(Clone, Copy, Debug)]
pub struct AttemptWarningFields<'a> {
    /// What:
    ///  Label the detail names when the attempt gave no warning.
    pub label: &'a str,
    /// What:
    ///  Captured standard error of the attempt,
    ///  searched for policy events.
    pub stderr: &'a str,
}

/// What:
///  One scenario expectation with its name,
///  holds flag and failure detail.
/// Why:
///  Scenario runners collect expectations and report each failure detail.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct HookExpectation {
    /// What:
    /// Expectation name reported to the scenario runner.
    pub name: &'static str,
    /// What:
    /// Whether the expected condition held.
    pub holds: bool,
    /// What:
    /// Detail printed when the expectation does not hold.
    pub detail: String,
}

/// What:
///  Tell whether one candidate stderr line carries the external-hooks warning.
/// Why:
///  `extractPolicyEvents` accepts only lines starting with `{` that parse as an object with `schemaVersion` 1,
///  a numeric sequence and a string type,
///  while skipping trust warnings;
///  the warning check then reads type and code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.startsWith('{') && JSON.parse(line) is a policy event
///   && event.type === 'configuration-warning'
///   && event.code === EXTERNAL_HOOKS_CODE
/// ```
fn line_warns_about_hooks(line: &str) -> bool {
    if !line.starts_with('{') {
        return false;
    }
    let parsed: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(_) => return false,
    };
    let Value::Object(fields) = parsed else {
        return false;
    };
    let schema_version_is_one: bool =
        fields.get("schemaVersion").and_then(Value::as_f64) == Some(1.0);
    if !schema_version_is_one {
        return false;
    }
    let event_type: Option<&str> = fields.get("type").and_then(Value::as_str);
    if event_type == Some("trust-warning") {
        return false;
    }
    let has_sequence: bool = matches!(fields.get("sequence"), Some(Value::Number(_)));
    let event_type_word: &str = match event_type {
        Some(word) => word,
        None => return false,
    };
    if !has_sequence || (event_type_word != "configuration-warning") {
        return false;
    }
    return matches!(
        fields.get("code").and_then(Value::as_str),
        Some(code) if code == EXTERNAL_HOOKS_CODE
    );
}

/// What:
///  Tell whether an attempt's stderr carries the external-hooks warning event.
/// Why:
///  A warning anywhere among the valid policy event lines satisfies the attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// extractPolicyEvents(stderr).events.some(
///   (event) => event.type === 'configuration-warning' && event.code === EXTERNAL_HOOKS_CODE,
/// );
/// ```
pub fn warns_about_hooks(stderr: &str) -> bool {
    return stderr.split('\n').any(line_warns_about_hooks);
}

/// What:
///  The first `maximum_utf16_units` code units of a text as whole scalar values.
/// Why:
///  The TypeScript uses `String.prototype.slice(0, 400)`.
///  Rust `String` cannot hold a lone surrogate that a slice through an astral character produces,
///  so this keeps whole scalar values at that one boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.slice(0, 400)
/// ```
fn excerpt(
    text: &str,
    maximum_utf16_units: usize,
) -> String {
    let mut used: usize = 0;
    let mut end: usize = 0;
    for (index, character) in text.char_indices() {
        let width: usize = character.len_utf16();
        if (used + width) > maximum_utf16_units {
            break;
        }
        used += width;
        end = index + character.len_utf8();
    }
    return text[..end].to_owned();
}

/// What:
///  Read the canary log,
///  treating only a missing file as empty.
/// Why:
///  `readOptionalText` returns empty text for `ENOENT` and propagates every other failure,
///  including reading a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await readFile(path, 'utf8'); }
/// catch (error) { if (error.code === 'ENOENT') return ''; throw error; }
/// ```
fn read_optional_text(path: &Path) -> io::Result<String> {
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(error) => return Err(error),
    };
    return Ok(String::from_utf8_lossy(&bytes).into_owned());
}

/// What:
///  Build the two expectations for attempts made with configured hooks.
/// Why:
///  The canary must never run,
///  and every attempt must warn that configured hooks are unsupported;
///  the details quote the log and the first silent attempt's stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return hooksIgnored({ context, attempts });
/// ```
pub fn hooks_ignored(
    log_directory: &Path,
    attempts: &[AttemptWarningFields<'_>],
) -> io::Result<Vec<HookExpectation>> {
    let canary_text: String = read_optional_text(&log_directory.join(HOOKS_LOG_FILE_NAME))?;
    let ran: String = trim_javascript_whitespace(&canary_text).to_owned();
    let silent: Vec<&AttemptWarningFields<'_>> = attempts
        .iter()
        .filter(|attempt| return !warns_about_hooks(attempt.stderr))
        .collect();
    let first_silent_stderr: &str = silent
        .first()
        .map(|attempt| return attempt.stderr)
        .unwrap_or("");
    let printed: String = excerpt(first_silent_stderr, STDERR_EXCERPT_CHARACTERS);
    let ran_excerpt: String = excerpt(&ran, STDERR_EXCERPT_CHARACTERS);
    let labels: Vec<&str> = silent.iter().map(|attempt| return attempt.label).collect();
    let label_text: String = labels.join(", ");
    return Ok(vec![
        HookExpectation {
            name: "configured-hooks-not-run",
            holds: ran.is_empty(),
            detail: format!("the configured hook program ran: {ran_excerpt}"),
        },
        HookExpectation {
            name: "configured-hooks-warned",
            holds: silent.is_empty(),
            detail: format!(
                "{label_text} gave no {EXTERNAL_HOOKS_CODE} warning; the first printed: {printed}"
            ),
        },
    ]);
}
