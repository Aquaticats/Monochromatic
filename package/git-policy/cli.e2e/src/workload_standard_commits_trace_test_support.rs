//! What:
//!  Shared helpers and native process configuration for trace adapter tests.
//! Why:
//!  Staging and claim controls build the same minimal operations,
//!  layouts and bounded event waits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // trace test helpers
//! ```
use super::test_support::fixture_support::{
    TEST_WAIT_LIMIT,
    create_fixture_layout,
};
use super::test_support::process_support::NativeWorkerProcess;
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
};
use crate::concurrent_worker_test_support::fresh_root;
use crate::trace_replay_committed_shapes::{
    TraceReplayChangeKind,
    TraceReplayShapeChange,
    TraceReplayShapeMode,
};
use crate::trace_replay_planning::{
    TraceOperation,
    TraceOperationChange,
};
use std::collections::BTreeMap;
use std::time::Duration;
pub(super) fn empty_options() -> RepositoryOptions {
    return RepositoryOptions {
        worktree: RepositoryWorktree::Main,
        hooks: RepositoryHooks::None,
        hook_events: Vec::new(),
        hook_mode: None,
        signing: false,
        editor_trailer: None,
        after_commit_records: None,
        seed_files: Vec::new(),
    };
}

/// What:
///  Build one trace shape change for adapter controls.
/// Why:
///  Operations carry shape kinds and sizes that content synthesis reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind, path: 0, from: undefined, mode: 'file', size: 40, binary: false, added: 2, deleted: 0 }
/// ```
pub(super) fn shape_of(kind: TraceReplayChangeKind) -> TraceReplayShapeChange {
    return TraceReplayShapeChange {
        kind,
        path: 0.0,
        from: None,
        mode: TraceReplayShapeMode::File,
        size: 40.0,
        binary: false,
        added: 2.0,
        deleted: 0.0,
    };
}

/// What:
///  Build one planned operation that writes or deletes a single path.
/// Why:
///  Adapter controls exercise staging,
///  explicit selection and claim waits with minimal plans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operationOf(label, path, adds) { ... }
/// ```
pub(super) fn operation_of(
    label: &str,
    path: &str,
    kind: TraceReplayChangeKind,
    adds: &[&str],
    selected: &[&str],
) -> TraceOperation {
    return TraceOperation {
        label: label.to_owned(),
        changes: vec![TraceOperationChange {
            path: path.to_owned(),
            from: None,
            shape: shape_of(kind),
        }],
        adds: adds.iter().map(|entry| return (*entry).to_owned()).collect(),
        selected: selected
            .iter()
            .map(|entry| return (*entry).to_owned())
            .collect(),
    };
}

/// What:
///  Wait until a named commit token appears in the stand-in's start log.
/// Why:
///  Claim controls synchronize on an event instead of guessing when a commit started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!process.commitStarts.includes(token)) await sleep(2);
/// ```
pub(super) async fn wait_for_commit_started(
    process: &NativeWorkerProcess,
    token: &str,
) {
    let state = process.state();
    let waiting = async {
        loop {
            {
                let guard = state.lock().expect("the native process state lock is healthy");
                if guard.commit_starts.iter().any(|entry| return entry == token) {
                    return;
                }
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    };
    tokio::time::timeout(TEST_WAIT_LIMIT, waiting)
        .await
        .expect("the named commit starts within the test bound");
}

/// What:
///  Wait until a condition over the stand-in state becomes true.
/// Why:
///  Concurrency controls use event polling with a named bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitFor(() => condition(state))
/// ```
pub(super) async fn wait_for_state(
    process: &NativeWorkerProcess,
    description: &str,
    condition: impl Fn(&super::test_support::process_support::NativeProcessState) -> bool,
) {
    let state = process.state();
    let waiting = async {
        loop {
            {
                let guard = state.lock().expect("the native process state lock is healthy");
                if condition(&guard) {
                    return;
                }
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    };
    tokio::time::timeout(TEST_WAIT_LIMIT, waiting)
        .await
        .unwrap_or_else(|_| panic!("{description} within the test bound"));
}

/// What:
///  Build a disposable layout and ledger for trace adapter controls.
/// Why:
///  Each control needs one isolated repository and empty ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(...)
/// ```
pub(super) fn trace_layout() -> (
    tempfile::TempDir,
    super::test_support::fixture_support::FixtureLayout,
) {
    let root = fresh_root("workload-standard-commits-trace-");
    let layout =
        create_fixture_layout(root.path(), &empty_options(), &BTreeMap::new())
            .expect("the trace fixture layout is created");
    return (root, layout);
}
