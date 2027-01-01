//! What:
//!  Looking through the clones an add gave up,
//!  one at a time and slowly:
//!  a clone nobody wrote into is removed with its origin snapshot,
//!  and a clone that holds something else is kept and named to the person once.
//! Why:
//!  An add the frozen proof refused sets its clone aside and goes on (issue 7310),
//!  so the look at every entry the person waited for happens here,
//!  with nobody waiting.
//!  What somebody wrote into the clone is kept and named as before;
//!  only who looks,
//!  and when,
//!  changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const clone of givenUpClones(commonDir)) lookThroughOne(commonDir, clone, pool);
//! ```

/// Import the pool side of a settle.
/// What:
///     `SettlingClonePool` is the set of questions and destroys a settle makes of the pool,
///     and `TheSettleProofRequest` what its proof is handed.
/// Why:
///     A control answers them without a device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SettlingClonePool, type TheSettleProofRequest } from './settling-clone-pool';
/// ```
use super::settling_clone_pool::{
    SettlingClonePool,
    TheSettleProofRequest,
};
/// Import the single owner of one pass.
/// What:
///     `take_claim` makes a claim file only one live process holds,
///     and `ClaimOutcome` says whether this one got it.
/// Why:
///     Two passes looking at once would ask twice as much of the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeClaim } from './single-owner-claim';
/// ```
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
};
/// Import the lowering of this thread's disk priority.
/// What:
///     `LoweredIoPriority` puts the thread,
///     and the threads it starts meanwhile,
///     behind everybody else at the disk until the value is dropped.
/// Why:
///     Nobody waits for this look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart: Node cannot lower one thread's disk priority.
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::idle_io_priority::LoweredIoPriority;
/// Import the name of the record of a path that differs.
/// What:
///     `kept_path_name` answers `<name>.kept-tree`.
/// Why:
///     The proof writes it only when it found a difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keptPathName } from './add_capture_store';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::kept_path_name;
/// Import the way a try remembers what it came to.
/// What:
///     `Attempt` is who tried and what came of it.
/// Why:
///     A look notes while it runs and what it came to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Attempt, AttemptState } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    GIVEN_UP_CLONE_LOOK_LIMIT,
};
/// Import the note's own questions and writers.
/// What:
///     `settle_a_stale_running_note` ends a note whose process is gone,
///     `note_an_ended_look` notes a look that stopped with reason,
///     `tries_so_far` and `it_was_looked_at_enough` count failed comparisons,
///     `it_was_kept_already` skips a kept clone,
///     `note_the_look` writes the note and `keep_and_name` keeps and names a clone.
/// Why:
///     The rules about a note stand in one sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noteTheLook, keepAndName, settleAStaleRunningNote } from './settling_given_up_clones_notes';
/// ```
use super::settling_given_up_clones_notes::{
    it_was_kept_already,
    it_was_looked_at_enough,
    keep_and_name,
    note_an_ended_look,
    note_the_look,
    settle_a_stale_running_note,
    tries_so_far,
};
/// Import the add's binding record.
/// What:
///     `BindingRecord` is what the add wrote down about its clone.
/// Why:
///     The dataset,
///     its identity and the worktree come from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the clones an add gave up.
/// What:
///     `given_up_clones` lists them,
///     and `given_up_folder` is where their folders stand.
/// Why:
///     They are what a pass looks through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { givenUpClones, givenUpFolder, type GivenUpClone } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
    GivenUpClone,
    given_up_clones,
    given_up_folder,
};
/// Import the reading of one slot's binding.
/// What:
///     `read_binding` reads `<slot>.binding`.
/// Why:
///     A slot that still names a clone has not let go of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBinding } from './record_publication';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
/// Import where the slots' records are.
/// What:
///     `home_folder` answers the record folder of a repository.
/// Why:
///     The slots' own bindings stand there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homeFolder } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
/// Import the tree digest an older release's settle recorded.
/// What:
///     `read_settle_marker` reads `<name>.settle`.
/// Why:
///     The proof of an older release's clone compares with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSettleMarker } from './add_proof_retry';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_retry::read_settle_marker;
/// Import the operating system's own string and the path type.
/// What:
///     `OsStr` is borrowed text that need not be UTF-8,
///     and `Path` a borrowed path.
/// Why:
///     The claim's name is handed as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsStr;
use std::path::Path;
/// Import the stop notice of the service's work.
/// What:
///     `is_stopping` tells a look between two clones that the service was told to stop.
/// Why:
///     A stopped look ends cleanly and its clones keep their records for the next service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isStopping } from './stop-of-the-service-noticed-by-its-children';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping;

/// The name of the claim one pass of a repository holds.
const PASS_CLAIM: &str = "pass.claim";

