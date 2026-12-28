//! What:
//!  The steps that take one pending record out of the queue:
//! the oldest pending item,
//! the oldest pending item of some kinds,
//! every pending item of one round from a single listing,
//! and the one step all three share,
//! with the stamp that keeps a claim's lease readable.
//! Why:
//!  A rename is the whole exclusion between two consumers of one queue,
//! and the three ways of taking work differ only in the listing they walk,
//! so they sit together and read the record they take (`work_item_record.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const one = claimNextOf(workDir, now, kinds); const all = claimAllOf(workDir, kinds);
//! ```

use super::a_filling_waits_for_a_relink_of_its_worktree::filling_waits_for_relink;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_one_per_repository::LandedSweepWaiting;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::Reading;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    Claimed,
    WorkItem,
    record_of_a_later_release,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    FAILED,
    PENDING,
    RECOVERING,
    claim_file_name,
    entries_oldest_first,
    id_of_entry,
    new_generation,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::path::{
    Path,
    PathBuf,
};
use std::time::SystemTime;

/// What:
///  Set the modification time of the file at `path` to now.
/// Why:
///   A release that cannot read the reading in a claim's name ages the claim by the file's modification time,
/// which a rename keeps.
/// Claims and renewals are renames,
/// so without this such a reader sees the time the item was queued,
/// not the last renewal,
/// and takes a live holder's claim.
/// A failure is returned,
/// because a claim or renewal that went on without the stamp
///  would be one that such a reader takes (a file another user owns cannot be stamped).
///  The file is opened as a plain one (`crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file`):
/// a queue entry that is a named pipe is a record this command cannot read rather than a wait with no end,
/// and a claim step that waited for a writer would hold the round for as long as the pipe has no reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await utimesPlain(path, new Date(), new Date()) // refuses a name that is not a plain file
/// ```
pub(crate) fn stamp_modification_time(path: &Path) -> std::io::Result<()> {
    return crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file(path)?.set_modified(SystemTime::now());
}

/// How a claim or renewal stamps the file it holds.
pub(crate) type Stamp<'a> = &'a dyn Fn(&Path) -> std::io::Result<()>;

/// The path of the file that holds the claim of `id` now,
/// or nothing when it is not claimed or being recovered.
pub fn find_claim(
    work_dir: &Path,
    id: &str,
) -> Option<PathBuf> {
    // `claimed` first, then `recovering`, each oldest first; the first entry that is the claim of `id`.
    for state in [CLAIMED, RECOVERING] {
        for (name, _modified) in entries_oldest_first(work_dir, state) {
            if id_of_entry(name.as_str()) == id {
                return Some(state_directory(work_dir, state).join(name));
            }
        }
    }
    return None;
}

/// What:
///  Claim the oldest pending item by renaming it into `claimed` under a name that carries a fresh generation and the
///  reading `now`.
/// A record that does not decode is moved to `failed` so it cannot block the queue.
/// Why:
///   A rename is atomic:
/// of two consumers racing for one item,
/// the loser sees the file gone and takes the next one.
/// The generation and the reading are in the name,
/// so the claim is whole from the instant it exists;
/// nothing is written to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rename(join(workDir, 'pending', id), join(workDir, 'claimed', claimFileName(id, newGeneration(), now)))
/// ```
pub fn claim_next(
    work_dir: &Path,
    now: &ClaimTime,
) -> Result<Option<Claimed>, String> {
    return claim_next_of(
        work_dir,
        now,
        &[
            WorkKind::Review,
            WorkKind::Push,
            WorkKind::Maintenance,
            WorkKind::Trash,
            WorkKind::Prewarm,
            WorkKind::Relink,
            WorkKind::SubvolumeDelete,
            WorkKind::SnapshotAhead,
            WorkKind::LandedSweep,
        ],
    );
}

/// What:
///  Claim the oldest pending item of the given kinds,
/// leaving every other kind where it is.
/// Why:
///   Consumers of different kinds share one queue;
/// the kind starts the file name,
/// so a consumer never opens,
/// moves or stamps an item that belongs to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rename(join(workDir, 'pending', id), join(workDir, 'claimed', name)) // only ids that start with a handled kind
/// ```
pub fn claim_next_of(
    work_dir: &Path,
    now: &ClaimTime,
    kinds: &[WorkKind],
) -> Result<Option<Claimed>, String> {
    return claim_next_stamped(work_dir, now, kinds, &stamp_modification_time);
}

