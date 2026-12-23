//! What:
//!  Execute one planned trace operation through the worker interface.
//! Why:
//!  Trace replay computes seeded change bytes,
//!  claims overlapping paths,
//!  stages creations in one staging queue and commits explicit paths like the TypeScript runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // changeBytes, applyChanges, runOperation, runClaimedOperation from './trace-execution-fixture.ts'
//! ```

/// Import the finished attempt record and the mutable scenario ledger.
/// What:
///     `AttemptRecord` carries settled outcomes and captured bytes,
///     and `WorkloadLedger` records worktree writes,
///     staging,
///     attempts and auxiliaries.
/// Why:
///     One trace operation writes files and returns one finished attempt record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    create_ledger,
};
/// What:
/// `AttemptRecord` is one settled attempt with its outcome,
/// captured bytes and label;
/// its sibling a bare exit status would lose the label and captured bytes.
/// Why:
/// each executed trace operation returns one of these finished attempt records.
use crate::concurrent_report_ledger_model::AttemptRecord;
/// What:
/// `ConcurrentWorkerProcess` is the injectable process boundary that starts wrapper and real-Git processes;
/// its sibling the production supervisor would spawn real programs.
/// Why:
/// the trace executor starts its attempts and Git reads through this boundary.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
/// `ConcurrentWorkerRepository` is the repository metadata trait a worker invocation reads;
/// its sibling a concrete repository would need the live Git folders.
/// Why:
/// the trace executor reads worktree and environment metadata through this trait.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// Import the worktree read and write helpers.
/// What:
///     `read_worktree` reads current bytes for modifications,
///     and `write_worktree` writes or removes files and records ledger intent.
/// Why:
///     Trace changes edit current text or remove paths through the existing worktree helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readWorktree, writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_worktree::{
    read_worktree,
    write_worktree,
};
/// Import the auxiliary wrapper command helper.
/// What:
///     `run_wrapper` runs one wrapper command to settlement and records its auxiliary record.
/// Why:
///     Trace staging adds run through the wrapper with must-succeed metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWrapper } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::run_wrapper;
/// Import the planned operation and change records.
/// What:
///     `TraceOperation` carries label,
///     changes,
///     adds and selected paths,
///     and `TraceOperationChange` carries one path,
///     optional source path and shape.
/// Why:
///     The executor applies planned changes and starts the operation's explicit commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TraceOperation } from './trace-replay-fixture.ts';
/// ```
use crate::trace_replay_planning::{
    TraceOperation,
    TraceOperationChange,
};
/// Import the trace change kind enum.
/// What:
///     `TraceReplayChangeKind` distinguishes add,
///     delete,
///     modify and rename changes.
/// Why:
///     Content selection branches on deletion,
///     addition or rename,
///     binary and modification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeChangeKind = 'add' | 'delete' | 'modify' | 'rename';
/// ```
use crate::trace_replay_committed_shapes::TraceReplayChangeKind;
/// Import the deterministic content generators.
/// What:
///     `edit_text`,
///     `synthesize_binary` and `synthesize_text` build change bytes from a forked seeded source.
/// Why:
///     Each trace operation writes deterministic bytes and records them in attempt captures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { editText, synthesizeBinary, synthesizeText } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::{
    edit_text,
    synthesize_binary,
    synthesize_text,
};
/// Import the staging turn queue and runner.
/// What:
///     `StagingQueue` serializes staging commands one after another,
///     and `run_in_staging_order` awaits the shared turn.
/// Why:
///     Native Git takes one shared index lock for adds across in-flight trace operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInStagingOrder, type StagingQueue } from './staging-one-at-a-time-fixture.ts';
/// ```
use crate::scenario_preparation_staging_queue::{
    StagingQueue,
    run_in_staging_order,
};
/// Import the attempt starter and connection observer.
/// What:
///     `start_explicit_attempt` starts an explicit-path commit with empty extras,
///     and `RunningConnectionWait` waits for the wrapper's service connection.
/// Why:
///     The trace executor starts attempts and releases the capture claim after connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt, waitForConnection } from './worker-fixture.ts';
/// ```
use super::attempt::start_explicit_attempt;
/// What:
/// `RunningConnectionWait` is the trait that observes whether a running wrapper connected to its commit service;
/// its sibling the native observer waits on a live client socket.
/// Why:
/// the trace executor waits for the wrapper's connection through this seam before it releases a claim.
use super::connection::RunningConnectionWait;
/// Import the claim signals and planner.
/// What:
///     `ClaimSignal`,
///     `SettledClaimsGuard`,
///     `TracePathClaim` and `plan_operation_claims` model path claims and wait signals.
/// Why:
///     Operation execution awaits blockers and raises its capture and finish signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PathClaim, claims map and Promise.withResolvers
/// ```
use super::trace_claims::{
    ClaimSignal,
    SettledClaimsGuard,
    TracePathClaim,
    plan_operation_claims,
};
/// Import the deterministic random source.
/// What:
///     `SeededRandom` forks one child per operation and changed path.
/// Why:
///     Change content depends only on the operation label,
///     path text and shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the sorted map type for shared claims.
/// What:
///     `BTreeMap` stores one live claim per selected repository path.
/// Why:
///     Lanes look up blockers and overwrite claims by path while running concurrently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Claims = Map<string, PathClaim>;
/// ```
use std::collections::BTreeMap;
/// Import the shared reference pointer.
/// What:
///     `Arc` shares one claim signal between the map,
///     blockers and the settling guard.
/// Why:
///     The same promise object must be awaited by every dependent operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared Promise object
/// ```
use std::sync::Arc;
/// Import the asynchronous mutex used to share ledger and claim state.
/// What:
///     `tokio::sync::Mutex` guards the ledger and claim map between await points.
/// Why:
///     Prepared trace lanes run concurrently but mutate the same ledger and claim map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // single-threaded event loop serializes synchronous map and ledger updates
/// ```
use tokio::sync::Mutex;

