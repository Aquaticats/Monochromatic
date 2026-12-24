//! What:
//!  The shared state and disposable repository setup of the service-death controls.
//! Why:
//!  Process,
//!  service and runner stand-ins share one recorded world without touching a real repository,
//!  wrapper or commit service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const world = { events: [], log: '', invocations: [], config };
//! ```

/// What:
/// `CommitShapeTrace` is the commit shape trace a non-replay workload carries;
/// its sibling a replay workload fills its commits and paths.
/// Why:
/// the empty trace helper here builds one for workloads that do not read a trace.
use crate::commit_shape_trace::CommitShapeTrace;
/// What:
/// `QueueConnection` is the verdict a queued attempt launcher answers about its service connection.
/// Why:
/// the fake configuration defaults to the connected verdict.
use crate::concurrent_catalog_scenario_queue::QueueConnection;
/// What:
/// `RepositoryOptions` is the typed repository option record,
/// `ScenarioRepository` holds the disposable repository's paths and environments,
/// and `ScenarioService` (imported as `RepositoryServiceMetadata`) is its service runtime folder;
/// their sibling the live repository would build real Git folders.
/// Why:
/// the disposable repository builder copies this shape from the shared model.
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
    ScenarioService as RepositoryServiceMetadata,
};
/// What:
/// `Serialize` is the derive trait that turns a value into a serializable form;
/// its sibling `Deserialize` would read a value instead.
/// Why:
/// the recorded service call list serializes into the fixture's JSON shape.
use serde::Serialize;
/// What:
/// `Value` is an owned JSON tree (null,
/// bool,
/// number,
/// string,
/// array or object);
/// its sibling a typed record would need one structure per fixture shape.
/// Why:
/// the recorded service calls comparison reads the JSON value this module builds.
use serde_json::Value;
/// What:
/// `BTreeMap` is the sorted map type used here for the empty wrapper and real environments;
/// its sibling `HashMap` would not keep a fixed order.
/// Why:
/// the disposable repository's environment maps serialize with sorted keys.
use std::collections::BTreeMap;
/// What:
/// `std::fs` gives plain functions to create folders and write claim files;
/// its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
/// the disposable repository builder creates its folders and writes claim records.
use std::fs;
/// What:
/// `PathBuf` is an owned growable filesystem path;
/// its sibling `&Path` borrows a path that cannot outlive its owner.
/// Why:
/// the fake configuration keeps the Git directory path past the builder call.
use std::path::PathBuf;
/// What:
/// `Arc` is the shared-ownership pointer that lets several stand-ins share one world;
/// `Mutex` is the mutual-exclusion lock guarding its state and `MutexGuard` the held lock;
/// their sibling `Rc` and `RefCell` are single-threaded.
/// Why:
/// the process,
/// service and runner stand-ins share one recorded world across threads.
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};
/// What:
/// `tokio::sync::watch` is the broadcast channel carrying one changing boolean value;
/// its sibling a one-shot channel cannot be read by several waiting receivers.
/// Why:
/// the world releases its held queued commit through this channel.
use tokio::sync::watch;

/// Fixed branch tip object used by the captured stand-in repository.
pub(crate) const COMMIT_OID: &str = "2222222222222222222222222222222222222222";
/// Fixed kept-reference object used by the captured stand-in repository.
pub(crate) const KEPT_OID: &str = "1111111111111111111111111111111111111111";
/// Exact service keep line used for the before-move phase-kill scenarios.
pub(crate) const KEEP_LINE: &str = "monochromatic-git-policy-cli-service: batch 7 in the repository at /work/repo: the commit 1111111111111111111111111111111111111111 of a batch that did not land is kept at refs/cli-git/kept/7 at_ms=1\n";

/// One captured service call in the fixture's JSON shape.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "call", rename_all = "camelCase")]
pub(crate) enum ServiceCall {
    /// Armed or clean restart.
    Restart {
        /// Armed fault point,
        /// null for a clean restart.
        fault: Option<String>,
    },
    /// Restart after the current service exits.
    RestartAfterExit,
    /// Freeze the service.
    Stall,
    /// Resume the service.
    Resume,
    /// Kill the service and wait for exit.
    Kill,
}

