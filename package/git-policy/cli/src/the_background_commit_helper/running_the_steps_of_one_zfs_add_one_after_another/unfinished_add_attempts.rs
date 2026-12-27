//! What:
//!  The commit service's one try to settle each unfinished ZFS add that has none standing,
//!  and the record of what came of it.
//! Why:
//!  A try that cannot succeed is not repeated until something changed,
//!  and it lets go when a person's removal asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = settleTheUnfinishedAddsNoCommandWaitsFor(commonDir, realGit);
//! ```

/// Import the settle of one add under its slot's claim.
/// What:
///  `settle_one` finishes or rolls back one add.
/// Why:
///  The service's try is the same settle a command inside the worktree makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleOne } from './unfinished_add_settling_one_slot';
/// ```
use super::unfinished_add_settling_one_slot::settle_one;
/// Import the sweep of cut-off add records that left nothing behind.
use super::sweeping_the_cut_off_adds_with_nothing_left::sweep_cut_off_adds_with_nothing_left;
use super::sweeping_the_cut_off_adds_with_nothing_left_pool::LivePoolLook;
/// Import one unfinished add and the scan for them.
/// What:
///  `Meeting` is one add a command meets,
///  and `meetings_for` lists them.
/// Why:
///  The notice and the try are about one such add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Meeting, meetingsFor } from './unfinished_add_recovery_slots';
/// ```
use super::unfinished_add_recovery_slots::{
    Meeting,
    meetings_for,
};
/// Import the question whether the add is still known to stay.
/// What:
///  `still_stays` compares a record of a try with the add as it is now.
/// Why:
///  The service and a command judge a remembered refusal the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stillStays } from './unfinished_add_notices';
/// ```
use super::unfinished_add_notices::{
    UNFINISHED_ADD_REFERENCE,
    still_stays,
};
/// Import the remembered path that kept a tree.
/// What:
///  `read_kept_path` reads it and `kept_path_still_differs` asks the clone about it.
/// Why:
///  The service notices a difference a person undid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptPath, keptPathStillDiffers } from './add_proof_kept_path';
/// ```
use super::add_proof_kept_path::{
    kept_path_still_differs,
    read_kept_path,
};
/// Import the names of files of the record folder.
/// What:
///  Each is a file name or the end of one.
/// Why:
///  Every name of the folder is made in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attemptName } from './add_capture_store';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    attempt_name,
    give_way_name,
};
/// Import the record of a try and what goes with it.
/// What:
///  The record,
///  the question whether a process runs,
///  the word a command leaves,
///  and the one text of what the add's records say.
/// Why:
///  They are what keeps a second try from being made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAttempt, writeAttempt } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    GAVE_WAY,
    SERVICE_STOPPED,
    a_process_runs,
    a_command_asks,
    read_attempt,
    the_try_let_go,
    watch_for_the_word,
    what_the_records_say,
    write_attempt,
};
/// Import the question whether the clone is mounted at its slot.
/// What:
///  `the_mount_at` reads the mount table.
/// Why:
///  Only a mounted clone can be asked about a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theMountAt } from './add_mount';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
/// Import the switches a test of the built program sets.
/// What:
///  `Stops` holds a named step until a test releases it.
/// Why:
///  A test holds a try open while a person's removal runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Stops } from './add_route_plan';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone.
/// Why:
///  Its nonce,
/// slot path and clone name are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the record folder's place.
/// What:
///  `home_folder` answers the folder of a repository's records.
/// Why:
///  Every record of a try stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homeFolder } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
/// Import where the set-aside clones' records live,
/// for this pass's own claim file.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::given_up_folder;
/// Import the private directory maker for that claim's folder.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the single owner of one pass.
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
};
/// Import the slot claim reader and its prefix.
use crate::converting_the_main_checkout::single_owner_claim::live_owner_of;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix;
/// Import the nudge writer and its compatibility gate.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
/// Import the borrowed file name type.
use std::ffi::OsStr;
/// Import borrowed and owned paths.
/// What:
///  `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///  Every record and every slot is a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The step word a test holds a try at,
/// before it reads anything of the clone.
const HOLD_A_TRY_STEP: &str = "unfinished-attempt";

/// The name of the pass claim shared by every service that tries unfinished adds of one repository.
const UNFINISHED_ADD_PASS_CLAIM: &str = "unfinished-add-pass.claim";

/// What:
///  Ask the clone's writer to nudge a sweep of the unfinished add at `clone`.
/// Why:
///  A cut-off add whose process is gone nudges a sweep without opening a pool device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nudgeUnfinishedAdd(clone: string): Result<void, string>;
/// ```
fn nudge_unfinished_add(clone: &str) -> Result<(), String> {
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => return Err(refusal.message()),
    };
    let writer: CloneIntentWriter = match CloneIntentWriter::open(&LiveGate, clone) {
        Ok(writer) => writer,
        Err(refusal) => return Err(refusal.message()),
    };
    return match writer.nudge(&nonce) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(refusal.message()),
    };
}

