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
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::idle_io_priority::LoweredIoPriority;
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
///     `Attempt` is who tried and what came of it,
///     and `what_the_records_say` one text that changes when the records or the release do.
/// Why:
///     A clone found to hold something is not read again on every pass,
///     the way an unfinished add that stays is not tried again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAttempt, writeAttempt, whatTheRecordsSay } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    read_attempt,
    what_the_records_say,
    write_attempt,
};
/// Import the name of the record of a try.
/// What:
///     `attempt_name` answers `<name>.attempt`.
/// Why:
///     A pass that could not look takes its record away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attemptName } from './unfinished_add_record_names';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::attempt_name;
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
/// Import the notice a person reads once.
/// What:
///     `record_settling_clone_notice` leaves a sentence the next command shows,
///     and `end_the_notices_of_ended_settlings` takes away those whose records are gone.
/// Why:
///     This pass runs with nobody watching.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordSettlingCloneNotice, endTheNoticesOfEndedSettlings } from './settling_clone_notices';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::{
    end_the_notices_of_ended_settlings,
    record_settling_clone_notice,
};
/// Import the command that destroys only the recorded dataset.
/// What:
///     `guarded_destroy` writes a shell line that reads the dataset's number again before destroying.
/// Why:
///     A person who has read the clone throws it away with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guardedDestroy } from './whether_the_recorded_worktree_is_gone';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::guarded_destroy;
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
/// Import the shell quoting.
/// What:
///     `shell_quote` writes bytes so a shell reads them as one word.
/// Why:
///     A dataset name may hold a space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { quote } from 'shell-quote';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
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
        return Some(end_the_given_up_clone(
            common_dir,
            clone,
            pool,
            "which is gone",
        ));
    };
    if found.guid != guid {
        return Some(end_the_given_up_clone(
            common_dir,
            clone,
            pool,
            "whose name another dataset has now",
        ));
    }
    if Some(found.createtxg) != record.clone_createtxg || found.origin != record.origin_snapshot {
        return Some(keep_and_name(
            common_dir,
            clone,
            "the dataset answers another creation or origin than the add recorded",
        ));
    }
    if it_was_kept_already(clone) {
        return None;
    }
    return Some(prove_and_end(common_dir, clone, pool));
}

/// What:
///     Whether an earlier pass found something in this clone and nothing about its records changed since.
/// Why:
///     Reading a large clone again on every pass would find the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itWasKeptAlready(clone): boolean
/// ```
fn it_was_kept_already(clone: &GivenUpClone) -> bool {
    return read_attempt(
        clone.folder.as_path(),
        clone.key.as_str(),
        Some(clone.record.nonce.as_str()),
    )
    .is_some_and(|attempt| {
        return attempt.state == AttemptState::Stays
            && attempt.seen
                == what_the_records_say(clone.folder.as_path(), clone.key.as_str(), &clone.record);
    });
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
    let mut attempt: Attempt = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
    };
    // `let _` keeps nothing: the record only shows who is looking, and the claim already keeps others out.
    let _recorded: std::io::Result<()> = write_attempt(
        clone.folder.as_path(),
        clone.key.as_str(),
        record.nonce.as_str(),
        &attempt,
    );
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
        // A difference the proof found is remembered. A pass that could not look tries again.
        let kept_path: std::path::PathBuf = clone.folder.join(kept_path_name(clone.key.as_str()));
        if std::fs::symlink_metadata(kept_path).is_ok() {
            attempt.state = AttemptState::Stays;
            attempt.seen = what_the_records_say(clone.folder.as_path(), clone.key.as_str(), record);
            attempt.said = said.clone();
            let _kept: std::io::Result<()> = write_attempt(
                clone.folder.as_path(),
                clone.key.as_str(),
                record.nonce.as_str(),
                &attempt,
            );
        } else {
            let _forgotten: std::io::Result<()> =
                std::fs::remove_file(clone.folder.join(attempt_name(clone.key.as_str())));
        }
        return keep_and_name(common_dir, clone, said.as_str());
    }
    if let Err(said) = pool.destroy_clone(record) {
        return format!(
            "the set-aside clone `{}` holds nothing of its own and could not be destroyed ({said})",
            record.clone_dataset
        );
    }
    return end_the_given_up_clone(common_dir, clone, pool, "which nobody had written into");
}

/// What:
///     Destroy the clone's origin snapshot and take its records and notices away.
/// Why:
///     The snapshot holds room on the pool,
///     and the records are what a later pass would take up again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheGivenUpClone(commonDir, clone, pool, how: string): string
/// ```
fn end_the_given_up_clone(
    common_dir: &Path,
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
        return format!(
            "the origin snapshot of the set-aside clone `{}` stays for the next pass ({said})",
            record.clone_dataset
        );
    }
    if let Err(error) = std::fs::remove_dir_all(clone.folder.as_path()) {
        return format!(
            "the records in {} cannot be removed ({error})",
            clone.folder.display()
        );
    }
    end_the_notices_of_ended_settlings(common_dir);
    return format!(
        "removed the records and origin snapshot of the set-aside clone `{}`, {how}",
        record.clone_dataset
    );
}

/// What:
///     Keep the clone and leave the sentence about it that the next command shows once.
/// Why:
///     What somebody wrote into it is theirs,
///     and nobody watches this pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepAndName(commonDir, clone, why: string): string
/// ```
fn keep_and_name(
    common_dir: &Path,
    clone: &GivenUpClone,
    why: &str,
) -> String {
    let record: &BindingRecord = &clone.record;
    let sentence: String = the_words_about_a_kept_clone(record, why);
    let _noted: Result<(), String> =
        record_settling_clone_notice(common_dir, clone.key.as_str(), record, sentence.as_str());
    return sentence;
}

/// What:
///     The sentence a person reads about a kept clone:
///     which add left it,
///     why it is kept,
///     how to read it and how to throw it away.
/// Why:
///     The clone is mounted nowhere,
///     so the person needs the command that mounts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsAboutAKeptClone(record, why: string): string
/// ```
fn the_words_about_a_kept_clone(
    record: &BindingRecord,
    why: &str,
) -> String {
    // `unwrap_or_else` takes the fallback when the record names no slot.
    let slot: String = record
        .slot_name()
        .unwrap_or_else(|| return String::from("a worktree"));
    let name: &str = record.clone_dataset.as_str();
    // `match` takes the clone's number, when the record holds it, or says there is no safe command.
    let throw_away: String = match record.clone_guid {
        Some(guid) => format!(
            "Once you have what you need from it, run {}; the commit service then removes its origin snapshot and records",
            guarded_destroy(name, guid, "-r ")
        ),
        None => String::from("The record names no GUID, so no command here destroys it"),
    };
    return format!(
        "the first copy that the add of `{slot}` set aside is kept as `{name}`, and nothing of it was removed: {why}. To read it, as root: `mount --types zfs --options ro -- {} <an empty folder>`. {throw_away}.",
        shell_quote(name.as_bytes())
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_given_up_clones_tests.rs"]
mod tests;