/// Configuration of one sterile stand-in world.
#[derive(Clone, Debug)]
pub(crate) struct FakeConfig {
    /// Scenario name selecting captured stand-in responses.
    pub scenario: String,
    /// Refuse every wrapper `git` start.
    pub missing_wrapper_start: bool,
    /// Refuse the real-Git `rev-parse HEAD` query.
    pub head_read_refused: bool,
    /// Refuse the armed service restart.
    pub restart_refused: bool,
    /// Connection verdict of the queued-attempt launcher.
    pub queue_connection: QueueConnection,
    /// Optional queue start refusal message.
    pub queue_start_error: Option<String>,
    /// Optional queue wait refusal message.
    pub queue_wait_error: Option<String>,
    /// Git directory holding work records moved by the service restart.
    pub git_dir: PathBuf,
}

/// Mutable state shared by the stand-ins.
pub(crate) struct FakeState {
    /// What:
    /// `config` is the scenario word and refusal flags this world answers from.
    /// Why:
    /// each stand-in reads which captured scenario and which refusals it should apply.
    pub(crate) config: FakeConfig,
    /// What:
    /// `events` is the ordered list of service calls the stand-ins recorded.
    /// Why:
    /// the controls compare this list against the captured call order.
    pub(crate) events: Vec<ServiceCall>,
    /// What:
    /// `log` is the service log text the stand-ins recorded so far.
    /// Why:
    /// the controls compare the logged fault and keep lines against the capture.
    pub(crate) log: String,
    /// What:
    /// `invocations` is the ordered list of wrapper git argument lists the process recorded.
    /// Why:
    /// the controls compare these invocations against the captured wrapper calls.
    pub(crate) invocations: Vec<Vec<String>>,
}

/// Shared state and release broadcast of one stand-in world.
pub(crate) struct FakeShared {
    /// What:
    /// `state` is the mutex-guarded mutable state every stand-in reads and writes;
    /// its sibling `RefCell` would not be safe to share across threads.
    /// Why:
    /// the service,
    /// process and runner stand-ins record into one shared state.
    pub(crate) state: Mutex<FakeState>,
    /// What:
    /// `release` is the watch sender carrying the held-commit release flag;
    /// its sibling a one-shot sender cannot be observed by several receivers.
    /// Why:
    /// the offset scenario releases its held queued commit through this sender.
    pub(crate) release: watch::Sender<bool>,
}

/// One sterile stand-in world.
pub(crate) struct FakeWorld {
    /// What:
    /// `shared` is the shared-ownership pointer to the world state and release channel;
    /// its sibling `Rc` would not be safe to share across threads.
    /// Why:
    /// each stand-in built from this world shares the same recorded state.
    pub(crate) shared: Arc<FakeShared>,
}

/// Lock shared fake state even if another control panicked while holding it.
pub(crate) fn lock_state(shared: &FakeShared) -> MutexGuard<'_, FakeState> {
    return match shared.state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// What:
/// `impl FakeWorld` holds the constructor and the three recorded-value readers of one world.
/// Why:
/// the controls build a world and read back its recorded events,
/// log and invocations here.
impl FakeWorld {
    /// Build a world from its configuration.
    pub(crate) fn new(config: FakeConfig) -> Self {
        let (release, _receiver): (watch::Sender<bool>, watch::Receiver<bool>) =
            watch::channel(false);
        return Self {
            shared: Arc::new(FakeShared {
                state: Mutex::new(FakeState {
                    config,
                    events: Vec::new(),
                    log: String::new(),
                    invocations: Vec::new(),
                }),
                release,
            }),
        };
    }

    /// Serialize the recorded service call list.
    pub(crate) fn events_value(&self) -> Value {
        let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
        return serde_json::to_value(state.events.clone())
            .expect("service calls serialize as JSON");
    }

    /// Return the recorded service log.
    pub(crate) fn log(&self) -> String {
        let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
        return state.log.clone();
    }

    /// Return the recorded wrapper invocations.
    pub(crate) fn invocations(&self) -> Vec<Vec<String>> {
        let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
        return state.invocations.clone();
    }
}

/// Variant of disposable repository setup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CaseSetup {
    /// Ordinary repository setup with the branch reference and claims.
    Ordinary,
    /// Omit the loose branch reference for the during-work rejection case.
    MissingBranchReference,
}

