//! What:
//!  Typed readers for the committed scenario claim settlement reference fixture
//!  and disposable repository builders used by its tests.
//! Why:
//!  The Rust tests compare their typed results against the captured TypeScript cases
//!  without passing untyped JSON values through every assertion.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile('fixtures/scenario-claim-settlement/claim_settlement_cases.json', 'utf8'))
//! ```

/// Import the deserializer derive trait.
/// What:
///     `Deserialize` builds typed fixture records from the committed JSON document.
/// Why:
///     Every captured field is read through a named record instead of an untyped tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as Fixture
/// ```
use serde::Deserialize;

/// Import the ordered map used for captured file revisions.
/// What:
///     `BTreeMap` stores string keys and values in sorted key order.
/// Why:
///     The fixture records one source revision per captured TypeScript path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>
/// ```
use std::collections::BTreeMap;

/// Import filesystem creation and directory listing for test roots.
/// What:
///     `std::fs` creates the build directory and its disposable fixture folders.
/// Why:
///     Tests materialize work records under the crate build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import borrowed and owned path types for fixture roots.
/// What:
///     `Path` borrows the build path and `PathBuf` owns the returns.
/// Why:
///     Tempdir parents and fixture paths are owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the disposable temporary directory builder.
/// What:
///     `TempDir` deletes its own folder when dropped (sibling `Builder` configures its prefix and parent).
/// Why:
///     Every fixture case uses disposable state under the crate build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(target, prefix));
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// Import the live scenario repository and option records.
/// What:
///     `ScenarioRepository`,
/// `RepositoryOptions`,
/// `RepositoryWorktree`,
/// `RepositoryHooks` and `ScenarioService` are the live repository records claim recovery reads.
/// Why:
///     The tests build the real live repository type rather than a parallel fixture model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
};

/// Import the expectation record the claim recovery functions return.
/// What:
///     `ExpectationObservation` carries the expectation name,
/// holds flag and detail sentence.
/// Why:
///     Captured claim recovery outputs deserialize directly into the production expectation type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = Readonly<{ name: string; holds: boolean; detail: string }>;
/// ```
use crate::commit_invariants_observation::ExpectationObservation;

/// What:
///  The TypeScript revision and files a fixture was captured from.
/// Why:
///  Tests verify the oracle names its captured source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { revision: string; files: string[]; fileRevisions: Record<string, string> }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureSource {
    /// Captured checkout revision.
    pub revision: String,
    /// Captured TypeScript source file paths.
    pub files: Vec<String>,
    /// Last change revision of each captured TypeScript file.
    pub file_revisions: BTreeMap<String, String>,
}

/// What:
///  The normalization limits a fixture document records.
/// Why:
///  Tests verify that omitted paths,
///  readdir order and error messages are declared rather than hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { normalizedFields: string[]; note: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureNormalization {
    /// Output fields the capture normalized.
    pub normalized_fields: Vec<String>,
    /// Explanation of the capture's normalization limits.
    pub note: String,
}

/// What:
///  The captured constants of the two captured TypeScript fixtures.
/// Why:
///  The Rust constants and the claim recovery item kinds must match the captured source values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { POLL_MILLISECONDS: number; SETTLE_DEADLINE_MILLISECONDS: number; CLAIMED_KINDS: string[]; DONE: string }
/// ```
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureConstants {
    /// Poll interval of the settlement wait in milliseconds.
    #[serde(rename = "POLL_MILLISECONDS")]
    pub poll_milliseconds: u64,
    /// Default deadline of the settlement wait in milliseconds.
    #[serde(rename = "SETTLE_DEADLINE_MILLISECONDS")]
    pub settle_deadline_milliseconds: u64,
    /// Kinds of work a landed commit leaves.
    #[serde(rename = "CLAIMED_KINDS")]
    pub claimed_kinds: Vec<String>,
    /// Work state directory of a finished item.
    #[serde(rename = "DONE")]
    pub done: String,
}

