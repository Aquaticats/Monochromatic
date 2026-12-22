//! What:
//!  Typed readers for the committed workload index and replay degradation reference fixtures.
//! Why:
//!  The Rust tests compare captured TypeScript outputs and rejections through named records
//!  instead of passing untyped JSON values through every assertion.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile('fixtures/workload-index-and-degradation/workload-index-and-degradation.json', 'utf8'))
//! ```

/// Import the expectation observation record.
/// What:
///     `ExpectationObservation` is one named holds and detail expectation.
/// Why:
///     Accepted workload cases compare their returned expectations with this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = { name: string; holds: boolean; detail: string };
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import captured bytes and ledger records.
/// What:
///     `AttemptRecord`,
/// `AuxiliaryRecord` and `CapturedBytes` are the shared ledger shapes.
/// Why:
///     Fixture cases store ledger snapshots and Node Buffer wire bytes through these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LedgerSnapshot = { worktree; staged; attempts; auxiliaries };
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    CapturedBytes,
    ContentState,
};
/// Import the deserializer and serializer derives.
/// What:
///     `Deserialize` builds typed fixture records and `Serialize` writes comparison records.
/// Why:
///     The committed JSON document is the oracle for both readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as Fixture
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the sorted environment map.
/// What:
///     `BTreeMap<String, String>` stores invocation environments in sorted key order.
/// Why:
///     Captured invocations keep complete environments by variable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>;
/// ```
use std::collections::BTreeMap;

/// What:
///  The TypeScript revision and files a fixture was captured from.
/// Why:
///  Tests verify the oracle names its captured source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { revision: string; files: string[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureSource {
    /// Captured TypeScript revision.
    pub(crate) revision: String,
    /// Captured source file paths.
    pub(crate) files: Vec<String>,
}

/// What:
///  The normalization limits a fixture document records.
/// Why:
///  Tests verify sorting and zeroed timing are declared rather than hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { normalizedFields: string[]; note: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureNormalization {
    /// Output fields the capture normalized.
    pub(crate) normalized_fields: Vec<String>,
    /// Explanation of the stand-in inputs and normalized fields.
    pub(crate) note: String,
}

/// What:
///  The complete fixture document.
/// Why:
///  One reader covers the repository option rows and every workload case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1; source; normalization; repositoryOptions; workloads }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct WorkloadFixture {
    /// Fixture schema version.
    pub(crate) schema_version: u32,
    /// Captured TypeScript revision and files.
    pub(crate) source: FixtureSource,
    /// Declared normalization limits.
    pub(crate) normalization: FixtureNormalization,
    /// Captured repository option cases in scenario and seed order.
    pub(crate) repository_options: Vec<RepositoryOptionsCase>,
    /// Captured workload cases in fixed order.
    pub(crate) workloads: Vec<FixtureWorkloadCase>,
}

/// What:
///  One captured repository option case.
/// Why:
///  Tests verify the exact scenario seed,
///  repository fork seed and complete option record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { scenario; seed; scenarioSeed; repositorySeed; options }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RepositoryOptionsCase {
    /// Scenario name.
    pub(crate) scenario: String,
    /// Run seed.
    pub(crate) seed: u32,
    /// Derived scenario seed.
    pub(crate) scenario_seed: u32,
    /// Seeded source passed to the repository option function.
    pub(crate) repository_seed: u32,
    /// Complete captured option record.
    pub(crate) options: FixtureRepositoryOptions,
}

/// What:
///  Captured repository options in the TypeScript field names.
/// Why:
///  Tests convert these into the typed Rust option record before comparing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// RepositoryOptions
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureRepositoryOptions {
    /// Worktree kind word.
    pub(crate) worktree: String,
    /// Hook source word.
    pub(crate) hooks: String,
    /// Hook event words.
    pub(crate) hook_events: Vec<String>,
    /// Optional hook mode word.
    #[serde(default)]
    pub(crate) hook_mode: Option<String>,
    /// Whether commits are signed.
    pub(crate) signing: bool,
    /// Optional editor trailer check.
    #[serde(default)]
    pub(crate) editor_trailer: Option<bool>,
    /// Optional after-commit records check.
    #[serde(default)]
    pub(crate) after_commit_records: Option<bool>,
    /// Seed files with exact path and bytes.
    pub(crate) seed_files: Vec<FixtureFile>,
}

/// What:
///  One captured file path with exact bytes.
/// Why:
///  Seed files and worktree files use the same Node Buffer wire shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; bytes: Buffer }
/// ```
#[derive(Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureFile {
    /// Repository-relative path.
    pub(crate) path: String,
    /// Exact file bytes.
    pub(crate) bytes: CapturedBytes,
}