/// One disposable repository used by a workload control.
pub(crate) struct CaseRepository {
    /// What:
    /// `_temp` is the temporary directory handle that deletes the case root when dropped;
    /// its sibling a bare path would leak the folder after the test.
    /// Why:
    /// keeping the handle alive keeps the disposable case root on disk for the assertions.
    _temp: tempfile::TempDir,
    /// What:
    /// `root` is the owned absolute path of the disposable case root;
    /// its sibling `&Path` would borrow a path that moves with this record.
    /// Why:
    /// the controls join fixture folders and compare normalized messages against this root.
    pub root: PathBuf,
    /// What:
    /// `repository` is the disposable scenario repository record with its Git,
    /// marker and stand-in paths.
    /// Why:
    /// the workload runs against the live repository shape this builder assembled.
    pub repository: ScenarioRepository,
}

/// Build a disposable repository with the captured scenarios' stand-in state.
pub(crate) fn build_repository(
    scenario: &str,
    options: RepositoryOptions,
    setup: CaseSetup,
) -> CaseRepository {
    let temp: tempfile::TempDir =
        crate::concurrent_worker_test_support::fresh_root("workload-service-death-");
    let root: PathBuf = temp.path().to_path_buf();
    for directory in [
        root.join("home"),
        root.join("home").join(".config"),
        root.join("runtime"),
        root.join("markers"),
        root.join("logs"),
        root.join("tools"),
        root.join("repo").join(".git").join("refs").join("heads"),
        root.join("standin"),
    ] {
        fs::create_dir_all(directory.as_path()).expect("the disposable fixture directory is made");
    }
    let git_dir: PathBuf = root.join("repo").join(".git");
    let work: PathBuf = git_dir.join("monochromatic-git-policy-cli").join("work");
    fs::create_dir_all(work.join("claimed").as_path()).expect("the claimed work directory is made");
    fs::create_dir_all(work.join("done").as_path()).expect("the done work directory is made");
    if scenario == "sigkill-service-during-work" || scenario == "sigkill-service-then-idle" {
        if setup != CaseSetup::MissingBranchReference {
            fs::write(
                git_dir.join("refs").join("heads").join("main"),
                format!("{COMMIT_OID}\n"),
            )
            .expect("the loose branch reference is written");
        }
        let push_id: String =
            crate::concurrent_report_work_record::push_record_id("main", COMMIT_OID);
        let maintenance_id: String = format!("maintenance-{COMMIT_OID}");
        fs::write(
            work.join("claimed").join(push_id.as_str()),
            "{\"tries\":0}\n",
        )
        .expect("the claimed push record is written");
        fs::write(
            work.join("claimed").join(maintenance_id.as_str()),
            "{\"tries\":0}\n",
        )
        .expect("the claimed maintenance record is written");
    }
    let repository: ScenarioRepository = ScenarioRepository {
        root: root.clone(),
        worktree: root.join("repo"),
        common_dir: git_dir.clone(),
        git_dir: git_dir.clone(),
        remote: root.join("remote.git"),
        branch: String::from("main"),
        real_git: root.join("standin").join("realgit"),
        marker_dir: root.join("markers"),
        log_dir: root.join("logs"),
        editor_program: root.join("tools").join("editor"),
        scripted_editor_program: root.join("tools").join("scripted-editor"),
        service: RepositoryServiceMetadata {
            runtime: root.join("runtime"),
        },
        wrapper_env: BTreeMap::new(),
        real_env: BTreeMap::new(),
        options,
    };
    return CaseRepository {
        _temp: temp,
        root,
        repository,
    };
}

/// Build an empty committed trace for workloads that do not read one.
pub(crate) fn empty_trace() -> CommitShapeTrace {
    return CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
}

/// Build the ordinary fake configuration of one scenario.
pub(crate) fn fake_config(
    scenario: &str,
    git_dir: PathBuf,
) -> FakeConfig {
    return FakeConfig {
        scenario: scenario.to_owned(),
        missing_wrapper_start: false,
        head_read_refused: false,
        restart_refused: false,
        queue_connection: QueueConnection::Connected,
        queue_start_error: None,
        queue_wait_error: None,
        git_dir,
    };
}
