//! What:
//!  Typed readers and disposable directory builders for the trace and push fixtures.
//! Why:
//!  Every control compares the Rust port with the captured TypeScript inputs and results.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile('fixtures/complete-trace-and-push-controls/push_and_claim_cases.json', 'utf8'))
//! ```

/// Import the expectation record the captured claim case returns.
/// What:
///     `ExpectationObservation` carries the expectation name,
///     holds flag and detail sentence.
/// Why:
///     The fixture output deserializes directly into the production expectation type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = Readonly<{ name: string; holds: boolean; detail: string }>;
/// ```
use git_policy_cli_e2e::commit_invariants_observation::ExpectationObservation;
/// Import the repository records a claim recovery check accepts.
/// What:
///     `ScenarioRepository`,
/// `RepositoryOptions`,
/// `RepositoryWorktree`,
/// `RepositoryHooks` and `ScenarioService` are the live repository record and its option parts.
/// Why:
///     `claims_run_expectation` reads the process's real repository type instead of a parallel model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
};
/// Import the borrowed work-record repository view.
/// What:
///     `WorkRecordRepository` carries the Git directory,
///     common directory and branch for work-record readers.
/// Why:
///     Wait controls construct the same borrowed view the production callers use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkRecordRepository = Pick<ScenarioRepository, 'gitDir' | 'commonDir' | 'branch'>;
/// ```
use git_policy_cli_e2e::concurrent_report_work_record::WorkRecordRepository;
/// Import the deserializer derive for the fixture documents.
/// What:
///     `Deserialize` builds typed records from the committed JSON fixture.
/// Why:
///     The fixture fields are read by name instead of through untyped trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as Fixture
/// ```
use serde::Deserialize;
/// Import the ordered map used for empty repository environments.
/// What:
///     `BTreeMap` stores string keys and values in sorted order.
/// Why:
///     The repository record requires complete environment maps even when no child runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>
/// ```
use std::collections::BTreeMap;
/// Import filesystem operations for disposable work records.
/// What:
///     `fs` creates directories and writes fixture files.
/// Why:
///     Wait and claim controls run over real disposable work directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import borrowed and owned path types.
/// What:
///     `Path` borrows a fixture root and `PathBuf` owns joined paths.
/// Why:
///     Repository records and work directory helpers need both forms.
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
///     `Builder` configures a `TempDir` removed when dropped.
/// Why:
///     Every case gets a private directory under the crate build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(target, prefix));
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///  One work record file written into a disposable Git directory.
/// Why:
///  Wait and claim cases share this setup record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { state: string; name: string; content: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkFile {
    /// Work state directory holding the record.
    pub(crate) state: String,
    /// File name in that state directory.
    pub(crate) name: String,
    /// Exact record text written to the file.
    pub(crate) content: String,
}

/// What:
///  The repository setup of one wait case.
/// Why:
///  Each captured case names its branch and work files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { branch: string; files: WorkFile[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WaitSetup {
    /// Local branch observed by the wait.
    pub(crate) branch: String,
    /// Work records written before the wait.
    pub(crate) files: Vec<WorkFile>,
}

/// What:
///  The running observation of one captured wait case.
/// Why:
///  Both new cases watch a settled client while checking for a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'running'; settled: boolean }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WaitObservation {
    /// Observation kind word captured from TypeScript.
    pub(crate) kind: String,
    /// Whether the watched process reports settlement.
    pub(crate) settled: bool,
}

/// What:
///  One captured running push-record wait case.
/// Why:
///  The expected output pins record-before-settled and empty-directory settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; setup: WaitSetup; observation: WaitObservation; output: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RunningWaitCase {
    /// Case name from the capture.
    pub(crate) name: String,
    /// Repository setup materialized before the call.
    pub(crate) setup: WaitSetup,
    /// Running observation passed to the wait.
    pub(crate) observation: WaitObservation,
    /// Expected wait output word.
    pub(crate) output: String,
}