/// What:
///  Claim the pending entry `id` of `kind`,
///  or answer nothing when it is no entry to claim.
/// Why:
///   A command that runs one record's work itself,
///  rather than leaving it to the service,
///  must take that record first:
///  the rename out of `pending` is the one step only one consumer of the directory can win,
///  so the service's claim and this one cannot both succeed,
///  and the work is run once.
///  A record another party already claimed is no entry to claim,
///  which is how the command learns that the work is that party's.
///  The entry's age is read here and given back by a claim that cannot be taken,
///  so a queue that refuses a claim keeps its true age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queued = stat(join(workDir, 'pending', id)).mtime; const taken = take(id, queued, [kind], now())
/// ```
pub(crate) fn claim_of(
    work_dir: &Path,
    id: &str,
    kind: WorkKind,
    now: &ClaimTime,
) -> Result<Option<Claimed>, String> {
    let queued: SystemTime = match std::fs::metadata(state_directory(work_dir, PENDING).join(id)) {
        Ok(held) => match held.modified() {
            Ok(modified) => modified,
            Err(_unstampable) => SystemTime::now(),
        },
        Err(_gone) => return Ok(None),
    };
    return take_entry(work_dir, id, queued, &[kind], now, &stamp_modification_time);
}

/// What:
///  What one look at a work directory's `pending` took,
///  and what it left waiting for the programs of a command that still lives.
/// Why:
///   A record this look left is owed a later look:
/// those programs reach the service only with a wake that follows the record,
///  so the record waits for one that command still owes it,
/// and the look that left it says when the caller must come back
///  rather than waiting for a wake nothing sends (`service_work_drain_look_again.rs`).
///  It is not a claim,
/// so nothing is settled and no lease runs out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimsOfALook = { claimed: Claimed[]; waitingForPrograms: Reading[]; waitingForSweep: LandedSweepWaiting[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ClaimsOfALook {
    /// The records this look claimed,
    /// in the order it claimed them.
    pub(crate) claimed: Vec<Claimed>,
    /// The push records it left waiting,
    /// each one with the command whose programs it waits for.
    pub(crate) waiting_for_programs: Vec<Reading>,
    /// The landed sweeps it left waiting because another sweep of the repository is running.
    pub(crate) waiting_for_sweep: Vec<LandedSweepWaiting>,
    /// The filling records it left pending because a relink of their worktree is pending or claimed.
    pub(crate) waiting_for_relink: Vec<String>,
    /// The unfinished-add upkeep records it left pending because a live command holds the slot's claim.
    pub(crate) waiting_for_slot: Vec<String>,
}

/// Whether the pending maintenance record `id` asks a try for a slot whose live command holds the claim or asks a try to let go.
/// Why:
///  A claim held for minutes must not make a new record or run another maintenance on every look;
///  a command that asked a try to let go is still working there;
///  the record stays pending and the drain looks again after its deferring pause.
pub(crate) fn unfinished_add_waits_for_slot_claim(
    work_dir: &Path,
    id: &str,
) -> bool {
    if !id.starts_with(format!("{}-", WorkKind::Maintenance.name()).as_str()) {
        return false;
    }
    let text: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(state_directory(work_dir, PENDING).join(id).as_path()) {
        Ok(text) => text,
        Err(_unreadable) => return false,
    };
    let item: WorkItem = match WorkItem::decode(text.as_str()) {
        Ok(decoded) => decoded,
        Err(_refused) => return false,
    };
    if item.kind != WorkKind::Maintenance
        || item.branch_ref
            != crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE
        || item.parent.is_empty()
    {
        return false;
    }
    let home = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(item.git_dir.as_path());
    let prefix = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix(item.parent.as_str());
    if matches!(
        crate::converting_the_main_checkout::single_owner_claim::live_owner_of(
            home.as_path(),
            prefix.as_os_str(),
        ),
        Ok(Some(_))
    ) {
        return true;
    }
    let give_way = home.join(format!("{}.give-way", item.parent));
    let pid = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(give_way.as_path()).ok()
        .and_then(|text| text.trim().strip_prefix("pid=").and_then(|number| number.parse::<u32>().ok()));
    return pid.is_some_and(|pid| Path::new("/proc").join(pid.to_string()).exists());
}

