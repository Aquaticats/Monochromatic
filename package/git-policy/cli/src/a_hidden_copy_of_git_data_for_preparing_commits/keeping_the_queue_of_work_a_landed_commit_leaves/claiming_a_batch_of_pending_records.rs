//! What:
//!  Claiming a small batch of pending records for one look of the drain.
//! Why:
//!  A look that claims every pending item holds items no worker will begin for minutes,
//!  so the drain takes a bounded batch and leaves the rest pending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claims = claimBatchOf(workDir, priorityKinds, otherKinds, limit);
//! ```

use super::a_filling_waits_for_a_relink_of_its_worktree::filling_waits_for_relink;
use super::claim_owners_one_look_reads_once::ClaimOwnersOfOneLook;
use super::landed_sweep_one_per_repository::{
    LandedSweepWaiting,
    waiting_landed_sweep,
};
use super::push_record_waiting_for_its_programs::Reading;
use super::work_item_record::Claimed;
use super::work_item_claim_taking::{
    ClaimsOfALook,
    stamp_modification_time,
    take_entry,
    waiting_push_record,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    entries_oldest_first,
    state_directory,
};
use super::work_item_record::WorkItem;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  How long until the pending unfinished-add record `id` is worth looking at again,
///  or nothing when it may be claimed now.
/// Why:
///  A paused record waits until its modification time;
///  a record waiting on a live claim,
///  ask or pass claim is looked at after `pause_before_the_next_look`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unfinishedAddWait(workDir: string, id: string, queued: number, owners: ClaimOwnersOfOneLook): number | undefined;
/// ```
pub(crate) fn unfinished_add_wait(
    work_dir: &Path,
    id: &str,
    queued: SystemTime,
    owners: &mut ClaimOwnersOfOneLook,
) -> Option<Duration> {
    if !id.starts_with(format!("{}-", WorkKind::Maintenance.name()).as_str()) {
        return None;
    }
    let text = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(state_directory(work_dir, PENDING).join(id).as_path()).ok()?;
    let item = WorkItem::decode(text.as_str()).ok()?;
    if item.kind != WorkKind::Maintenance
        || item.branch_ref
            != crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE
        || item.parent.is_empty()
    {
        return None;
    }
    let now: SystemTime = SystemTime::now();
    if queued > now {
        return Some(queued.duration_since(now).unwrap_or_default());
    }
    let home = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(item.git_dir.as_path());
    let prefix = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix(item.parent.as_str());
    let slot_claim_lives: bool = owners.a_live_command_holds(home.as_path(), prefix.as_os_str());
    let give_way: PathBuf = home.join(format!("{}.give-way", item.parent));
    let ask_lives: bool = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::a_word_asks_a_live_process(give_way.as_path());
    let pass_folder = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::given_up_folder(item.git_dir.as_path());
    let pass_lives: bool = owners.a_live_command_holds(
        pass_folder.as_path(),
        std::ffi::OsStr::new(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::UNFINISHED_ADD_PASS_CLAIM),
    );
    if !slot_claim_lives && !ask_lives && !pass_lives {
        return None;
    }
    return Some(pause_before_the_next_look(
        now.duration_since(queued).unwrap_or_default(),
    ));
}

/// What:
///  How long a record that has waited `waited` rests before the service looks at it again:
///  as long as it has waited already,
///  at least `LOOK_AGAIN_AFTER` and at most `WITHDRAW_CEILING`.
///  `clamp` keeps a value between two bounds.
/// Why:
///  A record is found free at the latest after twice the time its reason lasted,
///  and a reason that lasts long still costs few looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pauseBeforeTheNextLook = (waited: number) => Math.min(Math.max(waited, LOOK_AGAIN_AFTER), WITHDRAW_CEILING);
/// ```
pub(crate) fn pause_before_the_next_look(waited: Duration) -> Duration {
    return waited.clamp(
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING,
    );
}

/// Whether the pending maintenance record `id` waits for a claim,
/// an ask or a pass claim,
/// or for its pause to end.
pub(crate) fn unfinished_add_waits_for_slot_claim(
    work_dir: &Path,
    id: &str,
    queued: SystemTime,
    owners: &mut ClaimOwnersOfOneLook,
) -> bool {
    return unfinished_add_wait(work_dir, id, queued, owners).is_some();
}

/// What:
///  The earliest wait among the pending unfinished-add records of `work_dir`,
///  or nothing when none waits;
///  the drain names it in its next wait.
/// Why:
///  The drain names that moment in its wait so the service comes back without a busy wait,
///  and stays alive because no later start is certain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unfinishedAddWaitInPending(workDir: string): number | undefined;
/// ```
pub(crate) fn unfinished_add_wait_in_pending(work_dir: &Path) -> Option<Duration> {
    let mut earliest: Option<Duration> = None;
    let mut owners: ClaimOwnersOfOneLook = ClaimOwnersOfOneLook::before_any_question();
    for (id, queued) in entries_oldest_first(work_dir, PENDING) {
        if let Some(wait) = unfinished_add_wait(work_dir, id.as_str(), queued, &mut owners) {
            earliest = Some(match earliest {
                Some(known) => known.min(wait),
                None => wait,
            });
        }
    }
    return earliest;
}

