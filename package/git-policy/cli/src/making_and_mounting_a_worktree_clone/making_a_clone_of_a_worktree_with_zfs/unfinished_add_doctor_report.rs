//! What:
//!  The command that removes an unfinished ZFS add which stays,
//!  and what `doctor` says about such an add:
//!  the slot,
//!  the whole reason the commit service's try ended with,
//!  and that command.
//! Why:
//!  A command about another worktree names the slot in one short line at most
//!  and sends a person to `doctor` for the reason,
//!  which is long.
//!  `doctor` reads the record folder alone here,
//!  so the reason is said also where no pool can be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const command = theCommandThatRemoves(commonDir, slotPath);
//! const report = doctorUnfinishedAddsReport(commonDir);
//! ```

/// Import the record of a try and where it stands.
/// What:
///  `read_attempt` reads the record of one slot,
///  and `AttemptState` names where its try stands.
/// Why:
///  Only a try that found the add stays has a reason to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AttemptState, readAttempt } from './unfinished_add_attempt_record';
/// ```
use super::unfinished_add_attempt_record::{
    AttemptState,
    read_attempt,
};
/// Import which slot a file of the record folder belongs to.
/// What:
///  `slot_of_an_attempt` answers the slot of a record of a try.
/// Why:
///  The records of tries are what is listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { slotOfAnAttempt } from './unfinished_add_record_names';
/// ```
use super::unfinished_add_record_names::slot_of_an_attempt;
/// Import the phase an add has reached.
/// What:
///  `Phase` is the last step the add wrote down.
/// Why:
///  A finished add has no reason left to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Phase } from './binding_words';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
/// Import the reading of one slot's binding record.
/// What:
///  `read_binding` reads what the add wrote down about its clone.
/// Why:
///  A record of a try speaks only for the add whose nonce it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBinding } from './record_publication';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
/// Import the record folder's place.
/// What:
///  `home_folder` answers the folder of a repository's records.
/// Why:
///  Every record stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homeFolder } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
/// Import the question whether a live process holds a slot's claim.
/// What:
///  `live_owner_of` reads the newest claim file of a slot and says whether the process it names still runs,
///  without taking a claim.
/// Why:
///  `doctor` reports no unfinished add while a running command holds its slot's claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { liveOwnerOf } from './single_owner_claim';
/// ```
use crate::converting_the_main_checkout::single_owner_claim::live_owner_of;
/// Import the start of the file names a slot's claims use.
/// What:
///  `claim_prefix` names the slot whose claim files `live_owner_of` reads.
/// Why:
///  Every claim of one slot starts with that slot's prefix in the record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { claimPrefix } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix;
/// Import the two ways a printed command names a path.
/// What:
///  `operand_under_a_dot_slash` quotes a path so no program reads it as an option,
///  and `operand_after_the_end_of_options` puts `--` before it.
/// Why:
///  A person pastes the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { operandAfterTheEndOfOptions, operandUnderADotSlash } from './quoting_bytes_for_a_shell_command';
/// ```
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::{
    operand_after_the_end_of_options,
    operand_under_a_dot_slash,
};
/// Import borrowed paths.
/// What:
///  `Path` is a path that is lent,
///  not owned.
/// Why:
///  Both functions only read the paths they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::Path;

/// What:
///  The command that removes the worktree at `slot_path` from the main checkout,
///  with whatever was changed in it.
///  `&Path` lends a path,
///  and `String` is owned text the caller keeps.
/// Why:
///  The short line and `doctor` print the same command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCommandThatRemoves(commonDir: string, slotPath: string): string;
/// ```
pub(crate) fn the_command_that_removes(
    common_dir: &Path,
    slot_path: &Path,
) -> String {
    // What: `.parent().unwrap_or(x)` takes the folder above, or `x` where there is none.
    // Why:  Git runs the removal from the main checkout, which holds `.git`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkout = dirname(commonDir) ?? commonDir;
    // ```
    let checkout: &Path = common_dir.parent().unwrap_or(common_dir);
    // What: `.as_os_str().as_encoded_bytes()` views a path as its bytes, and `&` lends them.
    // Why:  A path need not be text, and the quoting works on bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = operandUnderADotSlash(Buffer.from(checkout));
    // ```
    let from: String = operand_under_a_dot_slash(checkout.as_os_str().as_encoded_bytes());
    let removed: String =
        operand_after_the_end_of_options(slot_path.as_os_str().as_encoded_bytes());
    // What: `format!` builds text with values put into it; with no `;` after it, it would be the answer.
    // Why:  One command a person can paste.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `git -C ${from} worktree remove --force ${removed}`;
    // ```
    return format!("git -C {from} worktree remove --force {removed}");
}

