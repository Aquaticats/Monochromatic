//! What:
//!  Typed readers for the committed scenario arrival barrier reference fixtures.
//! Why:
//!  The Rust tests compare captured TypeScript outputs and rejection paths through named records
//!  instead of passing untyped JSON values through every assertion.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile('fixtures/scenario-arrival-barrier/prepared_commit_barrier_cases.json', 'utf8'))
//! ```

/// Import the deserializer derive trait.
/// What:
///     `Deserialize` builds typed fixture records from the committed JSON documents.
/// Why:
///     Every captured field is read through a named record instead of an untyped tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as Fixture
/// ```
use serde::Deserialize;

/// Import the shared marker outcome and attempt record types.
/// What:
///     `MarkerWait` names the arrival outcome and `AttemptRecord` holds captured attempt facts.
/// Why:
///     Fixture cases convert arrival words and compare finished attempt records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arrival = 'marker' | 'settled' | 'timeout'
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// What:
///  `MarkerWait` is the typed wait result of one marker file.
///  Its sibling `ExpectationObservation` above is a named expectation and its holds flag.
/// Why:
///  the fixture cases below convert arrival words into waits of this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MarkerWait } from './concurrent-process-markers.ts';
/// ```
use crate::concurrent_process_markers::MarkerWait;
/// What:
///  `AttemptRecord` is the ledger's record of one finished attempt:
///  its label,
///  its outcome with both streams and the exit code,
///  and whether it was killed.
///  Its sibling `ExpectationObservation` above is one expectation's observation.
/// Why:
///  the fixture cases below compare finished attempt records with the captured expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;

/// Import the live repository record types used by test helpers.
/// What:
///     `ScenarioRepository`,
/// `RepositoryOptions`,
/// `RepositoryWorktree`,
/// `RepositoryHooks` and `ScenarioService` build one live record.
/// Why:
///     The prepared commit and landing kill controls exercise the live repository argument shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository: ScenarioRepository = { markerDir, commonDir, branch, ... };
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
    path_text,
};

/// Import sorted maps for marker file contents and intended text.
/// What:
///     `BTreeMap<String, String>` stores names in sorted order (siblings `HashMap` and `Vec`).
/// Why:
///     Captured directory listings and intended-by-label maps are string maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>; ReadonlyMap<string, string>
/// ```
use std::collections::BTreeMap;

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows a disposable root and `PathBuf` owns the scenario paths.
/// Why:
///     Test repository construction takes a borrowed root and returns owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(root, 'repo')
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The TypeScript revision and files a fixture was captured from.
/// Why:
///  Tests verify the oracle names its captured source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { revision: string; files: string[] }
/// ```
#[derive(Deserialize)]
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
///  Tests verify sorting,
///  path replacement and injected clocks are declared rather than hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { normalizedFields: string[]; note: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureNormalization {
    /// Output fields the capture normalized.
    pub(crate) normalized_fields: Vec<String>,
    /// Explanation of injected inputs and normalized fields.
    pub(crate) note: String,
}

/// What:
///  A captured rejection outcome with error name,
///  optional code and message.
/// Why:
///  Rejection controls compare the operating-system error class and deterministic failure text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; code: string | null; message: string }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RejectionRecord {
    /// Error constructor name.
    pub(crate) name: String,
    /// Operating-system error code when present.
    pub(crate) code: Option<String>,
    /// Normalized error message.
    pub(crate) message: String,
}

/// What:
///  One recorded stand-in invocation from the capture.
/// Why:
///  Prepared barrier cases compare the launched argument vector,
///  directory and complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { args: string[]; cwd: string; env: Record<string, string> }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CapturedCall {
    /// Argument vector after the program.
    pub(crate) args: Vec<String>,
    /// Normalized working directory.
    pub(crate) cwd: String,
    /// Normalized complete child environment.
    pub(crate) env: BTreeMap<String, String>,
}

/// What:
///  The observed preparation constants.
/// Why:
///  The Rust barrier must read the same environment name and write the same marker file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { phaseSignalVariable; preparedPhase; preparedOccurrence; laterPreparedOccurrences; preparedMarker; preparedRelease; barrierTimeoutMilliseconds }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PreparedConstants {
    /// Environment variable naming the pause phase and directory.
    pub(crate) phase_signal_variable: String,
    /// Phase word inside that environment value and file names.
    pub(crate) prepared_phase: String,
    /// First occurrence number.
    pub(crate) prepared_occurrence: u32,
    /// Last occurrence whose release files are prewritten.
    pub(crate) later_prepared_occurrences: u32,
    /// Marker file name of the first occurrence.
    pub(crate) prepared_marker: String,
    /// Release file name of the first occurrence.
    pub(crate) prepared_release: String,
    /// Shared barrier timeout in milliseconds.
    pub(crate) barrier_timeout_milliseconds: u64,
}