/// What:
///  One captured claim recovery expectation case.
/// Why:
///  The case pins recovery tries rules for a claimed push beside unclaimed maintenance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; branch: string; commit: string; claimed: string[]; files: WorkFile[]; output: Expectation }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClaimRecoveryCase {
    /// Case name from the capture.
    pub(crate) name: String,
    /// Branch observed for push item ids.
    pub(crate) branch: String,
    /// Landed commit object name.
    pub(crate) commit: String,
    /// Ids the dead service held at the kill.
    pub(crate) claimed: Vec<String>,
    /// Work records written before the call.
    pub(crate) files: Vec<WorkFile>,
    /// Expected expectation record.
    pub(crate) output: ExpectationObservation,
}

/// What:
///  The captured push wait and claim recovery fixture document.
/// Why:
///  One typed reader serves both push controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PushAndClaimFixture
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PushAndClaimFixture {
    /// Local branch the capture observed.
    pub(crate) branch: String,
    /// Landed commit the capture used.
    pub(crate) commit: String,
    /// Captured push work item id.
    pub(crate) push_record_id: String,
    /// Captured maintenance work item id.
    pub(crate) maintenance_record_id: String,
    /// Captured running wait cases.
    pub(crate) running_wait_cases: Vec<RunningWaitCase>,
    /// Captured claim recovery expectation cases.
    pub(crate) claims_run_expectation_cases: Vec<ClaimRecoveryCase>,
}

/// What:
///  The caught error words of the captured staging throw case.
/// Why:
///  The Rust error message is compared with the TypeScript caught message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; message: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CaughtError {
    /// Error constructor name.
    pub(crate) name: String,
    /// Error message text.
    pub(crate) message: String,
}

/// What:
///  The captured staging throw case.
/// Why:
///  The test compares order and caught message with the TypeScript queue run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; order: string[]; caught: { name: string; message: string }; failedRejected: boolean; secondResolved: boolean }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StagingThrowCapture {
    /// Captured TypeScript test title.
    pub(crate) name: String,
    /// Command order observed after both calls settle.
    pub(crate) order: Vec<String>,
    /// Caught error words from the failed call.
    pub(crate) caught: CaughtError,
    /// Whether the first call rejected.
    pub(crate) failed_rejected: bool,
    /// Whether the second call resolved.
    pub(crate) second_resolved: bool,
}

/// What:
///  An owned disposable repository layout used by one work-record case.
/// Why:
///  The borrowed `WorkRecordRepository` must point at paths that stay alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { gitDir: string; commonDir: string; branch: string }
/// ```
pub(crate) struct MaterializedRepository {
    /// Own Git directory.
    pub(crate) git_dir: PathBuf,
    /// Common directory for loose references.
    pub(crate) common_dir: PathBuf,
    /// Local branch name.
    pub(crate) branch: String,
}

/// Methods that borrow one materialized repository for work-record reads.
impl MaterializedRepository {
    /// What:
    ///  Borrow the owned paths and branch as a `WorkRecordRepository`.
    /// Why:
    ///  Wait functions accept that borrowed view.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { gitDir: this.gitDir, commonDir: this.commonDir, branch: this.branch }
    /// ```
    pub(crate) fn repository(&self) -> WorkRecordRepository<'_> {
        return WorkRecordRepository {
            git_dir: self.git_dir.as_path(),
            common_dir: self.common_dir.as_path(),
            branch: self.branch.as_str(),
        };
    }
}

/// What:
///  Read the captured push wait and claim recovery fixture.
/// Why:
///  The file's bytes are embedded so tests compare the committed oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/complete-trace-and-push-controls/push_and_claim_cases.json', 'utf8'))
/// ```
pub(crate) fn push_and_claim_fixture() -> PushAndClaimFixture {
    return serde_json::from_str(include_str!(
        "../../fixtures/complete-trace-and-push-controls/push_and_claim_cases.json"
    ))
    .expect("the push and claim control fixture is JSON");
}

/// What:
///  Read the captured staging throw case.
/// Why:
///  The throwing control compares its order and caught message with TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/complete-trace-and-push-controls/staging_throw.json', 'utf8'))
/// ```
pub(crate) fn staging_throw_capture() -> StagingThrowCapture {
    return serde_json::from_str(include_str!(
        "../../fixtures/complete-trace-and-push-controls/staging_throw.json"
    ))
    .expect("the staging throw control fixture is JSON");
}