/// What:
///  New bytes for one change,
///  or the instruction to delete the path.
/// Why:
///  A deletion writes no content while every other change returns exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangeBytes = Buffer | 'delete';
/// ```
enum ChangeContent {
    /// Delete the path and record absent bytes.
    Delete,
    /// What:
    /// `Bytes` carries the exact bytes one change writes into the worktree;
    /// its sibling `Delete` carries no bytes at all.
    /// Why:
    /// the executor writes these bytes and records them as the change's content.
    Bytes(
        /// What:
        /// `Vec<u8>` is the owned growable byte list of the new file content;
        /// its sibling `String` would not allow non-UTF-8 bytes in a file.
        /// Why:
        /// binary and text changes share this one byte buffer.
        Vec<u8>,
    ),
}

/// What:
///  Compute one change's bytes against the current worktree.
/// Why:
///  Deletions vanish,
///  binary changes synthesize NUL-leading bytes,
///  additions and renames synthesize text,
///  and modifications edit current text or synthesize fresh text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function changeBytes({ context, operation, change }) { ... }
/// ```
async fn change_bytes(
    repository: &dyn ConcurrentWorkerRepository,
    random: &SeededRandom,
    operation: &TraceOperation,
    change: &TraceOperationChange,
) -> Result<ChangeContent, String> {
    // What: Fork one seeded source labelled by the operation and changed path.
    // Why: Every change draws deterministically from that exact pair even when lanes interleave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = context.random.fork(`${operation.label}:${change.path}`);
    // ```
    let mut source: SeededRandom = random.fork(format!("{}:{}", operation.label, change.path));
    // What: Return deletion for a delete change before any content draw.
    // Why: `changeBytes` returns `'delete'` immediately for a delete kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (change.shape.kind === 'delete') return 'delete';
    // ```
    if change.shape.kind == TraceReplayChangeKind::Delete {
        return Ok(ChangeContent::Delete);
    }
    // What: Synthesize binary bytes when the shape records binary content.
    // Why: Binary changes branch before add,
    //  rename and modify handling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (change.shape.binary) return synthesizeBinary({ random: source, size: change.shape.size });
    // ```
    if change.shape.binary {
        // What: Generate the binary payload with the capped binary generator.
        // Why: The resulting bytes start with NUL so Git treats them as binary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return synthesizeBinary({ random: source, size: change.shape.size });
        // ```
        let bytes = match synthesize_binary(&mut source, change.shape.size) {
            Ok(value) => value,
            Err(error) => return Err(error.to_string()),
        };
        // What: Wrap the generated bytes as a content write.
        // Why: The caller writes them and records them in the ledger.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes;
        // ```
        return Ok(ChangeContent::Bytes(bytes));
    }
    // What: Synthesize canonical text for additions and renames.
    // Why: Added and renamed destinations do not read current worktree bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (change.shape.kind === 'add' || change.shape.kind === 'rename') return synthesizeText({ random: source, size: change.shape.size });
    // ```
    let creates_text: bool = match change.shape.kind {
        TraceReplayChangeKind::Add => true,
        TraceReplayChangeKind::Rename => true,
        TraceReplayChangeKind::Modify => false,
        TraceReplayChangeKind::Delete => false,
    };
    if creates_text {
        // What: Generate the replacement text at the shape's target size.
        // Why: The reference synthesizes fresh text for additions and renames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return synthesizeText({ random: source, size: change.shape.size });
        // ```
        let bytes = match synthesize_text(&mut source, change.shape.size) {
            Ok(value) => value,
            Err(error) => return Err(error.to_string()),
        };
        return Ok(ChangeContent::Bytes(bytes));
    }
    // What: Read the current worktree bytes of the modified path.
    // Why: Modification editing starts from whatever earlier writes left at this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = (await readWorktree({ repository, path: change.path })).bytes;
    // ```
    let current = read_worktree(repository, change.path.as_str()).await?;
    // What: Match the read bytes for missing or NUL-containing content.
    // Why: The reference synthesizes fresh text instead of editing a missing or binary file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (current === undefined || current.includes(0)) return synthesizeText({ random: source, size: change.shape.size });
    // ```
    let synthetic: bool = match current.bytes {
        None => true,
        Some(ref bytes) => bytes.as_slice().contains(&0u8),
    };
    if synthetic {
        // What: Generate fresh canonical text for an absent or binary current file.
        // Why: Editing lines requires present text bytes without NUL markers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return synthesizeText({ random: source, size: change.shape.size });
        // ```
        let bytes = match synthesize_text(&mut source, change.shape.size) {
            Ok(value) => value,
            Err(error) => return Err(error.to_string()),
        };
        return Ok(ChangeContent::Bytes(bytes));
    }
    // What: Extract present current bytes after the synthetic checks.
    // Why: The edit generator needs a byte slice of the current file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const currentBytes = current;
    // ```
    let Some(current_bytes) = current.bytes else {
        return Err(String::from("the synthesis branch received absent bytes"));
    };
    // What: Edit the current lines using the shape's added and deleted counts.
    // Why: The edit generator consumes draws in the same order as the TypeScript reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return editText({ random: source, current: currentBytes, added: change.shape.added, deleted: change.shape.deleted });
    // ```
    let edited = match edit_text(
        &mut source,
        current_bytes.as_slice(),
        change.shape.added,
        change.shape.deleted,
    ) {
        Ok(value) => value,
        Err(error) => return Err(error.to_string()),
    };
    return Ok(ChangeContent::Bytes(edited));
}

