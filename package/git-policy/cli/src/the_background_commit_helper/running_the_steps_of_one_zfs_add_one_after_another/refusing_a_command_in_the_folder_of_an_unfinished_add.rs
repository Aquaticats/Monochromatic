//! What:
//!  Whether a command typed in the folder of an add that has not filled its worktree may run there,
//!  and the one line it ends with when it may not.
//! Why:
//!  Until the add has ended,
//!  the folder holds no worktree Git can use:
//!  the clone's copied Git administration stands there as `.git`,
//!  or a registration without an index,
//!  where Git lists every file as deleted,
//!  or nothing,
//!  where Git acts on the main checkout (issue 7300).
//!  Everything asked here is on disk already:
//!  the add's record names its phase,
//!  and the slot's claim names the process still at work.
//!  A record at phase `filled` asks whether its clone is mounted:
//!  one look at the mount lets a mounted clone run as usual,
//!  while an unmounted one asks for the mount back or refuses in one line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = standingOfASlot({ commonDir, slot, record, slotPath });
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    BusyOwner,
    live_owner_of,
};
/// Import the reader of one claim file.
/// What:
///  `read_record` answers what a claim file holds.
/// Why:
///  Only the file says which container's process numbers it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRecord } from '../single-owner-claim-files';
/// ```
use crate::converting_the_main_checkout::single_owner_claim_files::read_record;
/// Import how a claim's owner is judged.
/// What:
///  `owner_evidence` answers one of the listed cases of `OwnerEvidence`,
///  and `Observed` is the case of a process seen running here.
/// Why:
///  A process number from another container says nothing about the processes above this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OwnerEvidence, ownerEvidence } from '../single-owner-claim-liveness';
/// ```
use crate::converting_the_main_checkout::single_owner_claim_liveness::{
    OwnerEvidence,
    owner_evidence,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_and_pointer_readings::read_the_slot_pointer;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::reading_a_bounded_file::Reading;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::stamp_of_a_file_time;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::directory_named_by;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::started_as_git_the_process_chain::parent_of;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options;
/// Import the one reading of a repository's records and the comparison of two spellings of a slot.
/// What:
///  `meetings_for` answers the unfinished adds and keeps the records of the slots a command stands in,
///  and `names_the_same_slot` answers whether two paths name one folder.
/// Why:
///  The records are read once for the settling and for this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { meetingsFor, namesTheSameSlot } from './unfinished_add_recovery_slots';
/// ```
use super::unfinished_add_recovery_slots::{
    a_typed_add_or_removal_names_this_slot,
    meetings_for,
};
/// Import the rule for a filled clone whose mount is gone.
/// What:
///  `standing_at_an_unmounted_clone` asks for the mount back before Git runs in the bare folder.
/// Why:
///  A finished clone that is unmounted leaves the underlay folder where Git would read and write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveTheUnmountedClone, standingAtAnUnmountedClone } from './refusing-a-command-above-an-unmounted-clone';
/// ```
use super::refusing_a_command_above_an_unmounted_clone::{
    LiveTheUnmountedClone,
    standing_at_an_unmounted_clone,
};
/// Import the shared question whether a live claim owner is the commit service's try.
/// What:
///  `the_live_owner_is_a_try_to_settle` answers whether the attempt record names `owner` as its running try.
/// Why:
///  A live claim whose owner is the service's try is a cut-off add being settled,
/// not an add being made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theLiveOwnerIsATryToSettle } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::the_live_owner_is_a_try_to_settle;
/// Import the command that removes an add which stays.
/// What:
///  `the_command_that_removes` writes the removal a person can run meanwhile.
/// Why:
///  The line of a settlement in progress and `doctor` name the same removal command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theCommandThatRemoves } from './unfinished_add_doctor_report';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_doctor_report::the_command_that_removes;
/// Import the two path types.
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` is its owned sibling.
/// Why:
///  Slot folders are read through the first and kept in lists through the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How many processes above this one are asked whether one of them holds the slot's claim.
/// Why:
///  A process table that answered a loop would otherwise be walked for ever.
///  An add's children stand a few processes under it
///  (Git,
///  a shell,
///  a filter),
///  far inside this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_PROCESSES_ABOVE = 64;
/// ```
const MOST_PROCESSES_ABOVE: u32 = 64;

/// What:
///  What a command in one slot's folder is told.
///       An `enum` is one of the listed cases;
///       `Refused(String)` carries the line with it.
/// Why:
///  "Run it" has two meanings here:
///  an ordinary command goes on to the settling of unfinished adds,
///  and a command the add itself started must not meet it,
///  because the add holds the claim the settling asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Standing = { kind: 'usual' } | { kind: 'the-adds-own' } | { kind: 'refused'; line: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(super) enum Standing {
    /// Nothing here keeps the command out;
    /// it goes on as it would anywhere.
    Usual,
    /// The running add,
    /// or a program it started,
    /// typed this command.
    TheAddsOwn,
    /// The command does not run,
    /// and this line says why and what to do.
    Refused(String),
}

