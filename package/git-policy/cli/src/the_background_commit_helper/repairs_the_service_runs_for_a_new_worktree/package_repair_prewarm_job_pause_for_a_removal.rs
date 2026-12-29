//! What:
//!  The pause a filling of Cargo build folders makes between two folders while a removal of its worktree waits.
//! Why:
//!  A removal holds the filling's record exclusively while it runs.
//!  The filling looks at that hold before every folder,
//!  waits with no file open in the worktree,
//!  and goes on once the hold is gone or gives the filling back to the queue at a bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = openClaim(item); for (const folder of folders) { if (!await waitWhilePaused(claim, longest)) return retry(); await fill(folder); }
//! ```

/// Import the lookup of a filling's claimed record.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::find_claim;
/// Import the one item a record of the service holds and the queue it stands in.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
/// Import the plain-file open that submits no blocking read.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file;
/// Import the owned path of the claimed record.
use std::path::PathBuf;

/// How often a filling paused by a removal looks at the hold before the next folder.
///  Why 50 ms:
///  the removal looks at the process table every 50 ms (`OWN_SERVICE_LOOK_PAUSE`),
///  so this pause wakes it at the same pace and costs no folder while the removal waits.
pub(super) const COPY_PAUSED_LOOK_PAUSE: std::time::Duration = std::time::Duration::from_millis(50);

/// How long one filling stays paused before it goes back to the queue.
///  Why a bound:
///  a removal a person stopped (`Ctrl+Z`) keeps its hold for as long as it stands,
///  and nothing in this program waits without an end.
///  Why this long:
///  a removal may use its whole `OWN_SERVICE_RELINK_WAIT` before it begins,
///  and the longest removal measured on 2026-12-29 took 9,841 ms,
///  so four of those waits leave a removal at work three of them for its own steps.
pub(super) const COPY_PAUSE_LONGEST: std::time::Duration =
    crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OWN_SERVICE_RELINK_WAIT
        .saturating_mul(4);

/// What:
///  The claimed record of this filling,
///  opened once before its folders begin,
///  so a removal's exclusive hold on the record pauses the copy between folders.
/// Why:
///  The record keeps its inode through the claim and every renewal,
///  so one open descriptor sees a hold the removal placed on any name of the record.
pub(super) fn the_claim_holding_the_filling(item: &WorkItem) -> Option<std::fs::File> {
    let work: PathBuf = work_directory(item.git_dir.as_path());
    let path: PathBuf = find_claim(work.as_path(), item.id().as_str())?;
    return open_plain_file(path.as_path()).ok();
}

/// What:
///  Wait while a removal holds this filling's record exclusively.
/// Why:
///  A removal that waits for the own service holds the record until it goes through,
///  is refused or dies,
///  so the copy starts no further folder and holds no file open in the worktree while the removal looks,
///  and goes on where it paused when the kernel drops that hold.
///  The answer is `false` when the hold outlasted `longest`,
///  so the caller gives the filling back to the queue instead of waiting on.
pub(super) async fn wait_while_a_removal_pauses_the_copy(
    claim: Option<&std::fs::File>,
    longest: std::time::Duration,
) -> bool {
    let Some(file) = claim else {
        return true;
    };
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        match file.try_lock_shared() {
            Ok(()) => {
                let _released = file.unlock();
                return true;
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                if began.elapsed() >= longest {
                    return false;
                }
                tokio::time::sleep(COPY_PAUSED_LOOK_PAUSE).await;
            }
            Err(std::fs::TryLockError::Error(_)) => return true,
        }
    }
}