/// What:
///  The record ids the captured claim recovery cases use.
/// Why:
///  The tests reuse the same commit,
///  branch,
///  ids and holder token in their setup assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { commit: string; branch: string; pushRecordId: string; maintenanceRecordId: string; holderToken: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureIds {
    /// Landed commit object name.
    pub commit: String,
    /// Branch whose push records are observed.
    pub branch: String,
    /// Branch-suffixed push work id.
    pub push_record_id: String,
    /// Maintenance work id of the landed commit.
    pub maintenance_record_id: String,
    /// Holder token used in claimed work file names.
    pub holder_token: String,
}

/// What:
///  One work record file written into a disposable Git directory.
/// Why:
///  Wait,
///  transition and claim recovery cases share this setup record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { state: string; name: string; content: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureFile {
    /// Work state directory holding the file.
    pub state: String,
    /// File name including a claim holder suffix when present.
    pub name: String,
    /// Exact record text written to the file.
    pub content: String,
}

/// What:
///  One staging-name candidate and the wait output it produced.
/// Why:
///  The captured cases pin which names the staging predicate ignores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; output: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StagingCase {
    /// Candidate directory entry name.
    pub name: String,
    /// Wait output listing the candidate when it was reported as a record.
    pub output: Vec<String>,
}

/// What:
///  One captured waitForServiceWork case.
/// Why:
///  The tests materialize its files and compare the returned outstanding records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; files: FixtureFile[]; deadlineMilliseconds: number; output: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WaitCase {
    /// Case name from the capture.
    pub name: String,
    /// Work records written before the wait runs.
    pub files: Vec<FixtureFile>,
    /// Deadline in milliseconds passed to the wait.
    pub deadline_milliseconds: u64,
    /// Outstanding records returned by the reference.
    pub output: Vec<String>,
}

/// What:
///  One state and name pair named by a transition step.
/// Why:
///  Rename steps move a work record from one state directory to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { state: string; name: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlacementRef {
    /// Work state directory holding the file.
    pub state: String,
    /// File name in that state directory.
    pub name: String,
}

/// What:
///  One captured state transition action and its wait result.
/// Why:
///  The tests replay writes and renames between waits and compare each result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { action: 'wait' | 'rename' | 'write'; deadlineMilliseconds?: number; output: string[]; from?: PlacementRef; to?: PlacementRef; file?: FixtureFile }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransitionStep {
    /// Action kind:
    /// `wait`,
    /// `rename` or `write`.
    pub action: String,
    /// Deadline in milliseconds for the wait after the action.
    #[serde(default)]
    pub deadline_milliseconds: Option<u64>,
    /// Outstanding records returned after the action.
    pub output: Vec<String>,
    /// Source placement of a rename action.
    #[serde(default)]
    pub from: Option<PlacementRef>,
    /// Destination placement of a rename action.
    #[serde(default)]
    pub to: Option<PlacementRef>,
    /// File written by a write action.
    #[serde(default)]
    pub file: Option<FixtureFile>,
}

/// What:
///  One captured sequence of work state changes and wait results.
/// Why:
///  The tests exercise the non-pure wait as records move across states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; initialFiles: FixtureFile[]; steps: TransitionStep[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransitionCase {
    /// Case name from the capture.
    pub name: String,
    /// Work records written before the first step.
    pub initial_files: Vec<FixtureFile>,
    /// Ordered actions and their captured wait outputs.
    pub steps: Vec<TransitionStep>,
}

/// What:
///  One captured rejected directory read.
/// Why:
///  The tests check that a non-directory work state path rejects the wait instead of settling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; blockedState: string; rejected: boolean; errorName?: string; errorCode?: string; output?: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RejectionCase {
    /// Case name from the capture.
    pub name: String,
    /// State path replaced by a regular file.
    pub blocked_state: String,
    /// Whether the reference rejected the call.
    pub rejected: bool,
    /// Node error constructor name when rejected.
    #[serde(default)]
    pub error_name: Option<String>,
    /// Node error code when rejected.
    #[serde(default)]
    pub error_code: Option<String>,
    /// Output when the call resolved.
    #[serde(default)]
    pub output: Option<Vec<String>>,
}