/// What:
///  Read the captured raw gitlink log bytes as text.
/// Why:
///  The parser must receive the exact raw record captured from TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/complete-trace-and-push-controls/gitlink.raw-log.input', 'utf8')
/// ```
pub(crate) fn gitlink_raw_log() -> &'static str {
    return include_str!(
        "../../fixtures/complete-trace-and-push-controls/gitlink.raw-log.input"
    );
}

/// What:
///  Read the captured parsed gitlink JSON text.
/// Why:
///  The parser output is compared byte for byte with this reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/complete-trace-and-push-controls/gitlink.parsed.json', 'utf8')
/// ```
pub(crate) fn gitlink_parsed_expected() -> &'static str {
    return include_str!(
        "../../fixtures/complete-trace-and-push-controls/gitlink.parsed.json"
    );
}

/// What:
///  Read the captured anonymized gitlink trace JSON text.
/// Why:
///  The anonymizer output is compared byte for byte with this reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/complete-trace-and-push-controls/gitlink.trace.json', 'utf8')
/// ```
pub(crate) fn gitlink_trace_expected() -> &'static str {
    return include_str!(
        "../../fixtures/complete-trace-and-push-controls/gitlink.trace.json"
    );
}

/// What:
///  Create one disposable directory under the crate build directory.
/// Why:
///  Cases never share work directories and no fixture writes system temporary folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtempDisposable(join(manifestDir, 'target', prefix))
/// ```
pub(crate) fn scratch_directory(prefix: &str) -> TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the build directory is created");
    return Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
        .expect("the disposable fixture directory is created");
}

/// What:
///  Materialize one work-record repository setup in a fresh case directory.
/// Why:
///  The wait and claim calls read real files under the fixed work directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(gitDir, { recursive: true });
/// for (const file of files) { mkdir(...); writeFile(...); }
/// ```
pub(crate) fn materialize_repository(
    case_root: &Path,
    branch: &str,
    files: &[WorkFile],
) -> MaterializedRepository {
    let git_dir: PathBuf = case_root.join("git");
    let common_dir: PathBuf = case_root.join("common");
    fs::create_dir_all(git_dir.as_path()).expect("the Git directory is created");
    fs::create_dir_all(common_dir.as_path()).expect("the common directory is created");
    for file in files {
        // What: Build the state directory of this work record.
        // Why: The fixed service folder holds one directory per state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = join(gitDir, 'monochromatic-git-policy-cli', 'work', file.state);
        // ```
        let directory: PathBuf = git_dir
            .join("monochromatic-git-policy-cli")
            .join("work")
            .join(file.state.as_str());
        // What: Create the state directory and its parents.
        // Why: A case may create only one work state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await mkdir(directory, { recursive: true });
        // ```
        fs::create_dir_all(directory.as_path()).expect("the work state directory is created");
        // What: Write the captured record content.
        // Why: The reader parses this text for the tries count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(join(directory, file.name), file.content);
        // ```
        fs::write(directory.join(file.name.as_str()), file.content.as_str())
            .expect("the work record file is written");
    }
    return MaterializedRepository {
        git_dir,
        common_dir,
        branch: branch.to_owned(),
    };
}

/// What:
///  Build the live scenario repository record around one disposable Git directory.
/// Why:
///  Claim recovery accepts the complete live repository type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { root: gitDir, worktree: gitDir, commonDir: gitDir, gitDir, branch, ...defaults }
/// ```
pub(crate) fn scenario_repository(
    git_dir: PathBuf,
    branch: &str,
) -> ScenarioRepository {
    // What: Reuse the Git directory path for every path field the claim reader ignores.
    // Why: The record type requires every field while claim recovery reads only gitDir and branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = worktree = commonDir = remote = realGit = gitDir;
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
    // What: Construct the complete repository record with minimal options.
    // Why: The claim reader uses only the Git directory and branch.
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
        branch: branch.to_owned(),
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