/// What:
///  Whether one of the processes above this one has the given number.
///       `for _step in 0..N` repeats at most N times;
///       `let ... else` leaves at once when the value is absent.
/// Why:
///  A Git hook or filter the add starts reaches this program through `PATH`,
///  with the add's process somewhere above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let pid = process.pid, step = 0; step < MOST; step++) { pid = parentOf(pid); if (pid === holder) return true; }
/// ```
fn runs_under(holder: i64) -> bool {
    let mut process: u32 = std::process::id();
    for _step in 0..MOST_PROCESSES_ABOVE {
        let Some(parent) = parent_of(process) else {
            return false;
        };
        // `i64::from` widens the unsigned number to the claim's signed one.
        if i64::from(parent) == holder {
            return true;
        }
        // Process 1 has no parent worth asking, and no add is process 1's ancestor.
        if parent <= 1 {
            return false;
        }
        process = parent;
    }
    return false;
}

/// What:
///  Whether the claim's owner is a process seen running in this command's own container.
///       `let Ok(Some(record)) = ... else` leaves when the file answers no record;
///       `matches!` answers whether a value is of one case.
/// Why:
///  A claim written in another container holds that container's process number,
///  which a process here may have too,
///  and taking that process for the add would let a command run on the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const local = ownerEvidence(readRecord(claim), claim).kind === 'observed';
/// ```
fn is_seen_running_here(claim: &Path) -> bool {
    let Ok(Some(record)) = read_record(claim) else {
        return false;
    };
    return matches!(owner_evidence(&record, claim), OwnerEvidence::Observed(_));
}

/// What:
///  Whether the slot holds a worktree Git can use:
///  a `.git` file naming a registration that has its index.
/// Why:
///  A record can outlive its add,
///  for example when the worktree was later made by another route.
///  Git's checkout writes the index last,
///  so a registration without one holds no finished checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const registration = directoryNamedBy(slot, readFile(`${slot}/.git`)); return exists(`${registration}/index`);
/// ```
fn holds_a_usable_worktree(slot: &Path) -> bool {
    // The reader that cannot wait: a named pipe at `.git` is refused rather than opened.
    let Reading::Bytes(bytes) = read_the_slot_pointer(slot) else {
        return false;
    };
    // `&bytes` lends the bytes to the reader of Git's `gitdir:` line.
    let Some(registration) = directory_named_by(slot, &bytes) else {
        return false;
    };
    return registration.join("index").is_file();
}

/// What:
///  The line for an add a running process still holds.
/// Why:
///  A person or an agent waiting for the folder needs to know that it will be ready,
///  who is making it,
///  since when,
///  and which answer means ready:
///  `git rev-parse HEAD` answering does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `the worktree ${slot} is still being made by process ${pid} since ${since} ...`;
/// ```
fn still_being_made(
    slot: &Path,
    owner: &BusyOwner,
) -> String {
    // The claim file is written when its owner takes the slot, so its time is since when.
    // `if let ... && let ...` runs the first branch only when the file answered, its time could be read and that time
    //  can be written as a date.
    let since: String = if let Ok(facts) = std::fs::metadata(&owner.path)
        && let Ok(written) = facts.modified()
        && let Some(stamp) = stamp_of_a_file_time(written)
    {
        format!(" since {stamp}")
    } else {
        String::new()
    };
    return format!(
        "the worktree {} is still being made: process {} has held its `git worktree add`{since}, and until that ends \
         Git here would act on a copy or on an unfilled folder, so this command did not run. The worktree is ready when \
         `git worktree add` has ended with 0",
        slot.display(),
        owner.pid
    );
}

