//! What:
//!  What a person is told about a copy an add set aside:
//!  the one short line where the commit service keeps it,
//!  and what `doctor` says about each one.
//! Why:
//!  A command about another worktree names a kept copy in one short line at most
//!  and sends a person to `doctor` for the reason,
//!  which is long.
//!  Both read the folder of set-aside copies alone,
//!  so they answer also where no pool can be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = theLinesOfKeptSetAsideClones(commonDir, (slot) => hears(slot));
//! const report = doctorSetAsideClonesReport(commonDir);
//! ```

/// Import the record of a look and what came of it.
/// What:
///  `read_attempt` reads it,
///  and `AttemptState` names how far it got.
/// Why:
///  The commit service writes there why it keeps a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAttempt, AttemptState } from './unfinished_add_attempt_record';
/// ```
use super::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    GIVEN_UP_CLONE_LOOK_LIMIT,
    read_attempt,
};
/// Import the record of an add and the finding of the set-aside copies.
/// What:
///  `BindingRecord` is what an add wrote down,
///  `given_up_clones` lists the copies adds set aside,
///  and `GivenUpClone` is one of them.
/// Why:
///  Each copy is named from its own records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type BindingRecord, givenUpClones, type GivenUpClone } from './records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
    GivenUpClone,
    given_up_clones,
    given_up_folders_without_a_readable_record,
};
/// Import the command that destroys one dataset and no other of its name.
/// What:
///  `guarded_destroy` writes a shell line that reads the dataset's number again before destroying.
/// Why:
///  A name can be given to another dataset later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guardedDestroy } from './whether_the_recorded_worktree_is_gone';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::guarded_destroy;
/// Import the quoting of one shell word.
/// What:
///  `shell_quote` makes one shell word of bytes.
/// Why:
///  A person pastes the printed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './quoting';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The note of the last look at one set-aside copy,
///  or none.
///  `Option<Attempt>` is an `Attempt` or nothing.
/// Why:
///  The note is filed beside the copy's records,
///  under its key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLookAt = (clone: GivenUpClone): Attempt | undefined => readAttempt(clone.folder, clone.key, clone.record.nonce);
/// ```
fn the_look_at(clone: &GivenUpClone) -> Option<Attempt> {
    return read_attempt(
        clone.folder.as_path(),
        clone.key.as_str(),
        Some(clone.record.nonce.as_str()),
    );
}

/// The worktree's name the add had,
/// or words for a record that names none.
fn the_slot_of(record: &BindingRecord) -> String {
    return match record.slot_name() {
        Some(name) => name,
        None => String::from("a worktree"),
    };
}

/// What:
///  The command that removes one set-aside copy,
///  as a person pastes it,
///  and words where the record holds no number to guard it with.
/// Why:
///  Removing a copy with what somebody wrote in it is the person's decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCommandThatRemovesASetAsideClone(record: BindingRecord): string;
/// ```
fn the_command_that_removes_a_set_aside_clone(record: &BindingRecord) -> String {
    // `match` takes the two cases of a number that may be missing.
    return match record.clone_guid {
        // `guarded_destroy` writes the line between its own back quotes.
        Some(guid) => guarded_destroy(record.clone_dataset.as_str(), guid, "-r "),
        None => String::from("no command here"),
    };
}

/// What:
///  The whole of what there is to say about a kept copy:
///  why it is kept,
///  how to read it,
///  and how to throw it away.
/// Why:
///  `doctor` and the commit service's log say the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsAboutAKeptSetAsideClone(record: BindingRecord, why: string): string;
/// ```
pub(crate) fn the_words_about_a_kept_set_aside_clone(
    record: &BindingRecord,
    why: &str,
) -> String {
    let slot: String = the_slot_of(record);
    let name: &str = record.clone_dataset.as_str();
    let removal: String = the_command_that_removes_a_set_aside_clone(record);
    // `shell_quote` takes the name's bytes, which `as_bytes` views without copying.
    let quoted: String = shell_quote(name.as_bytes());
    return format!(
        "a copy the add of `{slot}` set aside is kept as `{name}`, and nothing of it was removed: {why}. To read it, as root: `mount --types zfs --options ro -- {quoted} <an empty folder>`. Once you have what you need from it, {removal} removes it, and the commit service then removes its origin snapshot and records."
    );
}

/// What:
///  The short line that names one kept copy:
///  the slot,
///  the copy,
///  the command that removes it,
///  and where the reason is.
/// Why:
///  A person reads it beside the output of a `git worktree` command,
///  and scripts make many calls,
///  so the reason is left to `doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineOfAKeptSetAsideClone(record: BindingRecord): string;
/// ```
fn the_line_of_a_kept_set_aside_clone(record: &BindingRecord) -> String {
    let slot: String = the_slot_of(record);
    let name: &str = record.clone_dataset.as_str();
    let removal: String = the_command_that_removes_a_set_aside_clone(record);
    return format!(
        "monochromatic-git-policy-cli: a copy the add of `{slot}` set aside is kept as `{name}`; {removal} removes it with whatever was changed in it, and `git monochromatic-git-policy-cli doctor` names the reason\n"
    );
}