/// What:
///  Make the one try for each unfinished add of a repository that has none standing,
///  and answer the lines the service writes in its log.
///  A try runs on the thread that calls this,
///  which watches for a removal's word while it works.
/// Why:
///  The commit service calls this after its upkeep,
///  where no person waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleTheUnfinishedAddsNoCommandWaitsFor(commonDir: string, realGit: string): string[];
/// ```
pub(crate) fn settle_the_unfinished_adds_no_command_waits_for(
    common_dir: &Path,
    real_git: &Path,
) -> Vec<String> {
    let mut nudge = nudge_unfinished_add;
    return settle_the_unfinished_adds_with_nudge(common_dir, real_git, &mut nudge);
}

/// What:
///  The service's unfinished-add pass with the sweep nudge handed in.
/// Why:
///  A unit control shows that a cut-off add whose process is gone nudges a sweep without opening a pool device.
pub(crate) fn settle_the_unfinished_adds_with_nudge(
    common_dir: &Path,
    real_git: &Path,
    nudge: &mut dyn FnMut(&str) -> Result<(), String>,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // Cut-off add records with no clone, snapshot, registration, mount or folder go without a pass claim.
    let pool: LivePoolLook = LivePoolLook::open();
    lines.extend(sweep_cut_off_adds_with_nothing_left(common_dir, &pool));
    // `std::slice::from_ref` views one value as a list of one.
    let meetings = match meetings_for(
        std::slice::from_ref(&common_dir.to_path_buf()),
        &[],
        &mut Vec::new(),
    ) {
        Ok(found) => found,
        Err(reason) => {
            lines.push(format!("unfinished adds cannot be listed ({reason})"));
            return lines;
        }
    };
    if meetings.is_empty() {
        return lines;
    }
    if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
        return lines;
    }
    let pass_folder: PathBuf = given_up_folder(common_dir);
    if let Err(error) = create_private_directory_all(pass_folder.as_path()) {
        lines.push(format!(
            "unfinished adds cannot be tried because their pass folder cannot be made ({error})"
        ));
        return lines;
    }
    let mut claim: OwnerClaim =
        match take_claim(pass_folder.as_path(), OsStr::new(UNFINISHED_ADD_PASS_CLAIM)) {
            Ok(ClaimOutcome::Held(claim)) => claim,
            Ok(ClaimOutcome::Busy(owner)) => {
                lines.push(format!(
                    "process {} is trying the unfinished adds, so this pass does not",
                    owner.pid
                ));
                return lines;
            }
            Err(error) => {
                lines.push(format!("the unfinished adds were not tried ({error:?})"));
                return lines;
            }
        };
    // What: `for (a, b, c) in &list` walks borrowed triples.
    // Why:  Each unfinished add is judged by its own record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [common, slot, record] of meetings) { ... }
    // ```
    for (common, slot, record) in &meetings {
        if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
            break;
        }
        let meeting: Meeting<'_> = Meeting {
            common_dir: common.as_path(),
            slot: slot.as_str(),
            record,
        };
        try_one(&meeting, real_git, nudge, &mut lines);
    }
    if let Err(error) = claim.release() {
        lines.push(format!(
            "the claim on the unfinished adds could not be released ({error:?})"
        ));
    }
    return lines;
}

/// Queue one upkeep record so the service looks at this unfinished add again after a live slot claim ends.
fn queue_the_try_again(
    common_dir: &Path,
    slot: &str,
) -> Result<(), String> {
    let created: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice();
    let named: String = format!("{slot}\0{created}");
    let item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem {
            kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Maintenance,
            repository: common_dir.parent().unwrap_or(common_dir).to_path_buf(),
            git_dir: common_dir.to_path_buf(),
            branch_ref: String::from(UNFINISHED_ADD_REFERENCE),
            oid: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(
                crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(named.as_bytes()).as_slice(),
            ),
            parent: String::new(),
            created,
            tries: 0,
            transport: false,
        };
    return match crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(common_dir).as_path(),
        &item,
    ) {
        Ok(_enqueued) => Ok(()),
        Err(reason) => Err(reason),
    };
}