/// What:
///  The reading of the pending push record `id` while it waits for the programs of a command that still lives,
///  or nothing when this look may claim it.
/// Why:
///   The record is read before it is claimed,
/// so a look that leaves a record where it is says why,
/// and the record a look left is still in `pending`,
/// which is what a control of the window reads.
///  The reading is the service's own (`reading_in_the_service`),
/// because this look runs in the process that holds the values a push runs with:
///  a record it already holds them for is claimed,
///  and only one whose command still owes them is left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waiting = readingInTheService(workDir, id)?.waits ? readingInTheService(workDir, id) : undefined
/// ```
pub(crate) fn waiting_push_record(
    work_dir: &Path,
    id: &str,
) -> Option<Reading> {
    let reading: Reading =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::reading_in_the_service(work_dir, id)?;
    return if reading.waits { Some(reading) } else { None };
}

/// What:
///  `claim_next_of` with the stamp of the claim's modification time given,
/// so a test can make the stamp fail.
/// Why:
///   The entry is taken into `recovering` under its claim name first,
/// where no reader of `claimed` looks and where the entry is this instance's alone;
/// only there is it stamped,
/// and only then published into `claimed`.
/// A claim that cannot be stamped or published goes back to `pending` with the modification time it had,
/// so a queue that cannot be drained keeps its true age and the backlog notice still fires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rename(pending, staged);
/// await stamp(staged);
/// await rename(staged, join(workDir, 'claimed', name))
/// ```
pub(crate) fn claim_next_stamped(
    work_dir: &Path,
    now: &ClaimTime,
    kinds: &[WorkKind],
    stamp: Stamp<'_>,
) -> Result<Option<Claimed>, String> {
    for (id, queued) in entries_oldest_first(work_dir, PENDING) {
        if let Some(taken) = take_entry(work_dir, id.as_str(), queued, kinds, now, stamp)? {
            return Ok(Some(taken));
        }
    }
    return Ok(None);
}

