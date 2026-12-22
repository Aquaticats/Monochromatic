//! Shared typed records of the committed start-probe reference corpus.

use serde::Deserialize;
use std::collections::BTreeMap;

/// One recorded command invocation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedCommand {
    /// Program word.
    pub program: String,
    /// Whole argument array.
    pub arguments: Vec<String>,
}

/// One created log file with mode and content.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedFile {
    /// Four octal digits of permission mode.
    pub mode: String,
    /// UTF-8 file content.
    pub content: String,
}

/// Directories and files under one run's log folder.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedArtifacts {
    /// Directory modes keyed by relative path.
    pub directories: BTreeMap<String, String>,
    /// File modes and contents keyed by relative path.
    pub files: BTreeMap<String, RecordedFile>,
}

/// One error name and message from the reference.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedError {
    /// Error class name.
    pub name: String,
    /// Error message.
    pub message: String,
}

/// The outcome one reference case records.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedOutcome {
    /// Exit status of a child process.
    pub exit: Option<i32>,
    /// Standard output of a child process.
    pub stdout: Option<String>,
    /// Standard error of a child process.
    pub stderr: Option<String>,
    /// Parsed error class and message.
    pub error: Option<RecordedError>,
    /// Returned string of a direct call.
    pub value: Option<String>,
    /// Whether a direct call returned without error.
    pub ok: Option<bool>,
}

/// One reference case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct ReferenceCase {
    /// Case name.
    pub name: String,
    /// `cli`,
    /// `driver` or `direct`.
    pub entry: String,
    /// Command line words with placeholders.
    #[serde(default)]
    pub argv: Vec<String>,
    /// Backend word,
    /// or null when none was named.
    #[serde(default)]
    pub backend: Option<String>,
    /// Name a direct call receives.
    #[serde(default)]
    pub chosen_name: Option<String>,
    /// TypeScript arm module file name.
    #[serde(default)]
    pub module: Option<String>,
    /// Exported arm function name.
    #[serde(default)]
    pub function: Option<String>,
    /// Whether the capture injected the immediate reboot wait.
    #[serde(default)]
    pub wait_injected: bool,
    /// Complete replacement contents for control files.
    #[serde(default)]
    pub control_changes: BTreeMap<String, Option<String>>,
    /// Files created before the call,
    /// keyed from the case folder.
    #[serde(default)]
    pub precreate: BTreeMap<String, String>,
    /// Recorded outcome.
    pub outcome: RecordedOutcome,
    /// Recorded command trace.
    pub commands: Vec<RecordedCommand>,
    /// Recorded log artifacts.
    pub artifacts: RecordedArtifacts,
}
