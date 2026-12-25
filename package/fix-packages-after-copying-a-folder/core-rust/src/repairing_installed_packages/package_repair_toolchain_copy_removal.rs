//! What:
//!  The removal of the launcher records,
//!  and the launchers beside them,
//!  that this worktree's lock declares nowhere:
//!  taking each record aside under a name only this pass writes,
//!  reading it again before it goes,
//!  putting back what a concurrent command wrote,
//!  and putting back what a killed pass left aside.
//! Why:
//!  `package_repair_toolchain.rs` would otherwise pass the file-size limit,
//!  and these records are copies of a layout an earlier release had,
//!  which no install rewrites and nothing runs,
//!  so removing them is a proof of bytes rather than a step of the install,
//!  and it lives in a file of its own.
//!  Taking a record aside and putting it back are `package_repair_toolchain_record_set_aside.rs`'s.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const copy of copies) { const aside = takeAside(copy); if (!aside) continue; if (!stillACopy(aside, copy.name)) { putBack(aside, copy.record); continue; } unlink(aside); }
//! ```

/// Import the classification's record of a copy and the names the lock declares.
use super::launcher_records::{
    CopyOfAnEarlierLayout,
    declared_launcher_names,
};
/// Import the one lock file name and the log tag.
use super::names_and_bounds::{
    CHROMAPM_LOCK_FILE,
    TAG,
};
/// Import the two slots a control stands a concurrent writer and a kill in,
/// which only a control build has:
/// the two words stand for a build of this crate as a library,
/// which a depending crate's tests reach,
/// so the switch a reader keeps behind them must answer in either build.
#[cfg(any(test, feature = "test-only-switches"))]
use super::names_and_bounds::{
    KILLED_AFTER_THE_RECORD_IS_ASIDE,
    WHEN_THE_REMOVAL_BEGINS,
};
/// Import the object comparisons the removal proves its bytes with.
use super::object_identity::{
    ThisWorktreesLock,
    identity_of,
};
/// Import the taking aside of a record,
/// and both ways it goes back.
use super::record_set_aside::{
    put_back,
    restore_what_a_kill_left_aside,
    take_aside,
};
/// Import the program's own part of the repair,
/// which the recovery of what a killed pass left is handed.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import the set of launcher names a lock declares.
use std::collections::HashSet;
/// Import native paths.
use std::path::Path;
/// Import the shared pointer the program's own part of the repair travels as.
use std::sync::Arc;

