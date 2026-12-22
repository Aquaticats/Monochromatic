//! What:
//!  Typed records for the committed scenario live observation reader reference corpus.
//! Why:
//!  Tests compare real reader evidence with the captured TypeScript values without untyped field lookups.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync('fixtures/scenario-live-observations/live_reader_cases.json', 'utf8'))
//! ```

/// Import the serialization trait that builds fixture records from JSON.
/// What:
///     `Deserialize` maps each captured camelCase field into a named Rust field.
/// Why:
///     The fixture document is the durable oracle and malformed records must fail clearly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as LiveReaderFixture
/// ```
use serde::Deserialize;

/// Import the ordered map for source file revisions.
/// What:
///     `BTreeMap` stores string keys in sorted order and is a sibling of `HashMap`.
/// Why:
///     The captured file revisions are a fixed name-to-commit map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>
/// ```
use std::collections::BTreeMap;

/// Import the captured JSON repository recipe container.
/// What:
///     `Value` holds the recipe object passed unchanged to the existing repository materializer.
/// Why:
///     The recipe already has a shared typed reader,
/// so this module does not duplicate it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recipe: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// Import the shared ledger records used by pure and notice cases.
/// What:
///     `AttemptRecord` and `AuxiliaryRecord` carry the captured rejection and notice inputs.
/// Why:
///     The live reader receives the same ledger model types the fixture stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
};

/// Import the complete run observation record.
/// What:
///     `RunObservation` is the typed result of `observe_run`.
/// Why:
///     The fixture embeds one expected run observation for direct equality checking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunObservation = Readonly<{ attempts: ...; fsck: ... }>;
/// ```
use crate::commit_invariants_observation::RunObservation;

/// What:
///  Captured source revision and runtime versions.
/// Why:
///  Tests and readers can see which TypeScript state the oracle describes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureSource = { revision: string; files: string[]; fileRevisions: Record<string,string>; node: string; git: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureSource {
    /// Checkout revision captured.
    pub revision: String,
    /// Captured TypeScript source paths.
    pub files: Vec<String>,
    /// Last changing revision of each captured file.
    pub file_revisions: BTreeMap<String, String>,
    /// Node runtime version.
    pub node: String,
    /// Git version.
    pub git: String,
}

/// What:
///  Recorded normalization limits of the capture.
/// Why:
///  The durable oracle states which fields varied between captures and how they were pinned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { fields: string[]; note: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureNormalization {
    /// Normalized output fields.
    pub fields: Vec<String>,
    /// Explanation of the normalization.
    pub note: String,
}

/// What:
///  Paths of the controlled directory tree used by common-entry reads.
/// Why:
///  Tests recreate the exact tree whose recursive listing was captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { files: string[]; emptyDirectories: string[]; notADirectoryFile: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ControlledTree {
    /// Files created under the controlled directory.
    pub files: Vec<String>,
    /// Empty directories created under the controlled directory.
    pub empty_directories: Vec<String>,
    /// File at the root used for the non-directory rejection case.
    pub not_a_directory_file: String,
}

/// What:
///  One captured history commit value.
/// Why:
///  Expected history rows use symbolic commit tokens and messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { oid: string; parent?: string; message: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureHistoryCommit {
    /// Captured commit token.
    pub oid: String,
    /// Captured first-parent token when present.
    #[serde(default)]
    pub parent: Option<String>,
    /// Full commit message.
    pub message: String,
}

/// What:
///  The expected bytes or absence of a path read.
/// Why:
///  Tree and worktree reads share the same accepted result shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'present'; bytes: number[] } | { kind: 'absent' }
/// ```
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum FixtureBytesExpectation {
    /// Bytes were present.
    Present {
        /// Exact captured bytes.
        bytes: Vec<u8>,
    },
    /// The path was absent.
    Absent,
}

/// What:
///  The expected result of a three-way merge.
/// Why:
///  Merge reads resolve to exact bytes or a conflict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'merged'; bytes: number[] } | { kind: 'conflict' }
/// ```
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum FixtureMergeExpectation {
    /// The merge completed cleanly.
    Merged {
        /// Exact merged bytes.
        bytes: Vec<u8>,
    },
    /// The three inputs conflicted.
    Conflict,
}

