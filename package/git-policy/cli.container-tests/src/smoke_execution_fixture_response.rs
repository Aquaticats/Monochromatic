//! What:
//!  The JSON response and invocation records shared by the native release
//!  smoke fixture program and its tests.
//! Why:
//!  The captured fixture inputs describe one stand-in behavior,
//!  and both the helper binary and the fixture tests need the same field names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RecordedResponse = { stdout?: string; stderr?: string; status?: number; ... };
//! ```

/// What:
///  Imports `BTreeMap` for the recorded invocation's environment entries.
///  Its sibling `HashMap` has no stable key order for written JSON;
///  `BTreeMap` keeps the record deterministic.
/// Why:
///  The helper writes the environment map the tests compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: Record<string, string | null> = {};
/// ```
use std::collections::BTreeMap;

/// What:
///  Imports serde's derive macros so the response struct maps to JSON.
///  The sibling manual `serde_json::Value` construction is more verbose and
///  easy to typo.
/// Why:
///  Fixture response files are read and written by both the helper and tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  `RecordedResponse` is one stand-in program's configuration:
///  generic stream,
///  status,
///  signal,
///  sleep,
///  huge-output and environment-print
///  fields plus the wrapper answer fields used by the release smoke route.
///  Optional fields use `Option` because the captured fixtures omit fields
///  they do not set;
///  the sibling default sentinel strings could not distinguish absent from
///  explicitly empty.
/// Why:
///  One helper binary serves the wrapper stand-in,
///  the command runner fixtures and the host control `pants` stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedResponse = {
///   mode?: 'wrapper';
///   stdout?: string; stderr?: string; status?: number; signal?: string;
///   sleepMs?: number; hugeBytes?: number; hugeStream?: 'stdout' | 'stderr';
///   fill?: string; printEnv?: string[]; recordEnv?: string[]; recordPath?: string;
///   helpLine?: string; helpStatus?: number; lineStream?: 'stdout' | 'stderr';
///   zedletVersionLine?: string; rootModeVersionLine?: string;
/// };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RecordedResponse {
    /// `Some("wrapper")` selects the release smoke wrapper stand-in mode.
    pub mode: Option<String>,
    /// Bytes written to standard output first.
    pub stdout: String,
    /// Bytes written to standard error first.
    pub stderr: String,
    /// Exit status when no signal ends the program.
    pub status: i32,
    /// Signal name that ends the program itself,
    /// when one does.
    pub signal: Option<String>,
    /// Milliseconds to sleep after writing the initial streams.
    pub sleep_ms: u64,
    /// Number of repeated bytes to write after the initial streams.
    pub huge_bytes: usize,
    /// Stream receiving the repeated bytes,
    /// defaulting to standard output.
    pub huge_stream: Option<String>,
    /// One-byte fill text for the repeated bytes,
    /// defaulting to `x`.
    pub fill: Option<String>,
    /// Environment variable names printed to standard output as `NAME=value`.
    pub print_env: Vec<String>,
    /// Environment variable names kept in the recorded invocation.
    pub record_env: Vec<String>,
    /// File where the invocation record is written,
    /// when a test asks for one.
    pub record_path: Option<String>,
    /// First line the wrapper stand-in prints for `--help`.
    pub help_line: String,
    /// Exit status the wrapper stand-in returns for `--help`.
    pub help_status: i32,
    /// Stream the wrapper stand-in prints its answers on.
    pub line_stream: String,
    /// Line the wrapper stand-in prints for the ZED start's `--version`.
    pub zedlet_version_line: String,
    /// Line the wrapper stand-in prints for the root-mode words.
    pub root_mode_version_line: String,
}

/// What:
///  `RecordedInvocation` is one stand-in invocation's arguments and selected
///  environment values.
///  `Option<String>` distinguishes an unset variable from an empty one;
///  the sibling plain `String` would lose that distinction.
/// Why:
///  Host control run fixtures compare the arguments and nextest status-level
///  environment the runner gives its program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedInvocation = { args: string[]; environment: Record<string, string | null> };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RecordedInvocation {
    /// Words after the program name.
    pub args: Vec<String>,
    /// Selected environment values,
    /// with `None` for an unset variable.
    pub environment: BTreeMap<String, Option<String>>,
}
