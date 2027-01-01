//! What:
//!  The observation records consumed by the concurrency invariant checker.
//! Why:
//!  The observation gatherer reduces repositories and service records to these plain typed records,
//!  so the checker stays pure and testable without Git,
//!  processes or clocks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { AttemptObservation, AuxiliaryObservation, ContentState, LandingObservation,
//! //   PathLanding, RunObservation, StagedDifference, Violation, WorktreeExpectation }
//! //   from './invariant-model-fixture.ts';
//! ```

/// Import the serde derive macros used to replay captured JSON observations.
/// What:
///     `Deserialize` builds each typed record from the committed fixture JSON,
///     and `Serialize` writes records back for equality checks.
/// Why:
///     The captured corpus is the durable oracle,
///     so the Rust checker must read the same camelCase JSON shapes the TypeScript gatherer produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The TypeScript types are erased; JSON.parse returns plain objects.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  Path content at one point:
///  absent,
///  or present with a SHA-256 digest of its bytes.
/// Why:
///  The checker compares worktree,
///  index and landed content without reading file bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContentState =
///   | { state: 'absent' }
///   | { state: 'present'; digest: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase", deny_unknown_fields)]
pub enum ContentState {
    /// What:
    ///  The path does not exist.
    /// Why:
    ///  Absent worktree or landed content is distinct from a present file with an empty digest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { state: 'absent' }
    /// ```
    Absent,
    /// What:
    ///  The path exists with the recorded SHA-256 digest.
    /// Why:
    ///  `String` owns the hex digest so observations and violations outlive the JSON parse.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { state: 'present'; digest: string }
    /// ```
    Present {
        /// What:
        ///  Lowercase hexadecimal SHA-256 digest of the file bytes.
        /// Why:
        ///  Equal digests prove equal content without retaining the bytes.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// digest: string;
        /// ```
        digest: String,
    },
}

/// What:
///  Landed content of one selected path and every content the invariant accepts for it.
/// Why:
///  A landed path may match the captured bytes or a clean three-way merge of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathLanding = Readonly<{
///   path: string;
///   landed: ContentState;
///   acceptable: readonly ContentState[];
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PathLanding {
    /// What:
    ///  Repository path relative to the worktree.
    /// Why:
    ///  Diagnostics name the path whose landed bytes did not match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    pub path: String,
    /// What:
    ///  Content recorded in the landed commit.
    /// Why:
    ///  The checker compares it with each acceptable state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// landed: ContentState;
    /// ```
    pub landed: ContentState,
    /// What:
    ///  Captured bytes followed by clean merges accepted for this path.
    /// Why:
    ///  The commit may land a clean merge rather than byte-identical captured content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// acceptable: readonly ContentState[];
    /// ```
    pub acceptable: Vec<ContentState>,
}

/// What:
///  Hook-derived facts present only in scenarios that install the corresponding hook.
/// Why:
///  Missing facts mean the scenario did not check that hook,
///  while `false` and `0` are real failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookObservation = Readonly<{
///   editorTrailer?: boolean;
///   afterCommitRecords?: number;
///   signatureValid?: boolean;
/// }>;
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HookObservation {
    /// What:
    ///  Whether the landed message carries the editor trailer.
    /// Why:
    ///  Only an explicit `false` violates `editor-trailer`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// editorTrailer?: boolean;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor_trailer: Option<bool>,
    /// What:
    ///  Count of settled after-commit push records for the landed commit.
    /// Why:
    ///  `u32` holds a non-negative record count rather than a stringly value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// afterCommitRecords?: number;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_commit_records: Option<u32>,
    /// What:
    ///  Whether `git verify-commit` accepted the landed commit.
    /// Why:
    ///  Only an explicit `false` violates `signature-valid`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signatureValid?: boolean;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_valid: Option<bool>,
}

