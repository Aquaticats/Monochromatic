//! What:
//!  One launcher record taken aside under a name only its own pass writes,
//!  put back when it turns out not to be that pass's to remove,
//!  and put back by a later pass when the pass that took it was killed.
//! Why:
//!  The name an aside record gets is written by the take and read by the recovery,
//!  so both stand in one file,
//!  apart from `package_repair_toolchain_copy_removal.rs`,
//!  which decides what is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const aside = takeAside(copy); putBack(aside, copy.record); restoreWhatAKillLeft(destination);
//! ```

/// Import the classification's record of a copy.
use super::launcher_records::CopyOfAnEarlierLayout;
/// Import the launcher directory and the log tag.
use super::names_and_bounds::{
    TAG,
    launchers_directory,
};
/// Import the object a name holds,
/// and the lock a record names.
use super::object_identity::{
    identity_of,
    lock_named_by_record,
};
/// Import the program's own part of the repair,
/// which the notice about a record a killed pass kept aside is asked of.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import the shell quoter used in the notice's move command.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::shell_quotes::shell_quote;
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared pointer the program's own part of the repair travels as.
use std::sync::Arc;

/// What:
///  `SERVICE_LOG_ROUTE` is the route the two error lines of this file state,
///  which makes each of them an entry of the service's log rather than a diagnostic line.
/// Why:
///  The two lines are the ones `service_error!` wrote before the split,
///  and a person reads them from the journal by priority and by time;
///  this file may name no file of the program,
///  so it states the route `foundation/diagnostic_log.rs` answers,
///  and the controls in `package_repair_toolchain_copy_removal_tests.rs` hold both ends to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_LOG_ROUTE = 'service-log';
/// ```
const SERVICE_LOG_ROUTE: &str = "service-log";

/// What:
///  Take one record out of the way of anything else writing it,
///  under a name only this pass writes,
///  or nothing when the record at that name is not the one this pass judged.
/// Why:
///  The name is ours alone (this process's number and a count),
///  so no other command can write what is read there,
///  which is what makes the deletion provable:
///  whatever is at the record's own name afterwards was written by that other command and is left.
///  A record another command wrote at that name since the classification is another object,
///  and taking it would put an install's record out of its place for a reason that was not about it;
///  the object is looked at before the take and again after it,
///  because a name can be written between the two.
///  A record put back after that second look is restored by a name taken only when it is free,
///  and one that cannot be restored stays kept for the next pass,
///  which reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeAside = (copy) => { if (identityOf(copy.record) !== copy.recordIdentity) return undefined; const aside = renameAside(copy.record); if (identityOf(aside) !== copy.recordIdentity) { restore(aside, copy.record); return undefined; } return aside; };
/// ```
pub(super) fn take_aside(copy: &CopyOfAnEarlierLayout) -> Option<PathBuf> {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let record: &Path = copy.record.as_path();
    let Some(judged) = copy.record_identity else {
        tracing::debug!(
            tag = TAG,
            message = format!(
                "{} was not the same object even when this pass judged it, so it is left",
                record.display()
            )
            .as_str(),
        );
        return None;
    };
    if identity_of(record) != Some(judged) {
        tracing::debug!(
            tag = TAG,
            message = format!(
                "{} is another record than the one this pass judged, so it is left",
                record.display()
            )
            .as_str(),
        );
        return None;
    }
    let token: u32 = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let name: String = format!(
        "{}.removing-{}-{token}",
        record.file_name()?.to_string_lossy(),
        std::process::id()
    );
    let aside: PathBuf = record.with_file_name(name);
    match std::fs::rename(record, aside.as_path()) {
        Ok(()) => {}
        Err(error) => {
            tracing::debug!(
                tag = TAG,
                message = format!(
                    "{} could not be taken aside ({error}), so it is left",
                    record.display()
                )
                .as_str(),
            );
            return None;
        }
    }
    if identity_of(aside.as_path()) == Some(judged) {
        return Some(aside);
    }
    // A name written between the look and the rename: what is in this pass's hand is that other command's record, and it
    //  goes back where it was. A name that is taken meanwhile keeps it, and the next pass reads it and puts it back.
    match std::fs::hard_link(aside.as_path(), record) {
        Ok(()) => {
            let _removed = std::fs::remove_file(aside.as_path());
        }
        Err(error) => tracing::debug!(tag = TAG, message = format!("{} was written as this pass took the name, and could not be put back yet ({error}); the next pass reads it", record.display()).as_str()),
    }
    return None;
}

/// What:
///  Put a record this pass read aside back under its name,
///  unless another command has written one there meanwhile.
/// Why:
///   A rename would replace whatever that command wrote;
///   a name taken only when it is free leaves the newer record and drops the copy this pass holds,
///   whose bytes this pass has read and judged a copy of another checkout's layout.
///   A record that cannot be put back stays where it is,
///  and the next pass reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const putBack = (aside, record) => { if (link(aside, record) fails with EEXIST) unlink(aside); else if (it succeeds) unlink(aside); };
/// ```
pub(super) fn put_back(
    aside: &Path,
    record: &Path,
) {
    match std::fs::hard_link(aside, record) {
        Ok(()) => {
            let _removed = std::fs::remove_file(aside);
            tracing::debug!(tag = TAG, message = format!("{} was written by another command and is left", record.display()).as_str());
        }
        // A record another command wrote is newer than the copy in this pass's hand, which is dropped here.
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let _removed = std::fs::remove_file(aside);
        }
        Err(error) => tracing::debug!(tag = TAG, message = format!("{} could not be put back from {} ({error}); the next pass reads it and puts it back", record.display(), aside.display()).as_str()),
    }
}