/// What:
///  One captured settleServiceWork case.
/// Why:
///  The tests compare the default wait with the captured absent and staging-only results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; files: FixtureFile[]; output: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettleCase {
    /// Case name from the capture.
    pub name: String,
    /// Work records written before the wait runs.
    pub files: Vec<FixtureFile>,
    /// Outstanding records returned by the reference.
    pub output: Vec<String>,
}

/// What:
///  The captured claimsAtKill output of one case.
/// Why:
///  The tests compare the claimed ids and the complete expectation record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { claimed: string[]; expectation: Expectation }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClaimsAtKillOutput {
    /// Ids of the items found in the claimed state.
    pub claimed: Vec<String>,
    /// Expectation that the push was claimed at the kill.
    pub expectation: ExpectationObservation,
}

/// What:
///  One captured claimsAtKill case.
/// Why:
///  The tests materialize its work records and compare the claimed ids and expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; branch: string; commit: string; files: FixtureFile[]; output: ClaimsAtKillOutput }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClaimsAtKillCase {
    /// Case name from the capture.
    pub name: String,
    /// Branch observed for the push item id.
    pub branch: String,
    /// Landed commit object name.
    pub commit: String,
    /// Work records written before the call.
    pub files: Vec<FixtureFile>,
    /// Claimed ids and expectation returned by the reference.
    pub output: ClaimsAtKillOutput,
}

/// What:
///  One captured claimsRunExpectation case.
/// Why:
///  The tests materialize its work records and compare the complete expectation record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; branch: string; commit: string; claimed: string[]; files: FixtureFile[]; output: Expectation }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClaimsRunCase {
    /// Case name from the capture.
    pub name: String,
    /// Branch observed for the push item id.
    pub branch: String,
    /// Landed commit object name.
    pub commit: String,
    /// Ids the dead service held at the kill.
    pub claimed: Vec<String>,
    /// Work records written before the call.
    pub files: Vec<FixtureFile>,
    /// Expectation returned by the reference.
    pub output: ExpectationObservation,
}

/// What:
///  The committed `claim_settlement_cases.json` document.
/// Why:
///  Settlement wait and claim recovery tests share one typed reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ClaimSettlementFixture
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClaimSettlementFixture {
    /// Fixture schema version.
    pub schema_version: u32,
    /// Captured TypeScript source revision and files.
    pub source: FixtureSource,
    /// Recorded normalization limits.
    pub normalization: FixtureNormalization,
    /// Captured constants of the TypeScript fixtures.
    pub constants: FixtureConstants,
    /// Record ids used by the captured cases.
    pub ids: FixtureIds,
    /// Staging-name candidates and their wait results.
    pub is_staging_name: Vec<StagingCase>,
    /// Captured waitForServiceWork cases.
    pub wait_for_service_work: Vec<WaitCase>,
    /// Captured state transition sequences.
    pub state_transitions: Vec<TransitionCase>,
    /// Captured rejected directory reads.
    pub rejection_paths: Vec<RejectionCase>,
    /// Captured settleServiceWork cases.
    pub settle_service_work: Vec<SettleCase>,
    /// Captured claimsAtKill cases.
    pub claims_at_kill: Vec<ClaimsAtKillCase>,
    /// Captured claimsRunExpectation cases.
    pub claims_run_expectation: Vec<ClaimsRunCase>,
}

/// What:
///  Read the committed scenario claim settlement fixture document.
/// Why:
///  Tests include the exact captured bytes at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/scenario-claim-settlement/claim_settlement_cases.json', 'utf8'))
/// ```
pub fn claim_settlement_fixture() -> ClaimSettlementFixture {
    // What: Deserialize the included JSON into the typed fixture record.
    // Why: A malformed committed fixture fails once with a clear message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(readFileSync(..., 'utf8'));
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-claim-settlement/claim_settlement_cases.json"
    ))
    .expect("the scenario claim settlement fixture is valid JSON");
}