/// What:
///  One history commit carrying an attempt's token.
/// Why:
///  Landing checks need branch,
///  scope,
///  bytes,
///  remote containment and hook facts from one commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LandingObservation = Readonly<{
///   oid: string;
///   onExpectedBranch: boolean;
///   changedPaths: readonly string[];
///   paths: readonly PathLanding[];
///   remoteContains: boolean;
///   onAmendedPublishedHistory: boolean;
///   hooks?: HookObservation;
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LandingObservation {
    /// What:
    ///  Commit ID of the landed commit.
    /// Why:
    ///  Diagnostics display its required twelve-unit prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// oid: string;
    /// ```
    pub oid: String,
    /// What:
    ///  Whether the branch named at invocation reaches this commit.
    /// Why:
    ///  A commit on another branch is not a landing on the expected branch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onExpectedBranch: boolean;
    /// ```
    pub on_expected_branch: bool,
    /// What:
    ///  Paths the commit changes against its first parent.
    /// Why:
    ///  The checker reports any path outside the attempt's selection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changedPaths: readonly string[];
    /// ```
    pub changed_paths: Vec<String>,
    /// What:
    ///  Per selected path landing entries.
    /// Why:
    ///  Each entry compares landed bytes against acceptable content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paths: readonly PathLanding[];
    /// ```
    pub paths: Vec<PathLanding>,
    /// What:
    ///  Whether the remote branch copy reaches the landed commit.
    /// Why:
    ///  Auto-push obligations require the remote to contain a successful commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remoteContains: boolean;
    /// ```
    pub remote_contains: bool,
    /// What:
    ///  Whether the commit sits on an amend of already-published history.
    /// Why:
    ///  An amended published history cannot fast-forward remotely.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onAmendedPublishedHistory: boolean;
    /// ```
    pub on_amended_published_history: bool,
    /// What:
    ///  Hook facts recorded for the scenario,
    ///  when any.
    /// Why:
    ///  Absent facts leave hook invariants inactive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hooks?: HookObservation;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hooks: Option<HookObservation>,
}

/// What:
///  One commit attempt and what history shows for it.
/// Why:
///  Landing count,
///  event issues and landing checks describe one attempt's outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptObservation = Readonly<{
///   label: string;
///   exitCode: number;
///   killed: boolean;
///   selectedPaths: readonly string[];
///   landings: readonly LandingObservation[];
///   eventIssues: readonly string[];
///   landedEventOid?: string;
///   requiresRemote: boolean;
///   pushRejectionSurfaced: boolean;
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttemptObservation {
    /// What:
    ///  Human-readable attempt label.
    /// Why:
    ///  Violation subjects name the attempt that failed an invariant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  Process exit code,
    ///  with `-1` used when the harness killed the process group.
    /// Why:
    ///  `i32` holds the TS exit code and its negative killed sentinel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode: number;
    /// ```
    pub exit_code: i32,
    /// What:
    ///  Whether the harness killed the process group on purpose.
    /// Why:
    ///  A killed attempt may land zero or one time instead of a non-zero exit landing nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// killed: boolean;
    /// ```
    pub killed: bool,
    /// What:
    ///  Paths the attempt selected.
    /// Why:
    ///  A landed commit may change only these paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selectedPaths: readonly string[];
    /// ```
    pub selected_paths: Vec<String>,
    /// What:
    ///  Every history commit whose message carries the attempt's token.
    /// Why:
    ///  Landing count and contents decide the landed-once and landing invariants.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// landings: readonly LandingObservation[];
    /// ```
    pub landings: Vec<LandingObservation>,
    /// What:
    ///  JSONL decoding and exit-contract problems.
    /// Why:
    ///  Each missing or corrupted event control is reported as an `exit-events` violation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// eventIssues: readonly string[];
    /// ```
    pub event_issues: Vec<String>,
    /// What:
    ///  Commit ID from the JSONL `commit-landed` event,
    ///  when emitted.
    /// Why:
    ///  A failed attempt may land only when this event names the landed commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// landedEventOid?: string;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landed_event_oid: Option<String>,
    /// What:
    ///  Whether auto-push applies to this attempt.
    /// Why:
    ///  Remote containment and rejection surfacing apply only when push is required.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requiresRemote: boolean;
    /// ```
    pub requires_remote: bool,
    /// What:
    ///  Whether the wrapper surfaced a non-fast-forward auto-push rejection.
    /// Why:
    ///  This exempts an amended published history from remote containment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pushRejectionSurfaced: boolean;
    /// ```
    pub push_rejection_surfaced: bool,
}