/// What:
///  Claim a small batch of pending items for one look of the drain:
/// every pending push and up to `limit` items of the priority kinds (a relink),
/// or,
///  when none of those is pending,
///  up to `limit` items of the other kinds,
/// taking at most one item of a kind for one worktree.
/// Why:
///  A look that claims every pending item holds items no worker will begin for minutes,
/// so another service cannot run them.
///  A waiting kind is taken before housekeeping,
///  and housekeeping items of one worktree keep
/// their turn for a later batch instead of claiming items one wave will not start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimBatchOf(workDir, priorityKinds, otherKinds, limit) // { claimed, waitingForPrograms }
/// ```
pub(crate) fn claim_batch_of(
    work_dir: &Path,
    priority: &[WorkKind],
    others: &[WorkKind],
    limit: usize,
) -> Result<ClaimsOfALook, String> {
    let entries: Vec<(String, SystemTime)> = entries_oldest_first(work_dir, PENDING);
    let claims_pushes: bool =
        priority.contains(&WorkKind::Push) || others.contains(&WorkKind::Push);
    let mut claimed: Vec<Claimed> = Vec::new();
    let mut waiting_for_programs: Vec<Reading> = Vec::new();
    let mut waiting_for_sweep: Vec<LandedSweepWaiting> = Vec::new();
    let mut waiting_for_relink: Vec<String> = Vec::new();
    let mut waiting_for_slot: Vec<String> = Vec::new();
    // What: the claims this look has read, each folder of them once.
    // Why:  every waiting unfinished add asks about its own claim, and a listing per question is every record times every name.
    // In TS: `const owners = new ClaimOwnersOfOneLook();`
    let mut owners: ClaimOwnersOfOneLook = ClaimOwnersOfOneLook::before_any_question();
    // What: whether this look already claimed a landed sweep of this directory.
    // Why:  one sweep at a time per repository, and the running registry covers sweeps another look started.
    // In TS: `let claimedSweep = false;`
    let mut claimed_sweep: bool = false;
    // What: the kinds in the order the look tries them: the kinds a person waits for first, then the rest.
    // Why:  a relink must not wait behind older housekeeping when both are pending.
    // In TS: `const groups = [priority, others];`
    let groups: [&[WorkKind]; 2] = [priority, others];
    for group in groups {
        if group.is_empty() {
            continue;
        }
        // What: how many non-push items this group has taken, bounded by `limit`.
        // Why:  a batch is what the workers can begin in one wave, not the whole queue.
        // In TS: `let taken = 0;`
        let mut taken: usize = 0;
        // What: the (kind, worktree) pairs this batch has already taken.
        // Why:  two items of one kind for one worktree run in different waves, so the second is not begun here.
        // In TS: `const chosen = new Set<string>();`
        let mut chosen: Vec<(WorkKind, PathBuf)> = Vec::new();
        for (id, queued) in &entries {
            let is_push: bool = id.starts_with(format!("{}-", WorkKind::Push.name()).as_str());
            if claims_pushes
                && group.contains(&WorkKind::Push)
                && is_push
                && let Some(reading) = waiting_push_record(work_dir, id.as_str())
            {
                waiting_for_programs.push(reading);
                continue;
            }
            let mut found_kind: Option<WorkKind> = None;
            for candidate in group {
                if id.starts_with(format!("{}-", candidate.name()).as_str()) {
                    found_kind = Some(*candidate);
                    break;
                }
            }
            let Some(kind): Option<WorkKind> = found_kind else {
                continue;
            };
            // What: A landed sweep is left pending while another sweep of this repository runs or was claimed by this look.
            // Why:  It keeps the lane free, spends no try and no place of the wave, and the drain looks again after its own
            //  pause.
            // In TS: `if (waits) { waitingForSweep.push(waits); continue; }`
            if let Some(waiting) = waiting_landed_sweep(
                id.as_str(),
                work_dir,
                kind == WorkKind::LandedSweep,
                claimed_sweep,
            ) {
                waiting_for_sweep.push(waiting);
                continue;
            }
            if filling_waits_for_relink(id.as_str(), work_dir) {
                waiting_for_relink.push(String::from(id));
                continue;
            }
            if unfinished_add_waits_for_slot_claim(work_dir, id.as_str(), *queued, &mut owners) {
                waiting_for_slot.push(String::from(id));
                continue;
            }
            if kind != WorkKind::Push && taken >= limit {
                break;
            }
            if kind != WorkKind::Push {
                let pending: PathBuf = state_directory(work_dir, PENDING).join(id.as_str());
                if let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(pending.as_path())
                    && let Ok(item) = WorkItem::decode(text.as_str())
                    && chosen.contains(&(kind, item.repository.clone()))
                {
                    continue;
                }
            }
            if let Some(taken_item) = take_entry(
                work_dir,
                id.as_str(),
                *queued,
                group,
                &ClaimTime::read(),
                &stamp_modification_time,
            )? {
                claimed_sweep = claimed_sweep || taken_item.item.kind == WorkKind::LandedSweep;
                if taken_item.item.kind != WorkKind::Push {
                    taken += 1;
                    chosen.push((taken_item.item.kind, taken_item.item.repository.clone()));
                }
                claimed.push(taken_item);
            }
        }
        if !claimed.is_empty() {
            return Ok(ClaimsOfALook {
                claimed,
                waiting_for_programs,
                waiting_for_sweep,
                waiting_for_relink,
                waiting_for_slot,
            });
        }
    }
    return Ok(ClaimsOfALook {
        claimed,
        waiting_for_programs,
        waiting_for_sweep,
        waiting_for_relink,
        waiting_for_slot,
    });
}