/// What:
///  One try,
///  unless one runs,
///  the add is known to stay,
///  a command holds the slot,
///  or a command asks.
/// Why:
///  A try that cannot succeed is not repeated until something changed,
///  and no try starts while an add or a removal holds the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryOne(meeting, realGit, lines): void;
/// ```
fn try_one(
    meeting: &Meeting<'_>,
    real_git: &Path,
    nudge: &mut dyn FnMut(&str) -> Result<(), String>,
    lines: &mut Vec<String>,
) {
    if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
        return;
    }
    let slot: &str = meeting.slot;
    let home: PathBuf = home_folder(meeting.common_dir);
    let nonce: &str = meeting.record.nonce.as_str();
    if a_command_asks(home.join(give_way_name(slot)).as_path()) {
        return;
    }
    // A live command that holds the slot is already working on it.
    // The try is queued again so the work queue brings it back after that command ends,
    // instead of sleeping on this look's thread.
    if matches!(
        live_owner_of(home.as_path(), claim_prefix(slot).as_os_str()),
        Ok(Some(_))
    ) {
        if let Err(error) = queue_the_try_again(meeting.common_dir, slot) {
            lines.push(format!(
                "`{slot}`: the try cannot be queued again ({error})"
            ));
        }
        return;
    }
    if let Some(attempt) = read_attempt(home.as_path(), slot, Some(nonce)) {
        if attempt.state == AttemptState::Running && a_process_runs(attempt.pid) {
            return;
        }
        if attempt.state == AttemptState::Stays
            && still_stays(home.as_path(), slot, meeting.record, &attempt)
            && !the_kept_difference_is_gone(home.as_path(), slot, meeting.record)
        {
            return;
        }
    }
    let _nudged: Result<(), String> = nudge(meeting.record.clone_dataset.as_str());
    let mut attempt: Attempt = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    // The record stands before the claim is taken, so a command that meets the claim can tell it is a try's.
    if let Err(error) = write_attempt(home.as_path(), slot, nonce, &attempt) {
        lines.push(format!("`{slot}`: the try cannot be recorded ({error})"));
        return;
    }
    watch_for_the_word(Some((home.as_path(), slot)));
    let settled: Result<Option<String>, String> = hold_and_settle(meeting, real_git);
    let let_go: bool = the_try_let_go();
    watch_for_the_word(None);
    if a_try_that_let_go_is_forgotten(home.as_path(), slot, let_go, lines) {
        return;
    }
    // What: `match` takes each of the three ends.
    // Why:  Only a refusal is remembered as one;
    //  a try that gave way to a command or stopped with its service is forgotten instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (settled.error === GAVE_WAY || settled.error === SERVICE_STOPPED) forget(); else if (settled.line) done(); else if (settled.error) stays(); else forget();
    // ```
    match settled {
        Ok(Some(line)) => {
            lines.push(String::from(line.trim_end()));
            attempt.state = AttemptState::Done;
            attempt.said = line;
        }
        // Another command holds the slot, or the add moved on: the next command asks again.
        Ok(None) => {
            forget(home.as_path(), slot, lines);
            return;
        }
        Err(reason) => {
            if reason == GAVE_WAY || reason == SERVICE_STOPPED {
                forget(home.as_path(), slot, lines);
                return;
            }
            lines.push(format!("`{slot}`: {reason}"));
            attempt.state = AttemptState::Stays;
            attempt.seen = what_the_records_say(home.as_path(), slot, meeting.record);
            attempt.said = reason;
        }
    }
    if let Err(error) = write_attempt(home.as_path(), slot, nonce, &attempt) {
        lines.push(format!(
            "`{slot}`: what the try came to cannot be recorded ({error})"
        ));
    }
}

/// What:
///  Whether the one path that kept a mounted tree no longer differs.
///  Only the service asks:
///  the question reads a folder of the clone.
/// Why:
///  A person who undid the difference gets a new try after the next commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theKeptDifferenceIsGone(home: string, slot: string, record: BindingRecord): boolean;
/// ```
fn the_kept_difference_is_gone(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> bool {
    // What: `let .. else` returns at once where there is no such record or path.
    // Why:  A refusal without a remembered path waits for another change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = readKeptPath(home, slot, record.nonce); if (!kept || !path) return false;
    // ```
    let Some(kept) = read_kept_path(home, slot, &record.nonce) else {
        return false;
    };
    let Some(slot_path) = record.slot_path() else {
        return false;
    };
    // An unmounted clone's folder is empty and says nothing about the path.
    if !matches!(
        the_mount_at(slot_path.as_path(), record.clone_dataset.as_str()),
        Ok(Some(_))
    ) {
        return false;
    }
    return matches!(
        kept_path_still_differs(slot_path.as_path(), &kept),
        Ok(false)
    );
}

/// Wait where a test holds a try,
/// then settle.
fn hold_and_settle(
    meeting: &Meeting<'_>,
    real_git: &Path,
) -> Result<Option<String>, String> {
    // `?` returns a refusal of the switches or of the hold at once.
    let stops: Stops = Stops::from_environment()?;
    stops.hold(HOLD_A_TRY_STEP)?;
    return settle_one(meeting, None, None, None, real_git, &[]);
}

/// What:
///  Forget the record of a try that let go and answer whether it should stop.
/// Why:
///  A try that was asked to let go is forgotten wherever the word reached it,
///  rather than remembered as a failed try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aTryThatLetGoIsForgotten(home, slot, letGo, lines): boolean {
///   if (!letGo) return false;
///   forget(home, slot, lines);
///   return true;
/// }
/// ```
pub(super) fn a_try_that_let_go_is_forgotten(
    home: &Path,
    slot: &str,
    let_go: bool,
    lines: &mut Vec<String>,
) -> bool {
    if let_go {
        forget(home, slot, lines);
        return true;
    }
    return false;
}

/// Remove the record of a try that came to nothing.
fn forget(
    home: &Path,
    slot: &str,
    lines: &mut Vec<String>,
) {
    if let Err(error) = std::fs::remove_file(home.join(attempt_name(slot)))
        && error.kind() != std::io::ErrorKind::NotFound
    {
        lines.push(format!(
            "`{slot}`: the record of the try cannot be removed ({error})"
        ));
    }
}