/// What:
///  Write one worktree change while holding the shared ledger lock.
/// Why:
///  Concurrent trace lanes record their writes in one ledger without holding the lock across process waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeWorktree({ ...context, path, code });
/// ```
async fn write_shared_worktree(
    repository: &dyn ConcurrentWorkerRepository,
    shared_ledger: &Mutex<&mut WorkloadLedger>,
    path: &str,
    bytes: Option<&[u8]>,
) -> Result<(), String> {
    // What: Lock the shared ledger for this worktree write.
    // Why: The existing write helper needs one mutable ledger and records the intent beside the file write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ledger.recordWorktree({ path, bytes });
    // ```
    let mut guard = shared_ledger.lock().await;
    // What: Borrow the inner mutable ledger reference.
    // Why: The helper signature takes `&mut WorkloadLedger`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ledger = context.ledger;
    // ```
    let ledger_ref: &mut WorkloadLedger = &mut **guard;
    // What: Delegate to the shared worktree writer.
    // Why: It writes or removes the file and records the ledger entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ repository, ledger: ledgerRef, path, ...(bytes === undefined ? {} : { bytes }) });
    // ```
    return write_worktree(repository, ledger_ref, path, bytes).await;
}

/// What:
///  Run one wrapper staging command and record its auxiliary in the shared ledger.
/// Why:
///  The existing wrapper helper owns process control and auxiliary recording,
///  and the real ledger merges that record under the shared lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWrapper({ ...context, label, args, mustSucceed: true });
/// ```
async fn run_staging_wrapper(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    shared_ledger: &Mutex<&mut WorkloadLedger>,
    label: &str,
    arguments: &[String],
) -> Result<(), String> {
    // What: Create a temporary ledger for the existing wrapper helper.
    // Why: The helper takes a mutable ledger and awaits process settlement inside that borrow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temporaryLedger = createLedger();
    // ```
    let mut temporary: WorkloadLedger = create_ledger();
    // What: Run the wrapper command with must-succeed metadata through the shared helper.
    // Why: Process arguments,
    //  environment and auxiliary outcome stay defined in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWrapper({ repository, ledger: temporaryLedger, label, args: arguments, mustSucceed: true });
    // ```
    let _outcome = run_wrapper(
        process,
        repository,
        &mut temporary,
        label,
        arguments,
        true,
    )
    .await?;
    // What: Snapshot the temporary ledger to read the one auxiliary record.
    // Why: The real ledger must receive the same completed record in completion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { auxiliaries } = temporaryLedger.snapshot();
    // ```
    let snapshot = temporary.snapshot();
    // What: Lock the shared ledger and transfer the auxiliary records.
    // Why: The lock is held only for the record insertion and never across process settlement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const auxiliary of auxiliaries) context.ledger.addAuxiliary(auxiliary);
    // ```
    let mut guard = shared_ledger.lock().await;
    let ledger_ref: &mut WorkloadLedger = &mut **guard;
    for auxiliary in snapshot.auxiliaries {
        ledger_ref.add_auxiliary(auxiliary);
    }
    return Ok(());
}