/// What:
///  One fixture arrival entry before conversion to the production enum.
/// Why:
///  JSON stores the arrival union as words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; arrival: 'marker' | 'settled' | 'timeout' }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ArrivalWord {
    /// Agent label.
    pub(crate) label: String,
    /// Arrival outcome word.
    pub(crate) arrival: String,
}

/// What:
///  One captured arrival expectation case.
/// Why:
///  Tests replay preparedAttemptsExpectation inputs and compare the exact record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; input: ArrivalWord[]; output: ExpectationObservation }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PreparedAttemptsCase {
    /// Case name from the capture.
    pub(crate) name: String,
    /// Ordered arrivals supplied to the expectation.
    pub(crate) input: Vec<ArrivalWord>,
    /// Expected expectation record.
    pub(crate) output: ExpectationObservation,
}

/// What:
///  Inputs of one captured captured-text expectation case.
/// Why:
///  Tests replay the caller name,
///  path,
///  attempts and intended text map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; path: string; attempts: AttemptRecord[]; intendedByLabel: Record<string, string> }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CapturedTextInput {
    /// Expectation name supplied by the caller.
    pub(crate) name: String,
    /// Repository path whose captured bytes are compared.
    pub(crate) path: String,
    /// Finished attempts in agent order.
    pub(crate) attempts: Vec<AttemptRecord>,
    /// Intended captured text by agent label.
    pub(crate) intended_by_label: BTreeMap<String, String>,
}

/// What:
///  One captured captured-text expectation case.
/// Why:
///  Tests replay the expectation and compare the exact record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; input: CapturedTextInput; output: ExpectationObservation }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CapturedTextCase {
    /// Case name from the capture.
    pub(crate) name: String,
    /// Inputs supplied to capturedTextExpectation.
    pub(crate) input: CapturedTextInput,
    /// Expected expectation record.
    pub(crate) output: ExpectationObservation,
}

/// What:
///  One worktree file written before a prepared start case.
/// Why:
///  Launch captures explicit paths from the disposable worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; content: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StartFile {
    /// Repository-relative file path.
    pub(crate) path: String,
    /// Exact UTF-8 text written to the file.
    pub(crate) content: String,
}

/// What:
///  Inputs of one captured startPreparedAttempt case.
/// Why:
///  Tests materialize the same disposable repository and call the barrier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label; paths; files; mode; head; release; realGitFails }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StartInput {
    /// Agent label.
    pub(crate) label: String,
    /// Explicit selected paths.
    pub(crate) paths: Vec<String>,
    /// Worktree files before launch.
    pub(crate) files: Vec<StartFile>,
    /// Stand-in behavior word.
    pub(crate) mode: String,
    /// Head answer returned by the real Git stand-in.
    pub(crate) head: String,
    /// Whether the case calls release after the marker wait.
    pub(crate) release: bool,
    /// Whether the real Git stand-in refuses the head read.
    pub(crate) real_git_fails: bool,
}

/// What:
///  Observed output of one captured startPreparedAttempt case.
/// Why:
///  Tests compare the directory files,
///  arrival,
///  finished attempt,
///  ledger count and invocation records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { directory; arrival; filesBeforeRelease; filesAfterRelease; finishedAttempt; ledgerAttempts; rejection; standinCalls; realGitCalls }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StartOutput {
    /// Normalized marker directory path.
    pub(crate) directory: String,
    /// Arrival outcome word when the start succeeded.
    pub(crate) arrival: Option<String>,
    /// Marker directory files after the marker wait.
    pub(crate) files_before_release: Option<BTreeMap<String, String>>,
    /// Marker directory files after release,
    /// when the case released the attempt.
    pub(crate) files_after_release: Option<BTreeMap<String, String>>,
    /// Finished attempt record with timing fields zeroed.
    pub(crate) finished_attempt: Option<AttemptRecord>,
    /// Number of ledger attempts after finish.
    pub(crate) ledger_attempts: u32,
    /// Rejection when the start failed.
    pub(crate) rejection: Option<RejectionRecord>,
    /// Wrapper stand-in invocations.
    pub(crate) standin_calls: Vec<CapturedCall>,
    /// Real Git stand-in invocations.
    pub(crate) real_git_calls: Vec<CapturedCall>,
}

/// What:
///  One captured startPreparedAttempt case.
/// Why:
///  Tests replay the barrier start state transitions and compare every observed field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; input: StartInput; output: StartOutput }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StartCase {
    /// Case name from the capture.
    pub(crate) name: String,
    /// Inputs of the start case.
    pub(crate) input: StartInput,
    /// Observed output of the start case.
    pub(crate) output: StartOutput,
}