/// What:
///     Look through every clone the adds of one repository gave up,
///     one after another,
///     and answer the lines the service logs.
///     `&dyn SettlingClonePool` lends a value of any type that answers the pool's questions,
///     like an interface parameter in TypeScript.
/// Why:
///     One clone at a time and at the lowest disk priority,
///     because nobody waits for this and everybody else's work goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settleTheGivenUpClones(commonDir: string, pool: SettlingClonePool): Promise<string[]>
/// ```
pub(crate) fn settle_the_given_up_clones(
    common_dir: &Path,
    pool: &dyn SettlingClonePool,
) -> Vec<String> {
    // `Vec<GivenUpClone>` is a growable array.
    let clones: Vec<GivenUpClone> = given_up_clones(common_dir);
    if clones.is_empty() {
        return Vec::new();
    }
    let folder: std::path::PathBuf = given_up_folder(common_dir);
    // `match` takes the claim's three answers apart; `OsStr::new` lends the name as the system's string.
    let mut claim: OwnerClaim = match take_claim(folder.as_path(), OsStr::new(PASS_CLAIM)) {
        Ok(ClaimOutcome::Held(claim)) => claim,
        Ok(ClaimOutcome::Busy(owner)) => {
            // `vec!` makes an array of the one line.
            return vec![format!(
                "process {} is looking through the set-aside clones, so this pass does not",
                owner.pid
            )];
        }
        Err(error) => {
            return vec![format!(
                "the set-aside clones were not looked through ({error:?})"
            )];
        }
    };
    // Held until the function returns, when dropping it puts the priority back.
    let _quiet: LoweredIoPriority = LoweredIoPriority::lower();
    let mut lines: Vec<String> = Vec::new();
    for clone in clones {
        if is_stopping() {
            lines.push(String::from(
                "the look through the set-aside clones stopped because the service is stopping",
            ));
            break;
        }
        // `if let Some(line)` takes the line when there is one.
        if let Some(line) = look_through_one(common_dir, &clone, pool) {
            lines.push(line);
        }
    }
    if let Err(error) = claim.release() {
        lines.push(format!(
            "the claim on the set-aside clones could not be released ({error:?})"
        ));
    }
    return lines;
}

/// What:
///     Whether the slot the clone was made for still names it.
///     `is_some_and` answers whether a value is there and passes the arrow function.
/// Why:
///     The add writes the clone's records for this pass before its own binding lets go,
///     and a kill in between leaves the clone to the next add at the slot.
///     A binding that cannot be read keeps the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSlotStillNamesIt(commonDir, record): boolean
/// ```
fn a_slot_still_names_it(
    common_dir: &Path,
    record: &BindingRecord,
) -> bool {
    let Some(slot) = record.slot_name() else {
        return false;
    };
    return match read_binding(home_folder(common_dir).as_path(), slot.as_str()) {
        Ok(now) => now.clone_guid == record.clone_guid,
        Err(RecordRefusalAtTheFile::Missing) => false,
        Err(_unreadable) => true,
    };
}

/// What:
///     Take one given-up clone as far as it goes,
///     and answer the line about it,
///     or nothing when there is nothing new to say.
///     `Option<String>` is a line or nothing.
/// Why:
///     Each clone ends on its own:
///     removed,
///     kept and named,
///     or left for the next pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookThroughOne(commonDir, clone, pool): string | undefined
/// ```
fn look_through_one(
    common_dir: &Path,
    clone: &GivenUpClone,
    pool: &dyn SettlingClonePool,
) -> Option<String> {
    settle_a_stale_running_note(clone);
    if is_stopping() {
        return None;
    }
    let record: &BindingRecord = &clone.record;
    if a_slot_still_names_it(common_dir, record) {
        return None;
    }
    let Some(guid) = record.clone_guid else {
        return Some(format!(
            "{} names no clone GUID, so it is left as it is",
            clone.folder.display()
        ));
    };
    let live = match pool.clone_at_name(record.clone_dataset.as_str()) {
        Ok(found) => found,
        Err(said) => {
            return Some(format!(
                "the set-aside clone `{}` could not be read ({said})",
                record.clone_dataset
            ));
        }
    };
    // A person who destroyed the clone,
    // or a pass that was stopped after destroying it,
    // leaves its snapshot and records.
    let Some(found) = live else {
        return Some(end_the_given_up_clone(clone, pool, "which is gone"));
    };
    if found.guid != guid {
        return Some(end_the_given_up_clone(
            clone,
            pool,
            "whose name another dataset has now",
        ));
    }
    if Some(found.createtxg) != record.clone_createtxg || found.origin != record.origin_snapshot {
        return Some(keep_and_name(
            clone,
            "the dataset answers another creation or origin than the add recorded",
        ));
    }
    if it_was_kept_already(clone) {
        return None;
    }
    // A copy whose comparison could not be made a few times is left for doctor rather than read on every pass.
    if it_was_looked_at_enough(clone) {
        return None;
    }
    let line: String = prove_and_end(common_dir, clone, pool);
    if line.is_empty() {
        return None;
    }
    return Some(line);
}