/// What:
///  Put back every record a killed pass left aside,
///  reading it first,
///  and keep and name the ones whose own name holds another record by now.
/// Why:
///   A pass killed between taking a record aside and removing or putting it back leaves that name behind,
///   and nothing else would read it:
///   it may be a copy of an earlier release's layout,
///  which a later pass removes under its own proof,
///   or the record a concurrent install had just written,
///  which nothing else would recreate.
///   So it is read and put back by a name taken only when it is free,
///   and one whose name is taken by then is kept rather than replaced or discarded,
///  and named for the person.
///   A name whose process still runs is a pass in flight and is left to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of readdir(launchers)) if (isAnAsideOfADeadPass(entry)) { if (!readableRecord(entry)) continue; if (link(entry, nameOf(entry))) unlink(entry); else nameForThePerson(entry, nameOf(entry)); }
/// ```
pub(super) fn restore_what_a_kill_left_aside(
    destination: &Path,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) {
    let Some(launchers) = launchers_directory(destination) else {
        return;
    };
    let Ok(listing) = std::fs::read_dir(launchers.as_path()) else {
        return;
    };
    for item in listing.flatten() {
        let name: std::ffi::OsString = item.file_name();
        let Some(text) = name.to_str() else { continue };
        let Some((record_name, owner)) = text.rsplit_once(".removing-") else {
            continue;
        };
        let Some((written_pid, _token)) = owner.split_once('-') else {
            continue;
        };
        let Ok(pid) = written_pid.parse::<u32>() else {
            continue;
        };
        if std::path::Path::new(format!("/proc/{pid}").as_str()).exists() {
            continue;
        }
        let aside: PathBuf = item.path();
        // Nothing is put back from a file this release cannot read as a record, and nothing is discarded unseen either;
        //  the read says which file it refused and why.
        if lock_named_by_record(aside.as_path()).is_none() {
            continue;
        }
        let record: PathBuf = launchers.join(record_name);
        match std::fs::hard_link(aside.as_path(), record.as_path()) {
            Ok(()) => {
                let _removed = std::fs::remove_file(aside.as_path());
                tracing::debug!(
                    tag = TAG,
                    message = format!(
                        "{}: put back {} from what a killed pass left",
                        destination.display(),
                        record.display()
                    )
                    .as_str(),
                );
            }
            Err(error) => {
                tracing::debug!(tag = TAG, message = format!("{}: {} could not be put back from what a killed pass left ({error}), so it is named for the person", destination.display(), record.display()).as_str());
                name_what_a_killed_pass_kept(
                    destination,
                    aside.as_path(),
                    record.as_path(),
                    &error,
                    the_program,
                );
            }
        }
    }
}

/// What:
///  Leave one line for the person about a record a killed pass kept aside,
///  naming the file and the command that puts it back.
/// Why:
///   The wrapper could not put it back because the record's own name holds another record by then,
///   and it may not replace that one,
///  nor discard what it holds:
///   the person is the one who can say which record their worktree needs.
///   The line waits in the worktree's own Git directory,
///  where the next command there shows it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = (worktree, aside, record, why) => recordNotice(gitDirOf(worktree), `toolchain-kept-${basename(aside)}`, `...kept ${aside}... mv ${aside} ${record}`);
/// ```
fn name_what_a_killed_pass_kept(
    destination: &Path,
    aside: &Path,
    record: &Path,
    why: &std::io::Error,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) {
    let words: String = format!(
        "monochromatic-git-policy-cli: a relink of {} was stopped with a launcher record set aside, and the wrapper could not put it back at {} ({why}), so it kept it at {} instead of discarding it. If it is the record this worktree needs, run `mv -- {} {}`; otherwise remove it.",
        destination.display(),
        record.display(),
        aside.display(),
        shell_quote(aside.as_os_str().as_encoded_bytes()),
        shell_quote(record.as_os_str().as_encoded_bytes())
    );
    let id: String = format!(
        "toolchain-kept-{}",
        aside
            .file_name()
            .map_or(String::from("a-record"), |name| return name
                .to_string_lossy()
                .into_owned())
    );
    match the_program.record_a_notice(destination, id.as_str(), words.as_str()) {
        Ok(true) => {}
        Ok(false) => {
            // What: the line as the service log holds it: the level is its priority, and the route makes it an entry of
            //       that log rather than a diagnostic line of the program.
            // Why:  the worktree holds no Git directory this release can read, so no command there would show the
            //       words, and the line is one a person finds with `journalctl --priority=err`;
            //       `foundation/diagnostic_log.rs` answers the route.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // tracing.error({ tag: TAG, message: words, route: 'service-log' });
            // ```
            tracing::error!(
                tag = TAG,
                message = format!(
                    "the record kept at {} could not be named for the person, because {} has no Git directory this release can read: {words}",
                    aside.display(),
                    destination.display()
                )
                .as_str(),
                route = SERVICE_LOG_ROUTE
            );
        }
        Err(problem) => tracing::error!(
            tag = TAG,
            message = format!(
                "the record kept at {} could not be named for the person: {problem}",
                aside.display()
            )
            .as_str(),
            route = SERVICE_LOG_ROUTE
        ),
    }
}