/// What:
///  One file setup of a releasePreparedAttempt case.
/// Why:
///  The case either prepares a directory with files,
///  misses the directory or supplies a file in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'directory' | 'missing' | 'file'; files?: Record<string, string> }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReleaseSetup {
    /// Setup kind word.
    pub(crate) kind: String,
    /// Existing files inside the directory when the kind is directory.
    #[serde(default)]
    pub(crate) files: Option<BTreeMap<String, String>>,
}

/// What:
///  Inputs of one captured releasePreparedAttempt case.
/// Why:
///  Tests create the described directory state before releasing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { setup: ReleaseSetup }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReleaseInput {
    /// Directory setup description.
    pub(crate) setup: ReleaseSetup,
}

/// What:
///  Observed output of one captured releasePreparedAttempt case.
/// Why:
///  Tests compare success files,
///  rejection records and rejected status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { rejected: boolean; rejection: Rejection | null; files: Record<string, string> | null }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReleaseOutput {
    /// Whether the call rejected.
    pub(crate) rejected: bool,
    /// Rejection record when the call rejected.
    pub(crate) rejection: Option<RejectionRecord>,
    /// Files inside the directory when the call succeeded.
    pub(crate) files: Option<BTreeMap<String, String>>,
}

/// What:
///  One captured releasePreparedAttempt case.
/// Why:
///  Tests replay writes,
///  overwrites and rejected directory states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; input: ReleaseInput; output: ReleaseOutput }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReleaseCase {
    /// Case name from the capture.
    pub(crate) name: String,
    /// Inputs of the release case.
    pub(crate) input: ReleaseInput,
    /// Observed output of the release case.
    pub(crate) output: ReleaseOutput,
}

/// What:
///  The committed prepared commit barrier fixture document.
/// Why:
///  Barrier start,
///  release and expectation tests share one typed reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PreparedCommitBarrierCases
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PreparedFixture {
    /// Fixture schema version.
    pub(crate) schema_version: u32,
    /// Captured TypeScript source revision and files.
    pub(crate) source: FixtureSource,
    /// Recorded normalization limits.
    pub(crate) normalization: FixtureNormalization,
    /// Observed constants.
    pub(crate) constants: PreparedConstants,
    /// Arrival expectation cases.
    pub(crate) prepared_attempts_expectation: Vec<PreparedAttemptsCase>,
    /// Captured text expectation cases.
    pub(crate) captured_text_expectation: Vec<CapturedTextCase>,
    /// Prepared start state cases.
    pub(crate) start_prepared_attempt: Vec<StartCase>,
    /// Release state cases.
    pub(crate) release_prepared_attempt: Vec<ReleaseCase>,
}

/// What:
///  Inputs of one captured killWhenLanded case.
/// Why:
///  Tests materialize the loose ref and recording service and victim stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { branchRef; from; isSettled; jumpClock; stallError; killError }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct KillInput {
    /// Loose branch reference content,
    /// absent when the file is missing.
    pub(crate) branch_ref: Option<String>,
    /// Tip before the victim started.
    pub(crate) from: String,
    /// Whether the victim reports settlement.
    pub(crate) is_settled: bool,
    /// Whether the control shortens the timeout to zero.
    pub(crate) jump_clock: bool,
    /// Service stall failure message when the stall refuses.
    pub(crate) stall_error: Option<String>,
    /// Victim kill failure message when the kill refuses.
    pub(crate) kill_error: Option<String>,
}

/// What:
///  Observed output of one captured killWhenLanded case.
/// Why:
///  Tests compare arrival,
///  rejection,
///  stall and kill order and settled callback count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { arrival; rejection; events; settledCalls }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct KillOutput {
    /// Arrival outcome word when the call succeeded.
    pub(crate) arrival: Option<String>,
    /// Rejection record when the call failed.
    pub(crate) rejection: Option<RejectionRecord>,
    /// Recorded stall and kill calls in order.
    pub(crate) events: Vec<String>,
    /// Number of settlement callback reads.
    pub(crate) settled_calls: u32,
}

/// What:
///  One captured killWhenLanded case.
/// Why:
///  Tests replay arrival states and rejected inputs against recording stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; input: KillInput; output: KillOutput }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct KillCase {
    /// Case name from the capture.
    pub(crate) name: String,
    /// Inputs of the kill case.
    pub(crate) input: KillInput,
    /// Observed output of the kill case.
    pub(crate) output: KillOutput,
}

/// What:
///  The committed landing kill fixture document.
/// Why:
///  Landing kill tests read the captured cases through this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// LandingKillCases
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LandingKillFixture {
    /// Fixture schema version.
    pub(crate) schema_version: u32,
    /// Captured TypeScript source revision and files.
    pub(crate) source: FixtureSource,
    /// Recorded normalization limits.
    pub(crate) normalization: FixtureNormalization,
    /// Captured landing kill cases.
    pub(crate) kill_when_landed: Vec<KillCase>,
}