/// What:
///     Prove that the clone holds only what its origin snapshot held,
///     destroy it when it does,
///     and keep and name it when it does not.
/// Why:
///     This is the look at every entry the add no longer makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proveAndEnd(commonDir, clone, pool): string
/// ```
fn prove_and_end(
    common_dir: &Path,
    clone: &GivenUpClone,
    pool: &dyn SettlingClonePool,
) -> String {
    let record: &BindingRecord = &clone.record;
    // The failed looks already spent, so the next failure carries one more.
    let tried: u32 = tries_so_far(clone);
    let mut attempt: Attempt = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
        tries: tried,
    };
    // The note only shows who is looking: the claim already keeps others out.
    note_the_look(clone, &attempt);
    // `ok` turns a refusal into nothing, `flatten` joins the two layers of "nothing", and `and_then` takes the
    // digest out of a marker that holds one.
    let baseline: Option<String> =
        read_settle_marker(clone.folder.as_path(), clone.key.as_str(), &record.nonce)
            .ok()
            .flatten()
            .and_then(|marker| return marker.tree);
    let request: TheSettleProofRequest<'_> = TheSettleProofRequest {
        common_dir,
        home: clone.folder.as_path(),
        slot: clone.key.as_str(),
        record,
        // `as_deref` lends the text inside the option.
        baseline: baseline.as_deref(),
    };
    if let Err(said) = pool.prove_the_clone_holds_only_the_adds_changes(request) {
        if is_stopping() {
            // The service is stopping, so the look ends without spending one of the few tries.
            attempt.state = AttemptState::Asked;
            attempt.pid = std::process::id();
            attempt.said = String::from("the look ended because the service is stopping");
            note_the_look(clone, &attempt);
            return String::new();
        }
        // A difference the proof found is remembered. A pass that could not look tries again.
        let kept_path: std::path::PathBuf = clone.folder.join(kept_path_name(clone.key.as_str()));
        if std::fs::symlink_metadata(kept_path).is_ok() {
            return keep_and_name(clone, said.as_str());
        }
        // `Asked` is looked at again until the few looks run out, and `doctor` reads why the last one could not.
        attempt.state = AttemptState::Asked;
        attempt.pid = std::process::id();
        attempt.tries = tried.saturating_add(1);
        attempt.said = said.clone();
        note_the_look(clone, &attempt);
        if attempt.tries >= GIVEN_UP_CLONE_LOOK_LIMIT {
            return format!(
                "the set-aside clone `{}` could not be looked through in {} looks and is left as it is for `doctor` ({said})",
                record.clone_dataset, attempt.tries
            );
        }
        return format!(
            "the set-aside clone `{}` could not be looked through and is tried again ({said})",
            record.clone_dataset
        );
    }
    if is_stopping() {
        let said: String = String::from("the look ended because the service is stopping");
        note_the_look(
            clone,
            &Attempt {
                state: AttemptState::Done,
                pid: std::process::id(),
                seen: String::new(),
                said,
                tries: tried,
            },
        );
        return String::new();
    }
    if let Err(said) = pool.destroy_clone(record) {
        let line: String = format!(
            "the set-aside clone `{}` holds nothing of its own and could not be destroyed ({said})",
            record.clone_dataset
        );
        note_the_look(
            clone,
            &Attempt {
                state: AttemptState::Done,
                pid: std::process::id(),
                seen: String::new(),
                said: line.clone(),
                tries: tried,
            },
        );
        return line;
    }
    return end_the_given_up_clone(clone, pool, "which nobody had written into");
}

/// What:
///     Destroy the clone's origin snapshot and take its records away.
/// Why:
///     The snapshot holds room on the pool,
///     and the records are what a later pass would take up again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheGivenUpClone(clone, pool, how: string): string
/// ```
fn end_the_given_up_clone(
    clone: &GivenUpClone,
    pool: &dyn SettlingClonePool,
    how: &str,
) -> String {
    let record: &BindingRecord = &clone.record;
    if let Err(said) = pool.destroy_the_origin_snapshot_of_a_given_up_clone(
        clone.folder.as_path(),
        clone.key.as_str(),
        record,
    ) {
        let line: String = format!(
            "the origin snapshot of the set-aside clone `{}` stays for the next pass ({said})",
            record.clone_dataset
        );
        note_an_ended_look(clone, AttemptState::Done, line.as_str());
        return line;
    }
    if let Err(error) = std::fs::remove_dir_all(clone.folder.as_path()) {
        let line: String = format!(
            "the records in {} cannot be removed ({error})",
            clone.folder.display()
        );
        note_an_ended_look(clone, AttemptState::Done, line.as_str());
        return line;
    }
    return format!(
        "removed the records and origin snapshot of the set-aside clone `{}`, {how}",
        record.clone_dataset
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_given_up_clones_tests.rs"]
mod tests;