/// What:
///  Apply every change of one operation in trace order.
/// Why:
///  Edits read earlier writes' bytes,
///  and rename sources are removed after their destinations are written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await operation.changes.reduce(async (previous, change) => { ... }, Promise.resolve());
/// ```
async fn apply_changes(
    repository: &dyn ConcurrentWorkerRepository,
    shared_ledger: &Mutex<&mut WorkloadLedger>,
    random: &SeededRandom,
    operation: &TraceOperation,
) -> Result<(), String> {
    // What: Visit changes in operation order.
    // Why: Sequential awaiting preserves the edit-reads-previous-write contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const change of operation.changes) { ... }
    // ```
    for change in &operation.changes {
        // What: Compute this change's bytes or deletion instruction.
        // Why: Content depends on the current worktree and the forked operation source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = await changeBytes({ context, operation, change });
        // ```
        let content = change_bytes(repository, random, operation, change).await?;
        // What: Write or delete the change's destination path.
        // Why: The worktree must hold the newly computed content before later changes read it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeWorktree({ ...context, path: change.path, ...(content === 'delete' ? {} : { bytes: content }) });
        // ```
        match content {
            ChangeContent::Delete => {
                write_shared_worktree(repository, shared_ledger, change.path.as_str(), None).await?;
            }
            ChangeContent::Bytes(bytes) => {
                write_shared_worktree(
                    repository,
                    shared_ledger,
                    change.path.as_str(),
                    Some(bytes.as_slice()),
                )
                .await?;
            }
        }
        // What: Remove a present rename source path after writing the destination.
        // Why: The reference deletes `change.from` after handling `change.path`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (change.from !== undefined) await writeWorktree({ ...context, path: change.from });
        // ```
        if let Some(from_path) = &change.from {
            write_shared_worktree(repository, shared_ledger, from_path.as_str(), None).await?;
        }
    }
    return Ok(());
}