/// What:
///  Read the committed prepared commit barrier fixture.
/// Why:
///  Tests compare production behavior with the captured TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('prepared_commit_barrier_cases.json', 'utf8'))
/// ```
pub(crate) fn prepared_fixture() -> PreparedFixture {
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-arrival-barrier/prepared_commit_barrier_cases.json"
    ))
    .expect("the prepared commit barrier fixture is JSON");
}

/// What:
///  Read the committed landing kill fixture.
/// Why:
///  Tests compare production behavior with the captured TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('landing_kill_cases.json', 'utf8'))
/// ```
pub(crate) fn landing_kill_fixture() -> LandingKillFixture {
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-arrival-barrier/landing_kill_cases.json"
    ))
    .expect("the landing kill fixture is JSON");
}

/// What:
///  Convert one captured arrival word into the shared marker wait value.
/// Why:
///  Production uses the existing marker outcome type while JSON stores words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// word as 'marker' | 'settled' | 'timeout'
/// ```
pub(crate) fn arrival_from_word(word: &str) -> MarkerWait {
    return match word {
        "marker" => MarkerWait::Marker,
        "settled" => MarkerWait::Settled,
        "timeout" => MarkerWait::Timeout,
        other => panic!("unexpected arrival word {other}"),
    };
}

/// What:
///  Build the live scenario repository record for one disposable case root.
/// Why:
///  Prepared barrier controls need the live repository paths and environments the TypeScript fixture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { root, worktree: join(root, 'repo'), markerDir: join(root, 'markers'), ... }
/// ```
pub(crate) fn fixture_repository(
    root: &Path,
    real_git: PathBuf,
    branch: &str,
) -> ScenarioRepository {
    // What: Build the shared base environment under the case root.
    // Why:  Both wrapper and real-Git environments carry isolated home and locale settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseEnv = { HOME: join(root, 'home'), ... };
    // ```
    let home: PathBuf = root.join("home");
    let markers: PathBuf = root.join("markers");
    let logs: PathBuf = root.join("logs");
    let runtime: PathBuf = root.join("runtime");
    let mut base_env: BTreeMap<String, String> = BTreeMap::new();
    base_env.insert(String::from("HOME"), path_text(home.as_path()));
    base_env.insert(
        String::from("XDG_CONFIG_HOME"),
        path_text(home.join(".config").as_path()),
    );
    base_env.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    base_env.insert(String::from("LANG"), String::from("C"));
    base_env.insert(String::from("LC_ALL"), String::from("C"));
    base_env.insert(String::from("E2E_MARKER_DIR"), path_text(markers.as_path()));
    base_env.insert(String::from("E2E_LOG_DIR"), path_text(logs.as_path()));
    // What: Add the wrapper PATH and runtime directory to a copy of the base environment.
    // Why:  Wrapper commands resolve the stand-in Git and find the scenario runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // wrapperEnv = { ...baseEnv, PATH: `${join(root, 'wrapbin')}:/usr/bin:/bin`, XDG_RUNTIME_DIR: runtime }
    // ```
    let mut wrapper_env: BTreeMap<String, String> = base_env.clone();
    wrapper_env.insert(
        String::from("PATH"),
        format!(
            "{}:/usr/bin:/bin",
            path_text(root.join("wrapbin").as_path())
        ),
    );
    wrapper_env.insert(
        String::from("XDG_RUNTIME_DIR"),
        path_text(runtime.as_path()),
    );
    // What: Add the system PATH to the real-Git environment copy.
    // Why:  Real-Git queries bypass the wrapper bin directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // realEnv = { ...baseEnv, PATH: '/usr/bin:/bin' }
    // ```
    let mut real_env: BTreeMap<String, String> = base_env;
    real_env.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    // What: Assemble the live scenario repository record.
    // Why:  Prepared commit controls read its marker directory and the landing kill test reads its common directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, worktree: join(root, 'repo'), commonDir: join(root, 'repo', '.git'), ... };
    // ```
    return ScenarioRepository {
        root: root.to_path_buf(),
        worktree: root.join("repo"),
        common_dir: root.join("repo").join(".git"),
        git_dir: root.join("repo").join(".git"),
        remote: root.join("remote.git"),
        branch: branch.to_owned(),
        real_git,
        marker_dir: markers,
        log_dir: logs,
        editor_program: root.join("tools").join("editor"),
        scripted_editor_program: root.join("tools").join("scripted-editor"),
        service: ScenarioService {
            runtime,
        },
        wrapper_env,
        real_env,
        options: RepositoryOptions {
            worktree: RepositoryWorktree::Main,
            hooks: RepositoryHooks::None,
            hook_events: Vec::new(),
            hook_mode: None,
            signing: false,
            editor_trailer: None,
            after_commit_records: None,
            seed_files: Vec::new(),
        },
    };
}
