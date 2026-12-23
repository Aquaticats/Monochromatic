//! What:
//!  Typed readers for the committed shared-file workload reference corpus and the existing live reports.
//! Why:
//!  Tests compare seeded repository options,
//!  decisions,
//!  expectations and rejection paths against the captured TypeScript oracle without untyped JSON walks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile('fixtures/workload-shared-edits/workload_shared_edits_cases.json', 'utf8'))
//! ```

/// Import the deserializer derive and captured-bytes wire decoder.
/// What:
///     `Deserialize` maps the committed camelCase records to named fields,
///     and `CapturedBytes` reads the Node Buffer JSON shape.
/// Why:
///     Fixture seed files and expected records are compared through typed structures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Buffer } from 'node:buffer';
/// ```
use serde::Deserialize;

/// What:
/// `ExpectationObservation` is one named expectation with its holds flag and detail text.
/// Why:
/// the captured reference document stores its expected expectations as these records.
use crate::commit_invariants_observation::ExpectationObservation;
/// What:
/// `CapturedBytes` is the newtype that reads the Node Buffer wire shape (a list of byte numbers);
/// its sibling `Vec<u8>` would not read the captured JSON shape.
/// Why:
/// each captured seed file carries its bytes in that shape.
use crate::concurrent_report_ledger_model::CapturedBytes;

/// What:
///  The document header naming the captured TypeScript revision and tools.
/// Why:
///  The oracle must remain tied to the commit and runtime that produced it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Source = { revision: string; files: string[]; node: string; git: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceSource {
    /// Captured TypeScript revision.
    pub(crate) revision: String,
    /// Captured TypeScript file paths.
    pub(crate) files: Vec<String>,
    /// Node runtime version.
    pub(crate) node: String,
    /// Git release used in the per-scenario fork label.
    pub(crate) git: String,
}

/// What:
///  The normalization limits the capture declares.
/// Why:
///  A reference corpus must state that no output field was rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Normalization = { normalizedFields: string[]; note: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceNormalization {
    /// Output fields the capture normalized.
    pub(crate) normalized_fields: Vec<String>,
    /// Explanation of the normalization limits.
    pub(crate) note: String,
}

/// What:
///  One TypeScript `Buffer` wire object for a seed file.
/// Why:
///  Repository options store exact seed bytes in that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; bytes: Buffer }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceSeedFile {
    /// Repository-relative seed path.
    pub(crate) path: String,
    /// Exact seed file bytes.
    pub(crate) bytes: CapturedBytes,
}

/// What:
///  One captured TypeScript repository option record.
/// Why:
///  The Rust repository options must match every field and the exact seed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryOptions = { worktree; hooks; hookEvents; signing; seedFiles; ... };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceRepositoryOptions {
    /// Worktree option word.
    pub(crate) worktree: String,
    /// Hooks option word.
    pub(crate) hooks: String,
    /// Registered hook event words.
    pub(crate) hook_events: Vec<String>,
    /// Optional hook mode word.
    #[serde(default)]
    pub(crate) hook_mode: Option<String>,
    /// Whether commits are signed.
    pub(crate) signing: bool,
    /// Optional editor trailer check.
    #[serde(default)]
    pub(crate) editor_trailer: Option<bool>,
    /// Optional after-commit record check.
    #[serde(default)]
    pub(crate) after_commit_records: Option<bool>,
    /// Seed files committed before scenario commands run.
    pub(crate) seed_files: Vec<ReferenceSeedFile>,
}

/// What:
///  The seeded workload decisions recorded for one scenario row.
/// Why:
///  The hunk scenarios record two line indexes and the adjacent scenario records a line and placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { firstFrom?: number; secondFrom?: number; at?: number; placement?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceDecisions {
    /// First agent's hunk start.
    #[serde(default)]
    pub(crate) first_from: Option<usize>,
    /// Second agent's hunk start.
    #[serde(default)]
    pub(crate) second_from: Option<usize>,
    /// First agent's edited line.
    #[serde(default)]
    pub(crate) at: Option<i64>,
    /// Second agent's adjacent placement word.
    #[serde(default)]
    pub(crate) placement: Option<String>,
}