/// What:
///  One captured interleave schedule step.
/// Why:
///  Index writer cases record the seeded schedule decision beside the workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { actor: number; position: number }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureInterleaveStep {
    /// Actor index.
    pub(crate) actor: usize,
    /// Operation position in that actor's sequence.
    pub(crate) position: usize,
}

/// What:
///  The seeded decisions recorded beside a workload case.
/// Why:
///  Tests check which schedule and jitter facts the capture pins for each scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { stagedPaths?; interleave?; workerCount?; offsets? }
/// ```
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureDecisions {
    /// Staging path names in worker path order.
    #[serde(default)]
    pub(crate) staged_paths: Vec<String>,
    /// Seeded commit and staging interleave order.
    #[serde(default)]
    pub(crate) interleave: Vec<FixtureInterleaveStep>,
    /// Seeded burst worker count.
    #[serde(default)]
    pub(crate) worker_count: Option<u32>,
    /// Seeded burst start offsets in milliseconds.
    #[serde(default)]
    pub(crate) offsets: Vec<i64>,
}

/// What:
///  One normalized ledger snapshot in the captured fixture shape.
/// Why:
///  Accepted and rejected workload cases compare recorded writes and attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// LedgerSnapshot
/// ```
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureLedger {
    /// Sortable worktree content entries.
    pub(crate) worktree: Vec<FixtureWorktreeEntry>,
    /// Staged paths in recorded order.
    pub(crate) staged: Vec<String>,
    /// Finished attempts sorted by label.
    pub(crate) attempts: Vec<AttemptRecord>,
    /// Finished auxiliaries in recorded order.
    pub(crate) auxiliaries: Vec<AuxiliaryRecord>,
}

/// What:
///  One worktree entry of a captured ledger snapshot.
/// Why:
///  Content states keep the digest computed from exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [path, ContentState]
/// ```
#[derive(Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureWorktreeEntry {
    /// Repository path.
    pub(crate) path: String,
    /// Recorded content state.
    pub(crate) content: ContentState,
}

/// What:
///  One captured process invocation.
/// Why:
///  Tests compare wrapper and real-Git arguments,
///  directories,
///  environments and command kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind; command; args; cwd; env }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureInvocation {
    /// Kind word `wrapper` or `real-git`.
    pub(crate) kind: String,
    /// Executable path or name.
    pub(crate) command: String,
    /// Argument vector.
    pub(crate) args: Vec<String>,
    /// Working directory.
    pub(crate) cwd: String,
    /// Complete child environment.
    pub(crate) env: BTreeMap<String, String>,
}

/// What:
///  One captured rejected workload error.
/// Why:
///  Rejected cases pin the TypeScript error name and normalized message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; message: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureError {
    /// TypeScript error class name.
    pub(crate) name: String,
    /// Normalized error message.
    pub(crate) message: String,
}

/// What:
///  One captured workload case.
/// Why:
///  Tests replay every fixed seed and failure mode against the Rust workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { scenario; seed; scenarioSeed; workloadSeed; gitVersion; mode; decisions; files; ledger; invocations; expectations?; workloadDigest?; error? }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureWorkloadCase {
    /// Scenario name.
    pub(crate) scenario: String,
    /// Run seed.
    pub(crate) seed: u32,
    /// Derived scenario seed.
    pub(crate) scenario_seed: u32,
    /// Loaded workload generator seed.
    pub(crate) workload_seed: u32,
    /// Git version passed to the scenario context.
    pub(crate) git_version: String,
    /// Stand-in behavior mode word.
    pub(crate) mode: String,
    /// Seeded decisions captured beside the run.
    pub(crate) decisions: FixtureDecisions,
    /// Worktree files captured after the run.
    pub(crate) files: Vec<FixtureFile>,
    /// Normalized ledger snapshot after the run.
    pub(crate) ledger: FixtureLedger,
    /// Sorted wrapper and real-Git invocations for accepted cases.
    pub(crate) invocations: Vec<FixtureInvocation>,
    /// Returned expectations for accepted cases.
    #[serde(default)]
    pub(crate) expectations: Option<Vec<ExpectationObservation>>,
    /// Workload digest for accepted cases.
    #[serde(default)]
    pub(crate) workload_digest: Option<String>,
    /// Rejection record for rejected cases.
    #[serde(default)]
    pub(crate) error: Option<FixtureError>,
}

/// What:
///  Parse the committed fixture document.
/// Why:
///  One parser serves every control of this workload module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseWorkloadFixture(text)
/// ```
pub(crate) fn parse_fixture(text: &str) -> Result<WorkloadFixture, String> {
    return serde_json::from_str::<WorkloadFixture>(text)
        .map_err(|error| return format!("the workload fixture is not valid: {error}"));
}
