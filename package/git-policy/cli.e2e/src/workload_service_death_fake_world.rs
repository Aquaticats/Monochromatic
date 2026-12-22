//! What:
//!  The shared state and disposable repository setup of the service-death controls.
//! Why:
//!  Process,
//!  service and runner stand-ins share one recorded world without touching a real
//!  repository,
//!  wrapper or commit service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const world = { events: [], log: '', invocations: [], config };
//! ```

use crate::commit_shape_trace::CommitShapeTrace;
use crate::concurrent_catalog_scenario_queue::QueueConnection;
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
    ScenarioService as RepositoryServiceMetadata,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};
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
    pub(crate) config: FakeConfig,
    pub(crate) events: Vec<ServiceCall>,
    pub(crate) log: String,
    pub(crate) invocations: Vec<Vec<String>>,
}

/// Shared state and release broadcast of one stand-in world.
pub(crate) struct FakeShared {
    pub(crate) state: Mutex<FakeState>,
    pub(crate) release: watch::Sender<bool>,
}

/// One sterile stand-in world.
pub(crate) struct FakeWorld {
    pub(crate) shared: Arc<FakeShared>,
}

/// Lock shared fake state even if another control panicked while holding it.
pub(crate) fn lock_state(shared: &FakeShared) -> MutexGuard<'_, FakeState> {
    return match shared.state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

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
    _temp: tempfile::TempDir,
    pub root: PathBuf,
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
pub(crate) fn fake_config(scenario: &str, git_dir: PathBuf) -> FakeConfig {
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
