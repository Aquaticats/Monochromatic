//! What:
//!  Typed loading of the committed propagation guest reference corpus.
//! Why:
//!  The corpus is the durable oracle for every captured case,
//!  command,
//!  environment,
//!  artifact and refusal.

use serde::Deserialize;
use std::collections::BTreeMap;

/// The committed cases document baked into the test binary.
const CASES_JSON: &str = include_str!("../../fixtures/guest-propagation/cases.json");

/// The fixed sample Rust source materialized into the snapshot tree.
pub const SAMPLE_RUST_FIXTURE: &str =
    include_str!("../../fixtures/guest-propagation/sample_library.rs.fixture");

/// The fixed sample manifest materialized into the snapshot tree.
pub const SAMPLE_MANIFEST_FIXTURE: &str =
    include_str!("../../fixtures/guest-propagation/Cargo.toml.fixture");

/// One recorded command invocation with its selected child environment.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedCommand {
    /// The program word.
    pub program: String,
    /// Its whole argument array.
    pub arguments: Vec<String>,
    /// The selected environment variables present in the child.
    pub environment: BTreeMap<String, String>,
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
    /// The error class name.
    pub name: String,
    /// The error message.
    pub message: String,
}

/// The outcome one reference case records.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedOutcome {
    /// Exit status of the child process.
    pub exit: i32,
    /// Standard output of the child process.
    pub stdout: String,
    /// Standard error of the child process.
    pub stderr: String,
    /// Parsed error class and message.
    pub error: Option<RecordedError>,
}

/// One reference case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct ReferenceCase {
    /// The case name.
    pub name: String,
    /// Command line words with `<case>` placeholders.
    pub argv: Vec<String>,
    /// Backend environment word,
    /// absent or null when none was named.
    pub backend: Option<String>,
    /// Whether a named `CHECK_HOME` was set.
    pub check_home: bool,
    /// Complete replacement contents for control files.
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

/// The top-level cases document.
#[derive(Deserialize)]
struct CasesDocument {
    /// Every captured case in order.
    cases: Vec<ReferenceCase>,
}

/// Read the typed reference cases.
pub fn read_cases() -> Vec<ReferenceCase> {
    // Parse the committed JSON document.
    // Why: Every case is compared by typed records rather than raw maps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // JSON.parse(readFileSync('cases.json', 'utf8')).cases;
    // ```
    let document: CasesDocument = serde_json::from_str(CASES_JSON).expect("reference cases parse");
    return document.cases;
}
