//! Shared typed loading of the committed lost-event reference corpus.

use git_policy_cli_e2e::check_guest_lost_events_fixture::{
    JUDGE_TEST,
    ZEDLET_TEST,
    expected_arm_markers,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// The committed case corpus,
/// baked into the test binary at build time.
const CASES_JSON: &str = include_str!("../../fixtures/guest-lost-events/cases.json");

/// One recorded command invocation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedCommand {
    /// The program word.
    pub program: String,
    /// Its whole argument array.
    pub arguments: Vec<String>,
}

/// One created log file with its mode and content.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedFile {
    /// Four octal digits of permission mode.
    pub mode: String,
    /// UTF-8 file content.
    pub content: String,
}

/// Directories and files created under one run's log folder.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct RecordedArtifacts {
    /// Directory modes keyed by relative path.
    pub directories: BTreeMap<String, String>,
    /// File modes and contents keyed by relative path.
    pub files: BTreeMap<String, RecordedFile>,
}

/// One error name and message from the reference.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedError {
    /// The error class name.
    pub name: String,
    /// The error message.
    pub message: String,
}

/// The outcome one reference case records.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedOutcome {
    /// Exit status of a child process.
    #[serde(default)]
    pub exit: Option<i32>,
    /// Standard output of a child process.
    #[serde(default)]
    pub stdout: Option<String>,
    /// Standard error of a child process.
    #[serde(default)]
    pub stderr: Option<String>,
    /// Returned value of a direct call.
    #[serde(default)]
    pub value: Option<Value>,
    /// Parsed error class and message.
    #[serde(default)]
    pub error: Option<RecordedError>,
    /// Whether a direct call returned without throwing.
    #[serde(default)]
    pub ok: Option<bool>,
}

/// One reference case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct ReferenceCase {
    /// The case name.
    pub name: String,
    /// `cli` or `direct`.
    pub entry: String,
    /// Command line words with `<case>` placeholders.
    #[serde(default)]
    pub argv: Vec<String>,
    /// Backend word,
    /// absent or null when none was named.
    #[serde(default)]
    pub backend: Option<String>,
    /// Extra environment variables for the case.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Files written under the case root before the run.
    #[serde(default, rename = "preFiles")]
    pub pre_files: BTreeMap<String, String>,
    /// Name a direct call receives.
    #[serde(default)]
    pub chosen_name: Option<String>,
    /// Module file name.
    #[serde(default)]
    pub module: Option<String>,
    /// Exported function name.
    #[serde(default)]
    pub function: Option<String>,
    /// Script text for `caseScript`.
    #[serde(default)]
    pub script: Option<String>,
    /// Log name for `caseScript`.
    #[serde(default)]
    pub log_name: Option<String>,
    /// Seconds bound for `caseScript`.
    #[serde(default)]
    pub seconds: Option<i64>,
    /// Archive path for `checkGuestTest`.
    #[serde(default)]
    pub archive: Option<String>,
    /// Extraction directory for `checkGuestTest`.
    #[serde(default)]
    pub directory: Option<String>,
    /// Host executable path for `installGuestTest`.
    #[serde(default)]
    pub binary_path: Option<String>,
    /// Digest text for `installGuestTest`.
    #[serde(default)]
    pub binary_digest: Option<String>,
    /// Complete replacement contents for control files.
    #[serde(default)]
    pub control_changes: BTreeMap<String, Option<String>>,
    /// The recorded outcome.
    pub outcome: RecordedOutcome,
    /// Recorded command trace,
    /// normalized.
    pub commands: Vec<RecordedCommand>,
    /// Recorded log artifacts,
    /// normalized.
    pub artifacts: RecordedArtifacts,
}

/// Read the typed reference cases.
pub fn read_cases() -> Vec<ReferenceCase> {
    return serde_json::from_str(CASES_JSON).expect("reference cases parse");
}

/// Join marker lines with newlines and a trailing newline.
fn marker_text(markers: &[String]) -> String {
    return format!("{}\n", markers.join("\n"));
}

/// Build the valid control files from the captured marker arrays.
pub fn valid_controls() -> BTreeMap<String, String> {
    let mut controls: BTreeMap<String, String> = BTreeMap::new();
    let markers: Vec<String> = expected_arm_markers();
    // The detached script log carries every marker and its status line.
    controls.insert(
        String::from("lost-event-arm.log"),
        format!("{}DONE=0\n", marker_text(markers.as_slice())),
    );
    // The judge log carries the one line the driver checks.
    controls.insert(
        String::from("lost-event-judge.log"),
        String::from("LOST-EVENTS every case held\n"),
    );
    // The install and fallback logs are empty on success.
    controls.insert(String::from("install-zed-test.log"), String::new());
    controls.insert(String::from("guest-other.log"), String::new());
    // The archive listing names one native binary target.
    controls.insert(
        String::from("tar.list.stdout"),
        String::from("target/debug/deps/native_binary-abc123\n"),
    );
    // The test binary lists both exact test names.
    controls.insert(
        String::from("binary-list.stdout"),
        format!("{ZEDLET_TEST}: test\n{JUDGE_TEST}: test\n"),
    );
    return controls;
}