/// What:
///  One normalized settled process outcome.
/// Why:
///  Expected process results pin exit code,
///  signal and streams while duration is normalized to zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode: number; signal?: string; stdout: string; stderr: string; durationMs: 0 }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureOutcome {
    /// Exit code value.
    pub exit_code: f64,
    /// Terminating signal name when present.
    #[serde(default)]
    pub signal: Option<String>,
    /// Standard output text.
    pub stdout: String,
    /// Standard error text.
    pub stderr: String,
    /// Normalized duration value.
    #[serde(default)]
    pub duration_ms: f64,
}

/// What:
///  Repository worktree kind named by a history case.
/// Why:
///  Cases run on the main worktree,
///  an empty repository or a plain non-repository folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'main' | 'empty' | 'notRepo'
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FixtureWorktree {
    /// Main scenario repository worktree.
    Main,
    /// Initialized repository with no commits.
    Empty,
    /// Folder that is not a Git repository.
    NotRepo,
}

/// What:
///  Executable choice named by a process case.
/// Why:
///  Rejection cases need the absent executable while accepted cases use real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'realGit' | 'missingGit'
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FixtureProgram {
    /// The repository's real Git executable.
    RealGit,
    /// The fixture's absent executable path.
    MissingGit,
}

/// What:
///  Directory choice named by a common-entry case.
/// Why:
///  Cases read the controlled tree,
///  a missing path and a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'controlled' | 'missing' | 'file'
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FixtureCommonDirectory {
    /// Controlled directory tree under the fixture root.
    Controlled,
    /// Absent directory path.
    Missing,
    /// Regular file path used as a directory.
    File,
}

/// What:
///  Common-directory variant named by a leftover error case.
/// Why:
///  Leftover reads reject a missing common directory and a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'missing' | 'file'
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FixtureLeftoverCommonDirectory {
    /// Absent common directory.
    Missing,
    /// Regular file used as the common directory.
    File,
}

/// What:
///  One captured history read case.
/// Why:
///  Tests replay accepted and rejected history reads on the fixture repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; worktree: string; realGit?: string; expected?: HistoryCommit[]; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReadHistoryCase {
    /// Case name.
    pub name: String,
    /// Worktree to read.
    pub worktree: FixtureWorktree,
    /// Present when the case uses the missing Git executable.
    #[serde(default)]
    pub real_git: Option<String>,
    /// Expected commits.
    #[serde(default)]
    pub expected: Option<Vec<FixtureHistoryCommit>>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured tree-byte read case.
/// Why:
///  Tests pin present bytes,
///  absent paths and rejected commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; commit: string; path: string; realGit?: string; expected?: ...; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TreeBytesCase {
    /// Case name.
    pub name: String,
    /// Commit token or literal revision.
    pub commit: String,
    /// Repository-relative path.
    pub path: String,
    /// Present when the case uses the missing Git executable.
    #[serde(default)]
    pub real_git: Option<String>,
    /// Expected bytes or absence.
    #[serde(default)]
    pub expected: Option<FixtureBytesExpectation>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured ancestry read case.
/// Why:
///  Tests pin local and remote ancestry answers and rejected executables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; oid: string; ref: string; gitDir?: string; realGit?: string; expected?: boolean; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct IsAncestorCase {
    /// Case name.
    pub name: String,
    /// Commit token or literal revision.
    pub oid: String,
    /// Reference compared against.
    #[serde(rename = "ref")]
    pub reference: String,
    /// Present when the case checks the bare remote Git directory.
    #[serde(default)]
    pub git_dir: Option<String>,
    /// Present when the case uses the missing Git executable.
    #[serde(default)]
    pub real_git: Option<String>,
    /// Expected ancestry answer.
    #[serde(default)]
    pub expected: Option<bool>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured changed-path read case.
/// Why:
///  Tests pin changed path lists and unknown-commit rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; commit: string; expected?: string[]; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ChangedPathsCase {
    /// Case name.
    pub name: String,
    /// Commit token or literal revision.
    pub commit: String,
    /// Expected changed paths.
    #[serde(default)]
    pub expected: Option<Vec<String>>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured first-parent chain case.
