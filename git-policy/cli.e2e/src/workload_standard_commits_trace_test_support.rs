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
/// What:
/// `TEST_WAIT_LIMIT` is the bounded wait one trace adapter test allows a staged event,
/// and `create_fixture_layout` creates the disposable fixture folders the adapters run against.
/// Why:
/// the trace adapter tests build the same minimal layout and bounded waits through this helper pair.
use super::test_support::fixture_support::{
    TEST_WAIT_LIMIT,
    create_fixture_layout,
};
/// What:
/// `NativeWorkerProcess` is the stand-in process the trace adapter tests configure;
/// its sibling the production process would spawn real programs.
/// Why:
/// the trace adapter tests pass this stand-in into the executor.
use super::test_support::process_support::NativeWorkerProcess;
/// What:
/// `RepositoryHooks`,
/// `RepositoryOptions` and `RepositoryWorktree` are the option record and its hook and worktree words;
/// their sibling the captured raw JSON stays untyped.
/// Why:
/// the empty options builder here returns one of these record types.
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
};
/// What:
/// `fresh_root` makes a disposable folder under the crate target;
/// its sibling a fixed path would collide between tests.
/// Why:
/// the trace adapter tests create their fixture layout under a fresh root.
use crate::concurrent_worker_test_support::fresh_root;
/// What:
/// `TraceReplayChangeKind` names the kind of shape change,
/// `TraceReplayShapeChange` is one shape change record and `TraceReplayShapeMode` is its file mode word;
/// their sibling the live trace text would need parsing each time.
/// Why:
/// the shape helper here builds one of these change records for the adapter controls.
use crate::trace_replay_committed_shapes::{
    TraceReplayChangeKind,
    TraceReplayShapeChange,
    TraceReplayShapeMode,
};
/// What:
/// `TraceOperation` is one planned trace operation and `TraceOperationChange` is one change inside it;
/// their sibling a flat change list would lose the operation's shared settings.
/// Why:
/// the trace adapter tests build minimal operations of these recorded types.
use crate::trace_replay_planning::{
    TraceOperation,
    TraceOperationChange,
};
/// What:
/// `BTreeMap` is the sorted map type used here for the fixture environment maps;
/// its sibling `HashMap` would not keep a fixed order.
/// Why:
/// the trace adapter tests build ordered environments for their stand-in process.
use std::collections::BTreeMap;
/// What:
/// `Duration` is a span of time used here for the bounded event waits;
/// its sibling a bare millisecond integer would lose the unit.
/// Why:
/// the trace adapter tests bound their event waits with this type.
use std::time::Duration;
/// What:
/// `empty_options()` builds the minimal repository option record with main worktree,
/// no hooks,
/// unsigned commits and no seed files.
/// Why:
/// the trace adapter controls need a repository record without any fixtures.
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
        adds: adds
            .iter()
            .map(|entry| return (*entry).to_owned())
            .collect(),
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
                let guard = state
                    .lock()
                    .expect("the native process state lock is healthy");
                if guard
                    .commit_starts
                    .iter()
                    .any(|entry| return entry == token)
                {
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
                let guard = state
                    .lock()
                    .expect("the native process state lock is healthy");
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
    let layout = create_fixture_layout(root.path(), &empty_options(), &BTreeMap::new())
        .expect("the trace fixture layout is created");
    return (root, layout);
}