/// What:
///  Run an operation after awaiting its blockers,
///  applying changes,
///  staging creations and committing explicit paths.
/// Why:
///  This preserves trace claim release,
///  staging serialization,
///  captured bytes,
///  service connection wait and staged-state cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runClaimedOperation({ context, operation, blockers, captured, staging }) { ... }
/// ```
async fn run_claimed_operation(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    shared_ledger: &Mutex<&mut WorkloadLedger>,
    random: &SeededRandom,
    operation: &TraceOperation,
    blockers: Vec<Arc<ClaimSignal>>,
    captured: Arc<ClaimSignal>,
    staging: &StagingQueue,
    connection: &dyn RunningConnectionWait,
) -> Result<AttemptRecord, String> {
    // What: Wait for every blocker signal in operation order.
    // Why: Every blocker eventually resolves because earlier operations always raise both signals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(blockers);
    // ```
    for blocker in blockers {
        blocker.wait().await;
    }
    // What: Apply this operation's changes after blockers permit it.
    // Why: Writes on shared paths must happen after earlier captures or landings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await applyChanges({ context, operation });
    // ```
    apply_changes(repository, shared_ledger, random, operation).await?;
    // What: Stage created paths through one serialized staging turn when there are any.
    // Why: The reference runs `git add -- ...adds` serially and records each staged path on success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (operation.adds.length > 0) await runInStagingOrder({ queue: staging, command: async () => { ... } });
    // ```
    if !operation.adds.is_empty() {
        // What: Spell the staging auxiliary label from the operation label.
        // Why: The reference labels the wrapper command `${operation.label} add`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const label = `${operation.label} add`;
        // ```
        let staging_label: String = format!("{} add", operation.label);
        // What: Build the exact add argument vector.
        // Why: The wrapper receives `add -- <adds in plan order>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['add', '--', ...operation.adds];
        // ```
        let mut staging_arguments: Vec<String> = Vec::with_capacity(operation.adds.len() + 2);
        staging_arguments.push(String::from("add"));
        staging_arguments.push(String::from("--"));
        staging_arguments.extend(operation.adds.iter().cloned());
        // What: Run the staging command while holding one turn of the shared staging queue.
        // Why: Two staging commands must never overlap their shared index lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runInStagingOrder({ queue: staging, command: async () => {
        //   await runWrapper({ ...context, label, args, mustSucceed: true });
        //   operation.adds.forEach(path => context.ledger.recordStaged({ path, staged: true }));
        // }});
        // ```
        let stage_result: Result<(), String> = run_in_staging_order(staging, async {
            run_staging_wrapper(
                process,
                repository,
                shared_ledger,
                staging_label.as_str(),
                staging_arguments.as_slice(),
            )
            .await?;
            let mut guard = shared_ledger.lock().await;
            let ledger_ref: &mut WorkloadLedger = &mut **guard;
            for path in &operation.adds {
                ledger_ref.record_staged(path.as_str(), true);
            }
            return Ok::<(), String>(());
        })
        .await;
        stage_result?;
    }
    // What: Start the explicit-path commit attempt for this operation.
    // Why: The launcher captures selected worktree bytes and head before running the wrapper commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await startAttempt({ ...context, label: operation.label, paths: operation.selected, mode: 'explicit' });
    // ```
    let attempt = start_explicit_attempt(
        process,
        repository,
        operation.label.as_str(),
        operation.selected.as_slice(),
    )
    .await?;
    // What: Wait until the wrapper connected to the service or settled first.
    // Why: The bytes are then final and this operation's captured claim may be released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitForConnection(attempt.running);
    // ```
    let _connection = connection.wait_for_connection(attempt.running()).await?;
    // What: Raise this operation's captured claim.
    // Why: Later overlaps that wait only for capture may now proceed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // captured.resolve();
    // ```
    captured.raise();
    // What: Wait for the process outcome and finish the attempt with a temporary ledger.
    // Why: Holding the shared ledger across process settlement would block other lanes' writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = await attempt.finished;
    // ```
    let record: AttemptRecord = {
        let mut temporary: WorkloadLedger = create_ledger();
        attempt.finish(&mut temporary).await?
    };
    // What: Add the finished attempt to the shared ledger under the lock.
    // Why: The attempt's captured bytes and outcome join completion-ordered ledger attempts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context.ledger.addAttempt(record);
    // ```
    {
        let mut guard = shared_ledger.lock().await;
        let ledger_ref: &mut WorkloadLedger = &mut **guard;
        ledger_ref.add_attempt(record.clone());
    }
    // What: Clear deliberate staged markers when the commit exited zero.
    // Why: A landed explicit commit takes its added paths out of the deliberate staged set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (record.outcome.exitCode === 0) operation.adds.forEach(path => context.ledger.recordStaged({ path, staged: false }));
    // ```
    if record.outcome.exit_code == 0.0 {
        let mut guard = shared_ledger.lock().await;
        let ledger_ref: &mut WorkloadLedger = &mut **guard;
        for path in &operation.adds {
            ledger_ref.record_staged(path.as_str(), false);
        }
    }
    // What: Return this operation's finished attempt record.
    // Why: The caller adds it to the completion-ordered result list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return record;
    // ```
    return Ok(record);
}