/// What:
///  The intended prepared content recorded by one scenario row.
/// Why:
///  The hunk rows carry three texts while the adjacent rows carry two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { first: string; second: string; combined?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceContent {
    /// First agent's prepared text.
    pub(crate) first: String,
    /// Second agent's prepared text.
    pub(crate) second: String,
    /// Combined merge text for the hunk pair.
    #[serde(default)]
    pub(crate) combined: Option<String>,
}

/// What:
///  One captured arrival entry in a positive-control observation.
/// Why:
///  The observation records both agents reached the preparation marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; arrival: 'marker' | 'settled' | 'timeout' }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceArrival {
    /// Agent label.
    pub(crate) label: String,
    /// Arrival outcome word.
    pub(crate) arrival: String,
}

/// What:
///  One captured text entry for an attempt in a positive-control observation.
/// Why:
///  The test compares the attempt's recorded captured bytes with this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; text: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceCapturedText {
    /// Agent label.
    pub(crate) label: String,
    /// Expected captured UTF-8 text.
    pub(crate) text: String,
}

/// What:
///  One captured attempt exit in a positive-control observation.
/// Why:
///  The test compares the finished attempt exit with the report's recorded exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; exitCode: number }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceExit {
    /// Agent label.
    pub(crate) label: String,
    /// Expected numeric exit code.
    pub(crate) exit_code: i64,
}

/// What:
///  The observed arrivals,
///  captured texts,
///  exits and branch tip of one successful scenario run.
/// Why:
///  These are the facts the workload writes and checks for each seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { arrivals; captured; tip; exits }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceObserved {
    /// Preparation marker waits in agent order.
    pub(crate) arrivals: Vec<ReferenceArrival>,
    /// Captured intended text in agent order.
    pub(crate) captured: Vec<ReferenceCapturedText>,
    /// Branch tip text after both attempts finish.
    pub(crate) tip: String,
    /// Finished exits in agent order.
    pub(crate) exits: Vec<ReferenceExit>,
}

/// What:
///  One seed-and-scenario row of the reference corpus.
/// Why:
///  The tests replay repository options,
///  seeded decisions,
///  expectations and observations from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { seed; gitVersion; scenario; scenarioSeed; repositorySeed; workloadSeed; repositoryOptions; decisions; content; expectations; observed; serviceActions }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceRow {
    /// Top-level seed number.
    pub(crate) seed: u32,
    /// Git release used in the scenario seed label.
    pub(crate) git_version: String,
    /// Scenario catalog name.
    pub(crate) scenario: String,
    /// Derived scenario seed.
    pub(crate) scenario_seed: u32,
    /// Seeded source seed for repository options.
    pub(crate) repository_seed: u32,
    /// Seeded source seed for workload decisions.
    pub(crate) workload_seed: u32,
    /// Captured repository options and seed bytes.
    pub(crate) repository_options: ReferenceRepositoryOptions,
    /// Captured seeded workload decisions.
    pub(crate) decisions: ReferenceDecisions,
    /// Captured intended prepared content.
    pub(crate) content: ReferenceContent,
    /// Captured ordered expectation records.
    pub(crate) expectations: Vec<ExpectationObservation>,
    /// Captured positive-control observation facts.
    pub(crate) observed: ReferenceObserved,
    /// Service actions performed by the shared-file pair in order.
    pub(crate) service_actions: Vec<String>,
}

/// What:
///  One captured rejected helper call.
/// Why:
///  The rejection path pins the error class name and exact message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name; operation; errorName; message }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceError {
    /// Case name.
    pub(crate) name: String,
    /// Operation that rejected.
    pub(crate) operation: String,
    /// JavaScript error class name.
    pub(crate) error_name: String,
    /// Exact rejection message.
    pub(crate) message: String,
}