/// What:
///  The line for a cut-off add whose slot the commit service holds to settle.
/// Why:
///  The person meets a claim they did not start an add with,
///  and must know the add was cut off,
///  that the service is settling it,
///  and what they can do meanwhile:
///  wait,
///  run the same add again,
///  or remove the slot,
///  which makes the try let go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `the worktree ${slot} was left by a cut-off add; the commit service holds its claim ...`;
/// ```
fn the_service_settles_it(
    common_dir: &Path,
    slot_path: &Path,
    owner: &BusyOwner,
) -> String {
    let removal: String = the_command_that_removes(common_dir, slot_path);
    let checkout: &Path = common_dir.parent().unwrap_or(common_dir);
    return format!(
        "the worktree {} was left by a cut-off `git worktree add`, and the commit service (process {}) holds its claim \
         to settle it, so this command did not run there. Meanwhile, wait for the commit service to settle it, type the \
         same `git worktree add` again from {}, or remove the slot with `{removal}`; either command makes the try let go \
         at its next level of folders or group of objects, and takes the slot",
        slot_path.display(),
        owner.pid,
        checkout.display()
    );
}

/// What:
///  The line for a folder an ended add left unfilled.
/// Why:
///  Nothing will fill it unless somebody asks,
///  so the line names both commands,
///  and where to type them:
///  here they would not run.
///  Either command says for itself what else it needs,
///  for example when a clone still stands.
///  A settling add is finished only by the add again,
///  because its removal without a force is refused while its clone stands,
///  and before Git registered the worktree there is nothing for `git worktree remove` to remove,
///  so both cases name the add alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = registered ? finishOrRemove(slot, main) : finish(slot, main);
/// ```
fn left_unfilled(
    slot: &Path,
    main: &Path,
    registered: bool,
) -> String {
    // `.as_os_str().as_encoded_bytes()` lends the path's raw bytes to the builder, which quotes them for a shell and
    //  puts `--` before them.
    let operand: String = operand_after_the_end_of_options(slot.as_os_str().as_encoded_bytes());
    let removal: String = if registered {
        format!(", or `git worktree remove {operand}` to remove it")
    } else {
        String::new()
    };
    return format!(
        "the folder {} is left from a `git worktree add` that did not finish and holds no worktree Git can use, so this \
         command did not run there. From {}, run the same `git worktree add` again to finish it{removal}",
        slot.display(),
        main.display()
    );
}

/// What:
///  What a command in this slot's folder is told,
///  from the slot's record and claim.
///       `&BindingRecord` lends the record the caller has already read.
/// Why:
///  The decision by case:
///  a filled worktree and a `git worktree list` go on as usual;
///  one whose clone may stand with nobody at work (the settling's to finish or roll back) goes on as usual;
///  a command the add or the commit service started passes;
///  an add another process holds,
///  the commit service settling a cut-off add,
///  and an unfilled folder nothing will settle,
///  are refused,
///  and each says its own state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standingOfASlot(commonDir: string, slot: string, record: BindingRecord, slotPath: string): Standing;
/// ```
pub(super) fn standing_of_a_slot(
    common_dir: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    a_worktree_list: bool,
    process_start: Option<&Path>,
) -> Standing {
    // A worktree listing is read-only about worktrees, and no refusal may stop it.
    if a_worktree_list {
        return Standing::Usual;
    }
    // A finished clone whose mount is gone asks for the mount back before Git sees the bare folder.
    if record.phase == Phase::Filled {
        return standing_at_an_unmounted_clone(
            common_dir,
            slot,
            record,
            slot_path,
            process_start,
            &LiveTheUnmountedClone,
        );
    }
    // `claim_prefix(slot).as_os_str()` lends the claim's file-name start.
    let holder: Option<BusyOwner> = match live_owner_of(
        home_folder(common_dir).as_path(),
        claim_prefix(slot).as_os_str(),
    ) {
        Ok(found) => found,
        Err(error) => {
            return Standing::Refused(format!(
                "whether the `git worktree add` of {} is still at work cannot be decided ({error:?}), and its folder \
                 may hold no worktree Git can use, so this command did not run there",
                slot_path.display()
            ));
        }
    };
    // `if let Some(owner)` runs only while a process holds the claim.
    if let Some(owner) = holder {
        // The second question reads the claim again, and only the add's own commands reach it.
        if runs_under(owner.pid) && is_seen_running_here(owner.path.as_path()) {
            return Standing::TheAddsOwn;
        }
        let home: PathBuf = home_folder(common_dir);
        if the_live_owner_is_a_try_to_settle(
            home.as_path(),
            slot,
            owner.pid,
            Some(record.nonce.as_str()),
        ) {
            return Standing::Refused(the_service_settles_it(common_dir, slot_path, &owner));
        }
        return Standing::Refused(still_being_made(slot_path, &owner));
    }
    // A clone may stand from here on, and the settling that follows finishes or rolls back such an add.
    if matches!(
        record.phase,
        Phase::Snapshotted | Phase::Cloned | Phase::Mounted
    ) {
        return Standing::Usual;
    }
    if holds_a_usable_worktree(slot_path) {
        return Standing::Usual;
    }
    // The main checkout is the folder that holds the common Git directory.
    let main: &Path = common_dir.parent().unwrap_or(common_dir);
    return Standing::Refused(left_unfilled(
        slot_path,
        main,
        record.phase == Phase::Registered,
    ));
}