/// What:
///  The short lines of the kept copies a command hears of.
///  `&dyn Fn(&str) -> bool` borrows a function that answers for one slot's name whether it is heard of.
/// Why:
///  A command about another worktree says nothing,
///  unless it is a `git worktree` command;
///  the caller knows which command runs and where.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinesOfKeptSetAsideClones(commonDir: string, hears: (slot: string) => boolean): string[];
/// ```
pub(crate) fn the_lines_of_kept_set_aside_clones(
    common_dir: &Path,
    hears: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for clone in given_up_clones(common_dir) {
        let Some(look) = the_look_at(&clone) else {
            continue;
        };
        if look.state != AttemptState::Stays {
            continue;
        }
        if !hears(the_slot_of(&clone.record).as_str()) {
            continue;
        }
        lines.push(the_line_of_a_kept_set_aside_clone(&clone.record));
    }
    return lines;
}

/// What:
///  The short lines of the kept copies one command hears of,
///  by the command's kind and the slot names it stood in.
/// Why:
///  A worktree command hears of every kept copy,
///  and every other command only of copies at a slot it named,
///  so no closure passes the command's own facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinesOfKeptSetAsideClonesHeardOf(commonDir: string, aWorktreeCommand: boolean, stoodSlots: string[]): string[];
/// ```
pub(crate) fn the_lines_of_kept_set_aside_clones_heard_of(
    common_dir: &Path,
    a_worktree_command: bool,
    stood_slots: &[String],
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for clone in given_up_clones(common_dir) {
        let Some(look) = the_look_at(&clone) else {
            continue;
        };
        if look.state != AttemptState::Stays {
            continue;
        }
        if !a_worktree_command && !stood_slots.contains(&the_slot_of(&clone.record)) {
            continue;
        }
        lines.push(the_line_of_a_kept_set_aside_clone(&clone.record));
    }
    return lines;
}

/// What:
///  What `doctor` says of every set-aside copy:
///  the whole words for a kept one,
///  and for one not yet looked through,
///  that it waits and why the last look could not be made.
/// Why:
///  A copy takes room on the pool and may hold what somebody wrote,
///  and `doctor` is where a person looks for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorSetAsideClonesReport(commonDir: string): string;
/// ```
pub(crate) fn doctor_set_aside_clones_report(common_dir: &Path) -> String {
    let mut report: String = String::new();
    for clone in given_up_clones(common_dir) {
        let look: Option<Attempt> = the_look_at(&clone);
        // `match` takes the look's cases apart; `if` after a pattern narrows it further.
        let line: String = match look {
            Some(found) if found.state == AttemptState::Stays => format!(
                "zfs: set-aside copy: {}\n",
                the_words_about_a_kept_set_aside_clone(&clone.record, found.said.as_str())
            ),
            Some(found)
                if found.state == AttemptState::Asked
                    && found.tries >= GIVEN_UP_CLONE_LOOK_LIMIT =>
            {
                format!(
                    "zfs: set-aside copy `{}` of the add of `{}` could not be compared in {} looks and is left as it is without another look; the last look said: {}\n",
                    clone.record.clone_dataset,
                    the_slot_of(&clone.record),
                    found.tries,
                    found.said
                )
            }
            Some(found) if found.state == AttemptState::Done && !found.said.is_empty() => {
                format!(
                    "zfs: set-aside copy `{}` of the add of `{}` waits for the commit service to finish it; the last look ended with: {}\n",
                    clone.record.clone_dataset,
                    the_slot_of(&clone.record),
                    found.said
                )
            }
            Some(found) if !found.said.is_empty() => format!(
                "zfs: set-aside copy `{}` of the add of `{}` waits to be looked through; the last look could not be made: {}\n",
                clone.record.clone_dataset,
                the_slot_of(&clone.record),
                found.said
            ),
            _ => format!(
                "zfs: set-aside copy `{}` of the add of `{}` waits for the commit service to look through it\n",
                clone.record.clone_dataset,
                the_slot_of(&clone.record)
            ),
        };
        report.push_str(line.as_str());
    }
    for folder in given_up_folders_without_a_readable_record(common_dir) {
        report.push_str(
            format!(
                "zfs: set-aside copy folder {} cannot be read, so its clone is named by no set-aside copy: {}\n",
                folder.folder.display(),
                folder.reason
            )
            .as_str(),
        );
    }
    return report;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "set_aside_clone_report_tests.rs"]
mod tests;