/// What:
///  Whether the slot's newest claim names a process that still runs.
/// Why:
///  `doctor` reports no add that stays or cut-off add while a running command holds its slot's claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLiveProcessHoldsTheClaim(home: string, slot: string): boolean;
/// ```
fn a_live_process_holds_the_claim(
    home: &Path,
    slot: &str,
) -> bool {
    return matches!(
        live_owner_of(home, claim_prefix(slot).as_os_str()),
        Ok(Some(_))
    );
}

/// What:
///  What `doctor` says about each unfinished add of a repository which the commit service's try found it cannot settle,
///  one line for each in the slots' order,
///  and nothing where there is none or a live process holds the slot's claim.
/// Why:
///  The reason is printed here and inside the worktree,
///  not beside every command of every other worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorUnfinishedAddsReport(commonDir: string): string;
/// ```
pub(crate) fn doctor_unfinished_adds_report(common_dir: &Path) -> String {
    let home: std::path::PathBuf = home_folder(common_dir);
    // What: `let Ok(x) = .. else` takes the value of a success, and returns at once on a failure.
    //  `String::new()` is empty text.
    // Why:  A repository without records has nothing to report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listing; try { listing = readdirSync(home); } catch { return ''; }
    // ```
    let Ok(listing) = std::fs::read_dir(home.as_path()) else {
        return String::new();
    };
    // What: `Vec<String>` is a growable list of owned texts.
    // Why:  The folder lists its files in no order, so the slots are gathered and sorted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slots: string[] = [];
    // ```
    let mut slots: Vec<String> = Vec::new();
    // `.flatten()` walks the entries that could be read.
    for entry in listing.flatten() {
        // `and_then` hands a name that is text to a named function; `if let` runs when it answers a slot.
        if let Some(slot) = entry.file_name().to_str().and_then(slot_of_an_attempt) {
            slots.push(String::from(slot));
        }
    }
    slots.sort();
    let mut report: String = String::new();
    // What: `for slot in &slots` walks the list without taking it.
    // Why:  Each add is judged by its own two records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const slot of slots) { ... }
    // ```
    for slot in &slots {
        // What: a live claim means a running command works on the slot's add.
        // Why:  an older attempt record does not speak for a slot a running command holds.
        if a_live_process_holds_the_claim(home.as_path(), slot.as_str()) {
            continue;
        }
        // `continue` goes on to the next slot where no binding reads.
        let Ok(record) = read_binding(home.as_path(), slot) else {
            continue;
        };
        // What: `matches!` is true when the value has one of the listed shapes.
        // Why:  Only these phases are an unfinished add with a clone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!['snapshotted', 'cloned', 'mounted'].includes(record.phase)) continue;
        // ```
        if !matches!(
            record.phase,
            Phase::Snapshotted | Phase::Cloned | Phase::Mounted
        ) {
            continue;
        }
        // `Some(..)` asks for a record of exactly this add, by the nonce's text.
        let Some(attempt) = read_attempt(home.as_path(), slot, Some(record.nonce.as_str())) else {
            continue;
        };
        if attempt.state != AttemptState::Stays {
            continue;
        }
        // `unwrap_or_default` answers an empty path where the record names none.
        let slot_path: std::path::PathBuf = record.slot_path().unwrap_or_default();
        let command: String = the_command_that_removes(common_dir, slot_path.as_path());
        report.push_str(
            format!(
                "zfs: unfinished add: {}. `{command}` removes it with whatever was changed in it.\n",
                attempt.said
            )
            .as_str(),
        );
    }
    // Slots whose record is no late-phase unfinished add still show the sweep's reason once each.
    let mut named: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(home.as_path())
        .into_iter()
        .flatten()
        .flatten()
    {
        if let Some(slot) = entry.file_name().to_str().and_then(slot_of_an_attempt) {
            named.push(String::from(slot));
        }
    }
    named.sort();
    named.dedup();
    for slot in &named {
        // What: a live claim hides a cut-off add the same way.
        // Why:  a running command holds the slot while it works on it.
        if a_live_process_holds_the_claim(home.as_path(), slot.as_str()) {
            continue;
        }
        let Ok(record) = read_binding(home.as_path(), slot) else {
            if let Some(attempt) = read_attempt(home.as_path(), slot, None)
                && attempt.state == AttemptState::Stays
            {
                report
                    .push_str(format!("zfs: cut-off add: {}: {}.\n", slot, attempt.said).as_str());
            }
            continue;
        };
        if !matches!(
            record.phase,
            Phase::Claimed | Phase::Slot | Phase::Registered
        ) {
            continue;
        }
        if let Some(attempt) = read_attempt(home.as_path(), slot, Some(record.nonce.as_str()))
            && attempt.state == AttemptState::Stays
        {
            report.push_str(format!("zfs: cut-off add: {}: {}.\n", slot, attempt.said).as_str());
        }
    }
    return report;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unfinished_add_doctor_report_tests.rs"]
mod tests;