/// What:
///  Remove the launcher records,
///  and the launchers beside them,
///  that this worktree's lock declares nowhere,
///  once the bytes being removed are proved to be that copy and not what another command wrote.
/// Why:
///   They are copies of a layout an earlier release had,
///  carried in by the copy that made the worktree,
///  and they name another checkout's lock file,
///  which is the state this repair exists to end.
///  No install rewrites them and nothing runs them,
///  so leaving them would keep a record that names another checkout in every worktree copied from this one.
///  A record that cannot be removed is said and left:
///  it is no install's work,
///  so the relink neither fails nor waits on it.
///  The classification reads the lock and the directory once,
///  and a person's update of the worktree's lock and its install can write a correct record and launcher for a name the lock
///  declares after that read,
///  so each record is taken aside only when it is the object this pass judged,
///  read again under that name,
///  and put back when the install declared its name meanwhile or its bytes name this worktree's own lock;
///  the launcher goes only when it is the object this pass read beside the record.
///  Nothing taken aside is ever discarded unread:
///  a pass killed with a record aside leaves it for the next pass,
///  which reads it and puts it back,
///  or keeps it and names it for the person when the record's own name holds another record by then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// restoreWhatAKillLeft(destination); if (!copies.length) return;
/// for (const copy of copies) { const aside = takeAside(copy); if (!aside) continue; if (!stillACopy(destination, aside, copy.name)) { putBack(aside, copy.record); continue; } unlink(aside); if (identityOf(copy.launcher) === copy.launcherIdentity) unlink(copy.launcher); }
/// ```
pub(super) fn remove_what_no_install_rewrites(
    destination: &Path,
    copies: &[CopyOfAnEarlierLayout],
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) {
    // A control's own concurrent lock update and install, run once as the removal begins: the window a
    //  classification cannot see lies between its read and the removal, and a control has to stand in it to show what
    //  the pass does when something is written there. Taken out, so it runs once; only a control build has it.
    #[cfg(any(test, feature = "test-only-switches"))]
    if let Some(write) = WHEN_THE_REMOVAL_BEGINS.with(|cell| return cell.borrow_mut().take()) {
        write();
    }
    // What a killed pass left aside is read and put back before this pass decides anything, whether or not it has a copy
    //  of its own to remove: a record an install wrote is not discarded with the pass that took it.
    restore_what_a_kill_left_aside(destination, the_program);
    if copies.is_empty() {
        return;
    }
    let own: ThisWorktreesLock = ThisWorktreesLock::of(destination);
    // The lock as it stands after the classification, read once for the whole removal: a name it declares now is one an
    //  install has just taken on, and a record the pass holds for it may not go. Reading it once per record would read
    //  the whole lock a thousand times in a worktree carrying a thousand copies.
    let declared_now: Option<HashSet<String>> = declared_launcher_names(destination);
    for copy in copies {
        let Some(aside) = take_aside(copy) else {
            continue;
        };
        // A control's own kill, at the one instruction a record is out of its place: nothing after this line runs, which
        //  is what a killed pass leaves. Only a control build has it.
        #[cfg(any(test, feature = "test-only-switches"))]
        if KILLED_AFTER_THE_RECORD_IS_ASIDE.with(std::cell::Cell::get) {
            return;
        }
        if !still_a_copy_of_an_earlier_layout(
            aside.as_path(),
            copy.name.as_deref(),
            &own,
            declared_now.as_ref(),
        ) {
            // Another command declared this name or wrote its own record there: the bytes are not a copy any more,
            //  and a name that holds a newer file keeps it.
            put_back(aside.as_path(), copy.record.as_path());
            continue;
        }
        match std::fs::remove_file(aside.as_path()) {
            Ok(()) => tracing::debug!(
                tag = TAG,
                message = format!(
                    "{}: removed {}, whose launcher name {} declares nowhere",
                    destination.display(),
                    copy.record.display(),
                    CHROMAPM_LOCK_FILE
                )
                .as_str(),
            ),
            Err(error) => {
                tracing::debug!(tag = TAG, message = format!("{}: {} is no record any install rewrites and it could not be removed ({error})", destination.display(), aside.display()).as_str());
                continue;
            }
        }
        // The launcher beside the record goes with it, and only the object this pass read: an install that wrote its own
        //  launcher meanwhile leaves a different object, which is not this pass's to remove.
        if copy.launcher_identity.is_none() {
            continue;
        }
        if identity_of(copy.launcher.as_path()) != copy.launcher_identity {
            tracing::debug!(
                tag = TAG,
                message = format!(
                    "{}: {} was written by another command and is left",
                    destination.display(),
                    copy.launcher.display()
                )
                .as_str(),
            );
            continue;
        }
        match std::fs::remove_file(copy.launcher.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => tracing::debug!(
                tag = TAG,
                message = format!(
                    "{}: {} could not be removed ({error})",
                    destination.display(),
                    copy.launcher.display()
                )
                .as_str(),
            ),
        }
    }
}

/// What:
///  Whether the record this pass took aside still says it is a copy no install rewrites:
///  it names a lock other than this worktree's,
///  and the worktree's lock,
///  as the removal read it,
///  declares no launcher of its name.
/// Why:
///   The record is read again here because it may have changed since the classification,
///   and a record an install has just written for a name the lock declares is not this pass's to remove.
///   A lock that cannot be read keeps the rule the classification used:
///  every record counts as one an install answers,
///  so a copy is still a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stillACopy = (aside, name, own) => own.namesAnotherLock(aside) === true && (name === undefined || !(declaredLauncherNames(destination)?.has(name) ?? false));
/// ```
fn still_a_copy_of_an_earlier_layout(
    aside: &Path,
    name: Option<&str>,
    own: &ThisWorktreesLock,
    declared_now: Option<&HashSet<String>>,
) -> bool {
    match own.names_another_lock(aside) {
        Some(true) => {}
        Some(false) | None => return false,
    }
    let Some(launcher) = name else { return true };
    return match declared_now {
        Some(declared) => !declared.contains(launcher),
        None => true,
    };
}

/// The controls of the two lines about a record a killed pass kept aside stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_toolchain_copy_removal_tests.rs"]
mod tests;