/// What:
///  One non-commit wrapper command such as `git add` or `git status`.
/// Why:
///  A required command must succeed,
///  and its event contract issues are reported separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AuxiliaryObservation = Readonly<{
///   label: string;
///   exitCode: number;
///   mustSucceed: boolean;
///   eventIssues: readonly string[];
///   stderrTail?: string;
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuxiliaryObservation {
    /// What:
    ///  Human-readable command label.
    /// Why:
    ///  Violation subjects name the command that failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  Process exit code.
    /// Why:
    ///  Non-zero fails a command that must succeed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode: number;
    /// ```
    pub exit_code: i32,
    /// What:
    ///  Whether the accepted design requires this command to succeed.
    /// Why:
    ///  Optional commands may fail without violating `command-succeeds`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mustSucceed: boolean;
    /// ```
    pub must_succeed: bool,
    /// What:
    ///  JSONL decoding and exit-contract problems.
    /// Why:
    ///  Each issue becomes an `exit-events` violation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// eventIssues: readonly string[];
    /// ```
    pub event_issues: Vec<String>,
    /// What:
    ///  Last lines of standard error for the failure detail.
    /// Why:
    ///  A failed required command reports its tail when one was recorded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderrTail?: string;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stderr_tail: Option<String>,
}

/// What:
///  Worktree path whose final bytes the harness knows.
/// Why:
///  A lost or changed worktree edit violates `worktree-preserved`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreeExpectation = Readonly<{
///   path: string;
///   expected: ContentState;
///   actual: ContentState;
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorktreeExpectation {
    /// What:
    ///  Repository path.
    /// Why:
    ///  Diagnostics name the affected path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    pub path: String,
    /// What:
    ///  Content the harness wrote last.
    /// Why:
    ///  Expected content must survive the run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expected: ContentState;
    /// ```
    pub expected: ContentState,
    /// What:
    ///  Content found after the run.
    /// Why:
    ///  Comparison with expected content detects lost or altered edits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// actual: ContentState;
    /// ```
    pub actual: ContentState,
}

/// What:
///  Path whose real-index entry differs from `HEAD` after the run.
/// Why:
///  The checker separates harness-staged paths from index reverts and drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedDifference = Readonly<{
///   path: string;
///   expectedByHarness: boolean;
///   revertsLandedContent: boolean;
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StagedDifference {
    /// What:
    ///  Repository path.
    /// Why:
    ///  Diagnostics name the index path that drifted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    pub path: String,
    /// What:
    ///  Whether the harness itself staged this difference.
    /// Why:
    ///  Expected staging is not a violation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expectedByHarness: boolean;
    /// ```
    pub expected_by_harness: bool,
    /// What:
    ///  Whether the staged blob equals content a landed commit replaced.
    /// Why:
    ///  Such staging would silently revert landed work on the next commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// revertsLandedContent: boolean;
    /// ```
    pub reverts_landed_content: bool,
}

/// What:
///  Result of `git fsck --strict` after the run.
/// Why:
///  Any non-zero exit or non-empty output violates `fsck-clean`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FsckObservation = Readonly<{ exitCode: number; output: string }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FsckObservation {
    /// What:
    ///  Exit code of the fsck process.
    /// Why:
    ///  `i32` matches process exit statuses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode: number;
    /// ```
    pub exit_code: i32,
    /// What:
    ///  Combined stdout and stderr text.
    /// Why:
    ///  Non-whitespace output reports repository damage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output: string;
    /// ```
    pub output: String,
}