/// What:
///  Plan and run one trace operation with claims registered and released safely.
/// Why:
///  The guard releases both signals on success and error so dependent operations never hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runOperation({ context, operation, claims, staging }) { ... }
/// ```
pub(crate) async fn run_operation(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    shared_ledger: &Mutex<&mut WorkloadLedger>,
    shared_claims: &Mutex<BTreeMap<String, TracePathClaim>>,
    random: &SeededRandom,
    operation: &TraceOperation,
    staging: &StagingQueue,
    connection: &dyn RunningConnectionWait,
) -> Result<AttemptRecord, String> {
    // What: Compute blockers and register claims in one claim-map lock scope.
    // Why: The read and registration step is synchronous in the TypeScript runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = planClaims(claims, operation);
    // ```
    let pending = {
        let mut claims = shared_claims.lock().await;
        plan_operation_claims(&mut *claims, operation)
    };
    // What: Create the settling guard holding both signals before any await.
    // Why: Every return or error path drops it and raises capture and finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using _settled = { [Symbol.dispose]() { captured.resolve(); finished.resolve(); } };
    // ```
    let _signal_guard = SettledClaimsGuard::new(
        Arc::clone(&pending.captured),
        Arc::clone(&pending.finished),
    );
    // What: Run the claimed operation and return its finished record.
    // Why: The guard drops only after the awaited operation completes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runClaimedOperation({ ... });
    // ```
    return run_claimed_operation(
        process,
        repository,
        shared_ledger,
        random,
        operation,
        pending.blockers,
        Arc::clone(&pending.captured),
        staging,
        connection,
    )
    .await;
}