/// What:
///  Claims the pending entry `id` of one of `kinds`,
/// or answers nothing when it is no entry to claim.
/// Why:
///   The two ways of claiming,
/// one item at a time and a whole round,
/// differ only in the listing they walk,
/// so one function takes an entry and each caller drives it through its own listing.
/// `queued` is the entry's modification time,
///  which a claim that cannot be taken puts back.
///
/// # Errors
///
/// A generation that cannot be made,
/// or a claim that cannot be read.
pub(crate) fn take_entry(
    work_dir: &Path,
    id: &str,
    queued: SystemTime,
    kinds: &[WorkKind],
    now: &ClaimTime,
    stamp: Stamp<'_>,
) -> Result<Option<Claimed>, String> {
    let mut found_kind: Option<&WorkKind> = None;
    for candidate in kinds {
        if id.starts_with(format!("{}-", candidate.name()).as_str()) {
            found_kind = Some(candidate);
            break;
        }
    }
    let Some(kind) = found_kind else {
        return Ok(None);
    };
    // An id that is not a kind and what that kind names could make names that do not fit; it never becomes a claim.
    if !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::is_id_suffix(kind, &id[kind.name().len() + 1..]) {
        // A later release may add a kind whose name begins with one this build knows, and its record is that release's.
        let waiting: PathBuf = state_directory(work_dir, PENDING).join(id);
        if left_for_a_later_release(waiting.as_path()) {
            log(format!("the queued entry {id:?} is a record of a later release, so it is left for that release").as_str());
            return Ok(None);
        }
        quarantine_pending(
            work_dir,
            id,
            format!(
                "is not a kind and a suffix of at most {} characters: an object name, and for a push a branch digest after it",
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::MAX_ID_SUFFIX_LENGTH
            )
            .as_str(),
        );
        return Ok(None);
    }
    let pending_path: PathBuf = state_directory(work_dir, PENDING).join(id);
    // A repair holds only its own cleanup record. A second wake can still claim every other item.
    // Files that cannot be opened or locked keep the ordinary claim and quarantine checks.
    if *kind == WorkKind::Trash
        && let Ok(file) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file(pending_path.as_path())
        && let Err(std::fs::TryLockError::WouldBlock) = file.try_lock_shared()
    {
        return Ok(None);
    }
    // What: `*kind == WorkKind::Push` compares the value behind the reference with the push kind.
    // Why:  Who holds a push or a relink is written down before the claim exists, so a claim of either is judged by its
    //  holder and not by its lease alone.
    if *kind == WorkKind::Push || *kind == WorkKind::Relink {
        crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::announce_claimant(work_dir);
    }
    // A filling of a worktree leaves its record pending while a relink of that worktree can still run.
    if *kind == WorkKind::Prewarm && filling_waits_for_relink(id, work_dir) {
        return Ok(None);
    }
    let name: String = claim_file_name(id, new_generation()?.as_str(), now);
    let staged: PathBuf = state_directory(work_dir, RECOVERING).join(name.as_str());
    let claimed_path: PathBuf = state_directory(work_dir, CLAIMED).join(name.as_str());
    if create_private_directory_all(state_directory(work_dir, RECOVERING).as_path()).is_err()
        || std::fs::rename(pending_path.as_path(), staged.as_path()).is_err()
    {
        return Ok(None);
    }
    let stamped: std::io::Result<()> = stamp(staged.as_path());
    let published: std::io::Result<()> = match stamped {
        Ok(()) => std::fs::rename(staged.as_path(), claimed_path.as_path()),
        Err(error) => Err(error),
    };
    if let Err(error) = published {
        // A queue directory holds records and nothing else, so a name that is not a plain file is one no round can read: it
        // goes where nothing runs it, with a line naming it, rather than back into the queue it would block for ever.
        if error.kind() == std::io::ErrorKind::InvalidInput {
            let failed: PathBuf = state_directory(work_dir, FAILED);
            let moved: bool = create_private_directory_all(failed.as_path()).is_ok()
                && std::fs::rename(staged.as_path(), failed.join(id)).is_ok();
            log(format!(
                "the queued entry {id:?} is not a plain file (a named pipe, a device or a directory), so it was {}",
                if moved { "moved to failed" } else { "left in recovering because moving it failed" }
            )
            .as_str());
            return Ok(None);
        }
        log(
            format!("the claim of {id} could not be taken, so the item stays queued: {error}")
                .as_str(),
        );
        // The staged file is this instance's alone:
        // the age it had is put back before it is queued again,
        // whatever the stamp did.
        let opened: std::io::Result<std::fs::File> =
            crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file(staged.as_path());
        let restored: std::io::Result<()> = match opened {
            Ok(file) => file.set_modified(queued),
            Err(open_error) => Err(open_error),
        };
        let requeued: std::io::Result<()> = match restored {
            Ok(()) => std::fs::rename(staged.as_path(), pending_path.as_path()),
            Err(restore_error) => Err(restore_error),
        };
        if let Err(requeue_error) = requeued {
            log(format!("the staged claim of {id} could not be queued again; its lease will run out and recover it: {requeue_error}").as_str());
        }
        return Ok(None);
    }
    let text: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(claimed_path.as_path())
    {
        Ok(read) => read,
        Err(error) => return Err(format!("reading the claim of {id} failed: {error}")),
    };
    return match WorkItem::decode(text.as_str()) {
        // The record is the work the file name says;
        // a record of other work would be settled as done under this id.
        Ok(item) if item.matches_record_name(id) => Ok(Some(Claimed {
            id: id.to_owned(),
            name,
            item,
        })),
        _ => {
            // A record of a kind or a version this build does not know is a later release's, and it is queued again for
            // that release rather than settled in `failed`, where nothing reads it again.
            if left_for_a_later_release(claimed_path.as_path()) {
                log(format!("the claim of {id} is a record of a later release, so it is queued again for that release").as_str());
                let _ = std::fs::rename(
                    claimed_path.as_path(),
                    state_directory(work_dir, PENDING).join(id),
                );
                return Ok(None);
            }
            let _ = std::fs::rename(
                claimed_path.as_path(),
                state_directory(work_dir, FAILED).join(id),
            );
            Ok(None)
        }
    };
}

/// What:
///  Whether the record at `path` was written by a release later than this one.
/// Why:
///  The answer decides whether a consumer settles the record in `failed`,
///  where nothing reads it again,
///  or leaves it for the release that wrote it.
///  A file that cannot be read is no later release's record:
///  the consumer's own quarantine is what an unreadable file answers to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const later = (path) => recordOfALaterRelease(readFileSync(path, 'utf8'));
/// ```
fn left_for_a_later_release(path: &Path) -> bool {
    return match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path) {
        Ok(text) => record_of_a_later_release(text.as_str()),
        Err(_unreadable) => false,
    };
}

/// Moves the entry `id` of `pending` to `failed` and says why,
/// where nothing can be done about a failure of either.
fn quarantine_pending(
    work_dir: &Path,
    id: &str,
    reason: &str,
) {
    let failed: PathBuf = state_directory(work_dir, FAILED);
    let moved: bool = create_private_directory_all(failed.as_path()).is_ok()
        && std::fs::rename(state_directory(work_dir, PENDING).join(id), failed.join(id)).is_ok();
    log(format!(
        "the queued entry {id:?} {reason}, so it was {}",
        if moved {
            "moved to failed"
        } else {
            "left in pending because moving it failed"
        }
    )
    .as_str());
}