/// Why:
///  Tests pin chain endpoints,
///  bounds and rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; newest: string; oldest: string; expected?: string[]; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FirstParentChainCase {
    /// Case name.
    pub name: String,
    /// Newest commit token or literal revision.
    pub newest: String,
    /// Oldest commit token or literal revision.
    pub oldest: String,
    /// Expected token chain.
    #[serde(default)]
    pub expected: Option<Vec<String>>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured three-way merge case.
/// Why:
///  Tests pin clean merged bytes and conflicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; current: number[]; base: number[]; other: number[]; expected: ... }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct MergeOntoCase {
    /// Case name.
    pub name: String,
    /// Landed parent bytes.
    pub current: Vec<u8>,
    /// Base bytes.
    pub base: Vec<u8>,
    /// Captured bytes.
    pub other: Vec<u8>,
    /// Expected merge result.
    pub expected: FixtureMergeExpectation,
}

/// What:
///  One captured checked Git text case.
/// Why:
///  Tests pin successful output and checked-command rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; args: string[]; realGit?: string; expected?: string; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GitTextCase {
    /// Case name.
    pub name: String,
    /// Complete Git arguments.
    pub args: Vec<String>,
    /// Present when the case uses the missing Git executable.
    #[serde(default)]
    pub real_git: Option<String>,
    /// Expected standard output text.
    #[serde(default)]
    pub expected: Option<String>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured settled process case.
/// Why:
///  Tests pin returned outcomes and start rejection without running a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; program: 'realGit' | 'missingGit'; args: string[]; expected?: ...; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RunProcessCase {
    /// Case name.
    pub name: String,
    /// Executable choice.
    pub program: FixtureProgram,
    /// Complete arguments after the program.
    pub args: Vec<String>,
    /// Expected settled outcome.
    #[serde(default)]
    pub expected: Option<FixtureOutcome>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured checked bytes command case.
/// Why:
///  Tests pin exact binary output and rejection text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; args: string[]; expected?: number[]; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RunBytesCase {
    /// Case name.
    pub name: String,
    /// Complete arguments after real Git.
    pub args: Vec<String>,
    /// Expected exact standard output bytes.
    #[serde(default)]
    pub expected: Option<Vec<u8>>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured worktree read case.
/// Why:
///  Tests pin present bytes,
///  absence and filesystem rejection messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; path: string; expected?: ...; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReadWorktreeCase {
    /// Case name.
    pub name: String,
    /// Repository-relative path.
    pub path: String,
    /// Expected bytes or absence.
    #[serde(default)]
    pub expected: Option<FixtureBytesExpectation>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured recursive common-entry listing case.
/// Why:
///  Tests pin sorted recursive entries and filesystem rejection messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; directory: 'controlled' | 'missing' | 'file'; expected?: string[]; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReadCommonEntriesCase {
    /// Case name.
    pub name: String,
    /// Directory choice.
    pub directory: FixtureCommonDirectory,
    /// Expected sorted recursive entries.
    #[serde(default)]
    pub expected: Option<Vec<String>>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured leftover-classification case.
/// Why:
///  Tests pin exact distinct sorted leftover roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; entries: string[]; expected: string[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ClassifyLeftoversCase {
    /// Case name.
    pub name: String,
    /// Relative entries supplied to the classifier.
    pub entries: Vec<String>,
    /// Expected sorted roots.
    pub expected: Vec<String>,
}

/// What:
///  One captured push rejection surfacing case.
/// Why:
///  Tests pin the pure decision over ledger records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; attempt: AttemptRecord; attempts: AttemptRecord[]; auxiliaries: AuxiliaryRecord[]; expected: boolean }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RejectionReachedPersonCase {
    /// Case name.
    pub name: String,
    /// Attempt under observation.
    pub attempt: AttemptRecord,
    /// Every recorded attempt.
    pub attempts: Vec<AttemptRecord>,
    /// Every recorded auxiliary.
    pub auxiliaries: Vec<AuxiliaryRecord>,
    /// Expected decision.
    pub expected: bool,
}