/// What:
///  Scenario-specific expectation of the accepted design.
/// Why:
///  Expectations carry their own invariant name and failure detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = Readonly<{ name: string; holds: boolean; detail: string }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpectationObservation {
    /// What:
    ///  Invariant name reported when the expectation fails.
    /// Why:
    ///  The name replaces a generic expectation violation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: String,
    /// What:
    ///  Whether the expectation held for this run.
    /// Why:
    ///  A false expectation becomes a violation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holds: boolean;
    /// ```
    pub holds: bool,
    /// What:
    ///  Explanation of the observed failure.
    /// Why:
    ///  Readers see why the expectation failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// detail: string;
    /// ```
    pub detail: String,
}

/// What:
///  Complete observation of one scenario run.
/// Why:
///  One typed record feeds the pure checker and fixture replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunObservation = Readonly<{
///   attempts: readonly AttemptObservation[];
///   auxiliaries: readonly AuxiliaryObservation[];
///   worktree: readonly WorktreeExpectation[];
///   staged: readonly StagedDifference[];
///   leftovers: readonly string[];
///   unsettledWork: readonly string[];
///   fsck: FsckObservation;
///   expectations: readonly ExpectationObservation[];
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunObservation {
    /// What:
    ///  Commit attempts.
    /// Why:
    ///  Attempt checks cover landing outcomes and events.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempts: readonly AttemptObservation[];
    /// ```
    pub attempts: Vec<AttemptObservation>,
    /// What:
    ///  Other wrapper commands.
    /// Why:
    ///  Auxiliary checks cover required success and events.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// auxiliaries: readonly AuxiliaryObservation[];
    /// ```
    pub auxiliaries: Vec<AuxiliaryObservation>,
    /// What:
    ///  Worktree paths the harness tracks.
    /// Why:
    ///  Their final content must match what the harness wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worktree: readonly WorktreeExpectation[];
    /// ```
    pub worktree: Vec<WorktreeExpectation>,
    /// What:
    ///  Real-index differences from `HEAD`.
    /// Why:
    ///  The checker reports unexpected drift and reverts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// staged: readonly StagedDifference[];
    /// ```
    pub staged: Vec<StagedDifference>,
    /// What:
    ///  Leftover refs,
    ///  transaction directories and lock files.
    /// Why:
    ///  Any surviving entry violates `no-leftovers`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leftovers: readonly string[];
    /// ```
    pub leftovers: Vec<String>,
    /// What:
    ///  After-commit records still pending or claimed at settle time.
    /// Why:
    ///  Each record violates `after-commit-work-settles`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unsettledWork: readonly string[];
    /// ```
    pub unsettled_work: Vec<String>,
    /// What:
    ///  Result of the final repository fsck.
    /// Why:
    ///  Repository damage must fail the run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fsck: FsckObservation;
    /// ```
    pub fsck: FsckObservation,
    /// What:
    ///  Scenario-specific expectations.
    /// Why:
    ///  Each failed expectation is reported by its own name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expectations: readonly ExpectationObservation[];
    /// ```
    pub expectations: Vec<ExpectationObservation>,
}

/// What:
///  One violated invariant.
/// Why:
///  The checker returns typed violations that the report and verdict consume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Violation = Readonly<{ invariant: string; subject: string; detail: string }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Violation {
    /// What:
    ///  Invariant name.
    /// Why:
    ///  Verdicts compare the distinct violated invariant names with expected planted names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// invariant: string;
    /// ```
    pub invariant: String,
    /// What:
    ///  Attempt,
    ///  command,
    ///  path or scenario concerned.
    /// Why:
    ///  Readers locate the failure from the violation record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// subject: string;
    /// ```
    pub subject: String,
    /// What:
    ///  What was observed.
    /// Why:
    ///  The detail carries the measured values that explain the failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// detail: string;
    /// ```
    pub detail: String,
}