/// What:
///  What the reading of one repository's records answers a command.
///       An `enum` is one of the listed cases,
///  each carrying its own value in the brackets.
/// Why:
///  A record folder that cannot be read is a notice and the command goes on,
///  and a refusal ends the command,
///  so the two stay apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scan = { meets: Meeting[] } | { unreadable: string } | { refused: string };
/// ```
pub(super) enum Scan {
    /// The unfinished adds the settling meets:
    /// the common Git directory,
    /// the slot's name and its record.
    Meets(Vec<(PathBuf, String, BindingRecord)>),
    /// Why the records could not be read.
    Unreadable(String),
    /// The line the command ends with.
    Refused(String),
}

/// What:
///  Read one repository's records once,
///  and judge the slots among them that the command stands in.
///       `&[(PathBuf, PathBuf)]` lends pairs of a checkout and a slot folder inside it;
///       `[Option<&Path>; 2]` is exactly two paths that may each be absent;
///       `&mut Vec<PathBuf>` lends a list this function adds to;
///       `a_worktree_list` is true when the command is `git worktree list`.
/// Why:
///  The settling needs the records anyway,
///  so judging the folder costs no second reading of them.
///  A slot an add or a removal names is that route's to answer.
///  A slot whose running add typed the command goes into `own`,
///  and the settling leaves it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanAndJudge(commonDir: string, stoodIn: [string, string][], routed: (string | undefined)[], own: string[]): Scan;
/// ```
pub(super) fn scan_and_judge_the_folder(
    common_dir: &Path,
    targeted: &[(PathBuf, PathBuf)],
    routed: [Option<&Path>; 2],
    own: &mut Vec<PathBuf>,
    a_worktree_list: bool,
    process_start: Option<&Path>,
) -> Scan {
    // The records of the slots the command stands in, picked out while every record is read.
    let mut stood_in: Vec<(PathBuf, String, BindingRecord)> = Vec::new();
    // `&mut stood_in` lends the list so the reading may add to it.
    let meetings = match meetings_for(&[common_dir.to_path_buf()], targeted, &mut stood_in) {
        Ok(records) => records,
        Err(reason) => return Scan::Unreadable(reason),
    };
    for (selected, slot, record) in &stood_in {
        if a_typed_add_or_removal_names_this_slot(record, routed) {
            continue;
        }
        match standing_of_a_slot(
            common_dir,
            slot,
            record,
            selected,
            a_worktree_list,
            process_start,
        ) {
            Standing::Usual => {}
            Standing::TheAddsOwn => own.push(selected.to_path_buf()),
            Standing::Refused(line) => return Scan::Refused(line),
        }
    }
    return Scan::Meets(meetings);
}

/// What:
///  Whether the running add that typed this command is at work on the slot of this name.
/// Why:
///  That add holds the slot's claim,
///  which the settling would ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theAdds = own.some((selected) => basename(selected) === slot);
/// ```
pub(super) fn is_the_adds_own(
    own: &[PathBuf],
    slot: &str,
) -> bool {
    for selected in own {
        if selected.file_name() == Some(std::ffi::OsStr::new(slot)) {
            return true;
        }
    }
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "refusing_a_command_in_the_folder_of_an_unfinished_add_tests.rs"]
mod tests;