/// What:
///  Expected ledger effect of one push notice display case.
/// Why:
///  A notice runs one auxiliary command and records it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { auxiliaries: AuxiliaryRecord[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ShowPushNoticesExpectation {
    /// Expected auxiliary records after the call.
    pub auxiliaries: Vec<AuxiliaryRecord>,
}

/// What:
///  One captured push notice display case.
/// Why:
///  Tests pin absent,
///  empty,
///  notice-present and notice-path-is-file behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; expected?: ...; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ShowPushNoticesCase {
    /// Case name naming the notice directory state.
    pub name: String,
    /// Expected auxiliary records.
    #[serde(default)]
    pub expected: Option<ShowPushNoticesExpectation>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  One captured leftover read rejection case.
/// Why:
///  Tests pin the missing and regular-file common-directory rejections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; commonDir: 'missing' | 'file'; expectedError: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FindLeftoversCase {
    /// Case name.
    pub name: String,
    /// Common-directory variant.
    pub common_dir: FixtureLeftoverCommonDirectory,
    /// Expected normalized rejection message.
    pub expected_error: String,
}

/// What:
///  One captured complete run observation case.
/// Why:
///  Tests pin useful evidence and missing-Git rejection through `observe_run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; realGit?: string; expected?: RunObservation; expectedError?: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ObserveRunCase {
    /// Case name.
    pub name: String,
    /// Present when the case uses the missing Git executable.
    #[serde(default)]
    pub real_git: Option<String>,
    /// Expected complete observation.
    #[serde(default)]
    pub expected: Option<RunObservation>,
    /// Expected normalized rejection message.
    #[serde(default)]
    pub expected_error: Option<String>,
}

/// What:
///  Every case list in the committed reference document.
/// Why:
///  Tests iterate each typed list through one fixture reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readHistory: ...; treeBytes: ...; ... }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureCases {
    /// History read cases.
    pub read_history: Vec<ReadHistoryCase>,
    /// Tree byte cases.
    pub tree_bytes: Vec<TreeBytesCase>,
    /// Ancestry cases.
    pub is_ancestor: Vec<IsAncestorCase>,
    /// Changed path cases.
    pub changed_paths: Vec<ChangedPathsCase>,
    /// First-parent chain cases.
    pub first_parent_chain: Vec<FirstParentChainCase>,
    /// Three-way merge cases.
    pub merge_onto: Vec<MergeOntoCase>,
    /// Checked Git text cases.
    pub git_text: Vec<GitTextCase>,
    /// Settled process cases.
    pub run_process: Vec<RunProcessCase>,
    /// Checked bytes cases.
    pub run_bytes: Vec<RunBytesCase>,
    /// Worktree read cases.
    pub read_worktree: Vec<ReadWorktreeCase>,
    /// Common-entry cases.
    pub read_common_entries: Vec<ReadCommonEntriesCase>,
    /// Leftover classification cases.
    pub classify_leftovers: Vec<ClassifyLeftoversCase>,
    /// Push rejection cases.
    pub rejection_reached_person: Vec<RejectionReachedPersonCase>,
    /// Push notice cases.
    pub show_push_notices: Vec<ShowPushNoticesCase>,
    /// Leftover read rejection cases.
    pub find_leftovers: Vec<FindLeftoversCase>,
    /// Complete run observation cases.
    pub observe_run: Vec<ObserveRunCase>,
}

/// What:
///  The complete committed reference document.
/// Why:
///  One typed value carries metadata and every case group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1; source: ...; normalization: ...; repository: ...; controlledTree: ...; cases: ... }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LiveReaderFixture {
    /// Fixture schema version.
    pub schema_version: u32,
    /// Captured source metadata.
    pub source: FixtureSource,
    /// Normalization limits.
    pub normalization: FixtureNormalization,
    /// Repository recipe passed to the existing materializer.
    pub repository: Value,
    /// Controlled directory tree setup.
    pub controlled_tree: ControlledTree,
    /// Captured case groups.
    pub cases: FixtureCases,
}
