//! What:
//!  Stages new bytes for a path and leaves a different unstaged tail in the worktree.
//! Why:
//!  The TypeScript `stagePartially` writes the staged version through the wrapper,
//!  records the path as deliberately staged,
//!  and then edits the worktree tail so an index commit takes only the staged bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await stagePartially({ context, path: 'partial.txt' });
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_attempt_launch::run_wrapper;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_worktree::write_worktree;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::seeded_random::SeededRandom;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::trace_replay_content::{
    edit_text,
    synthesize_text,
};

/// What:
///  Stage new bytes for a path,
///  then leave a different unstaged tail in the worktree.
/// Why:
///  Index commit baselines and lint-staged scenarios need a path whose index blob
///  differs from its worktree bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = synthesizeText({ random: context.random.fork(`${path}:staged`), size: 600 });
/// await writeWorktree({ ...context, path, bytes: staged });
/// await runWrapper({ ...context, label: `add ${path}`, args: ['add', '--', path], mustSucceed: true });
/// context.ledger.recordStaged({ path, staged: true });
/// await writeWorktree({ ...context, path, bytes: editText({ random: context.random.fork(`${path}:tail`), current: staged, added: 2, deleted: 0 }) });
/// ```
pub async fn stage_partially(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    path: &str,
) -> Result<(), String> {
    let mut staged_source: SeededRandom = random.fork(format!("{path}:staged"));
    let staged: Vec<u8> = match synthesize_text(&mut staged_source, 600.0) {
        Ok(value) => value,
        Err(error) => return Err(error.to_string()),
    };
    write_worktree(
        repository,
        ledger,
        path,
        Some(staged.as_slice()),
    )
    .await?;
    let add_arguments: Vec<String> = vec![
        String::from("add"),
        String::from("--"),
        String::from(path),
    ];
    let label: String = format!("add {path}");
    let _outcome = run_wrapper(
        process,
        repository,
        ledger,
        label.as_str(),
        &add_arguments,
        true,
    )
    .await?;
    ledger.record_staged(path, true);
    let mut tail_source: SeededRandom = random.fork(format!("{path}:tail"));
    let tail: Vec<u8> = match edit_text(
        &mut tail_source,
        staged.as_slice(),
        2.0,
        0.0,
    ) {
        Ok(value) => value,
        Err(error) => return Err(error.to_string()),
    };
    write_worktree(
        repository,
        ledger,
        path,
        Some(tail.as_slice()),
    )
    .await?;
    return Ok(());
}