/// What:
///  Create one disposable directory under the crate build directory.
/// Why:
///  Test fixtures stay inside the package build tree instead of system temporary folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(manifestDir, 'target', prefix));
/// ```
pub fn scratch_directory(prefix: &str) -> TempDir {
    // What: Make sure the target directory exists.
    // Why: Tempdir cannot create its folder under an absent parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(parent, { recursive: true });
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the build directory is created");
    // What: Create one uniquely named disposable folder.
    // Why: Parallel tests must not share fixture state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await mkdtempDisposable(join(parent, prefix));
    // ```
    return Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
        .expect("the disposable fixture folder is created");
}

/// What:
///  Write one work record file into a Git directory.
/// Why:
///  Work states live under the service's fixed folder in the Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(join(gitDir, 'monochromatic-git-policy-cli', 'work', state), { recursive: true });
/// await writeFile(join(..., name), content);
/// ```
pub fn write_record(
    git_dir: &Path,
    state: &str,
    name: &str,
    content: &str,
) {
    // What: Build the state directory path.
    // Why: The service's work records live in one fixed folder tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(gitDir, 'monochromatic-git-policy-cli', 'work', state);
    // ```
    let directory: PathBuf = git_dir
        .join("monochromatic-git-policy-cli")
        .join("work")
        .join(state);
    // What: Create the state directory and every parent.
    // Why: A case may create only one state and the parent work directories do not exist yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(directory, { recursive: true });
    // ```
    fs::create_dir_all(directory.as_path()).expect("the work state directory is created");
    // What: Write the exact record content.
    // Why: The placement reader parses this text for the tries count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(directory, name), content);
    // ```
    fs::write(directory.join(name), content).expect("the work record is written");
}

/// What:
///  Write every fixture file of one case into a Git directory.
/// Why:
///  Wait and claim recovery cases share one materialization helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of files) await writeRecord(gitDir, file.state, file.name, file.content);
/// ```
pub fn write_files(
    git_dir: &Path,
    files: &[FixtureFile],
) {
    // What: Write each captured work file in order.
    // Why: Cases with several states need every file before the call runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of files) await writeRecord(...);
    // ```
    for file in files {
        write_record(
            git_dir,
            file.state.as_str(),
            file.name.as_str(),
            file.content.as_str(),
        );
    }
}

/// What:
///  Build the live scenario repository record around one disposable Git directory.
/// Why:
///  Claim recovery functions accept the live repository type and read only its Git directory,
///  common directory and branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { root, worktree, commonDir: gitDir, gitDir, remote, branch, ... }
/// ```
pub fn scenario_repository(
    git_dir: PathBuf,
    branch: &str,
) -> ScenarioRepository {
    // What: Reuse the disposable Git path for every repository path field.
    // Why: Claim recovery reads only `gitDir`, `commonDir` and `branch`,
    //  while the record type requires the complete field set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...paths: gitDir, branch, options: defaults };
    // ```
    let root: PathBuf = git_dir.clone();
    let worktree: PathBuf = git_dir.clone();
    let common_dir: PathBuf = git_dir.clone();
    let remote: PathBuf = git_dir.clone();
    let real_git: PathBuf = git_dir.clone();
    let marker_dir: PathBuf = git_dir.clone();
    let log_dir: PathBuf = git_dir.clone();
    let editor_program: PathBuf = git_dir.clone();
    let scripted_editor_program: PathBuf = git_dir.clone();
    let runtime: PathBuf = git_dir.clone();
    // What: Construct the live repository with minimal options and empty environments.
    // Why: Claim recovery does not read the options, environments or helper programs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, worktree, commonDir, gitDir, remote, branch, ... };
    // ```
    return ScenarioRepository {
        root,
        worktree,
        common_dir,
        git_dir,
        remote,
        branch: String::from(branch),
        real_git,
        marker_dir,
        log_dir,
        editor_program,
        scripted_editor_program,
        service: ScenarioService {
            runtime,
        },
        wrapper_env: BTreeMap::new(),
        real_env: BTreeMap::new(),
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