/// What:
///  One planted unit run and its failing expectation names.
/// Why:
///  The tests replay the TypeScript unit-test failure lists through the Rust expectation helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; failed: string[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceFailureCase {
    /// Case name.
    pub(crate) name: String,
    /// Failing expectation names in reference order.
    pub(crate) failed: Vec<String>,
}

/// What:
///  Captured rejection rows and planted expectation failures.
/// Why:
///  These cases cover the negative behavior of the scenario helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { scenarioErrors; failedExpectationNames }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceAuthority {
    /// Rejected helper call rows.
    pub(crate) scenario_errors: Vec<ReferenceError>,
    /// Planted failed-expectation name rows.
    pub(crate) failed_expectation_names: Vec<ReferenceFailureCase>,
}

/// What:
///  The complete committed shared-file workload reference document.
/// Why:
///  One typed reader feeds every corpus-driven test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReferenceDocument {
    /// Fixture schema version.
    pub(crate) schema_version: u32,
    /// Capture source metadata.
    pub(crate) source: ReferenceSource,
    /// Normalization limits.
    pub(crate) normalization: ReferenceNormalization,
    /// Captured seed-and-scenario rows.
    pub(crate) rows: Vec<ReferenceRow>,
    /// Captured negative cases.
    pub(crate) authority: ReferenceAuthority,
}

/// What:
///  One scenario row from an existing TypeScript suite report.
/// Why:
///  Live comparisons read the verdict,
///  workload digest,
///  exits and violations the TypeScript runner recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { scenario; git; result; workload; exits; violations }
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReferenceReportRow {
    /// Scenario name.
    pub(crate) scenario: String,
    /// Git release.
    pub(crate) git: String,
    /// Report status word.
    pub(crate) result: String,
    /// Workload digest text when the run produced attempts.
    #[serde(default)]
    pub(crate) workload: Option<String>,
    /// Attempt exit strings like `first=0`.
    pub(crate) exits: Vec<String>,
    /// Violation names.
    pub(crate) violations: Vec<String>,
    /// Planted violation names of a positive-control scenario.
    #[serde(default)]
    pub(crate) planted: Option<Vec<String>>,
    /// Skip or failure reason text when the report row carries one.
    #[serde(default)]
    pub(crate) reason: Option<String>,
}

/// What:
///  One committed seed report from the existing TypeScript suite.
/// Why:
///  The tests look up the assigned scenario rows for each seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { seed: number; rows: Row[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReferenceSeedReport {
    /// Suite seed number.
    pub(crate) seed: u32,
    /// Report rows in catalog order.
    pub(crate) rows: Vec<ReferenceReportRow>,
}

/// What:
///  Calculate the reference document from the committed corpus text.
/// Why:
///  Tests share one typed parse of the durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as ReferenceDocument
/// ```
pub(crate) fn reference_document() -> ReferenceDocument {
    // What: Parse the committed JSON embedded at compile time.
    // Why: Tests do not depend on their working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(readFileSync(path, 'utf8'));
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/workload-shared-edits/workload_shared_edits_cases.json"
    ))
    .expect("the shared-file workload reference fixture is JSON");
}

/// What:
///  Parse one existing current-service seed report.
/// Why:
///  Live comparisons use the captured TypeScript suite reports that already live in the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/concurrent-commit-suite/current-service/seed-1.json', 'utf8'))
/// ```
pub(crate) fn seed_report(seed: u32) -> ReferenceSeedReport {
    // What: Select the committed report text by the captured seed number.
    // Why: The corpus uses the three seeds recorded in the current-service folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = `fixtures/concurrent-commit-suite/current-service/seed-${seed}.json`;
    // ```
    let text: &str = match seed {
        0 => include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"),
        1 => include_str!("../fixtures/concurrent-commit-suite/current-service/seed-1.json"),
        4294967295 => {
            include_str!(
                "../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json"
            )
        }
        _ => panic!("unexpected captured seed number {seed}"),
    };
    // What: Decode the report text into typed rows.
    // Why: The comparison reads named fields instead of indexing untyped JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(text).expect("the current-service seed report is JSON");
}
