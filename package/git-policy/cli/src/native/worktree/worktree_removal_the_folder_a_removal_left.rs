//! What:
//!  The last look a removal takes at the name it removed,
//!  the folder a writer puts back there,
//!  the wrapper's own records that say which writer it is,
//!  and the words for a folder that stays.
//! Why:
//!  A removal reports success only when the folder the person named is gone;
//! a program of this wrapper may still be writing into that worktree after
//!  the add returned,
//! and a write whose own directories are made again can put the folder back after
//!  the destroy or after Git's walk.
//!  The look is made through the descriptor of the parent the removal holds,
//!  so the name is taken in that directory and never through a path another process could
//!  have pointed elsewhere;
//!  what stands there is removed by the same walk the trash uses,
//!  which refuses a
//!  volume this program did not make and follows no link,
//!  so a folder that came back once goes and a folder the removal may not touch is
//!  named instead.
//!  The records are read only for the words:
//!  the copy of a worktree's ignored state writes a journal under the repository's
//!  common directory,
//!  and the package state a new worktree still has relinked or filled is a work item
//!  there,
//!  so the one line names what wrote into the folder instead of saying that
//!  something did.
//!  Who owes the look:
//!  a removal Git performed owes it after the walk ends,
//!  and a removal this program performed answers for the name itself,
//!  because a worktree it went around a volume someone else put inside it stands by design,
//!  and its own report says so
//!  (`worktree_copying/worktree_copy_forward_the_name_a_removal_freed.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const whatStands = await theFolderARemovalLeft(request, held);
//! if (whatStands) return { incomplete: aFolderThatCameBackReport({ target, entries, whose, removal }) };
//! ```

// What:     `use crate::fs_beneath::identity_at;` imports the question what object a name in a held
//           directory leads to.
// Why:      The name is asked through the descriptor of the directory that holds it, so the answer is
//           about that directory and never about a path resolved again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { identityAt } from '../fs_beneath';
// ```
use crate::fs_beneath::identity_at;
// What:     `use crate::worktree_remove_reports::AWriterOfOurs;` imports the record of one writer of
//           this program, and `a_folder_that_came_back_report` the words for a folder that stays.
// Why:      A folder that comes back is answered in one line that names the writer this wrapper knows,
//           and the words are one subject in the file every refusal is worded in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AWriterOfOurs, aFolderThatCameBackReport } from './worktree_remove_reports';
// ```
use crate::worktree_remove_reports::{
    AWriterOfOurs,
    a_folder_that_came_back_report,
};
// What:     `use crate::worktree_trash_remove::{Removal, remove_tree_beneath};` imports the walk that
//           removes one directory tree below a held parent, and its two answers.
// Why:      The folder that came back is removed with the walk the wrapper already trusts: it follows
//           no link, refuses a volume it did not make, and reports what it met.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Removal, removeTreeBeneath } from './worktree_trash_remove';
// ```
use crate::worktree_trash_remove::{
    Removal,
    remove_tree_beneath,
};
// What:     `use std::ffi::OsStr;` imports a borrowed operating-system string, which is what a name in
//           a directory is. Its owned sibling is `OsString`; the UTF-8 pair is `&str`/`String`.
// Why:      The name is borrowed from the record the removal already holds, so no copy is made.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — the name type of a path segment, which need not be text.
// ```
use std::ffi::OsStr;
// What:     `use std::fs::File;` imports the owned descriptor of a directory.
// Why:      The parent directory is only borrowed by the removal, and every call here asks it, not a
//           path.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — an owned handle.
// ```
use std::fs::File;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      The folder's path is built from the parent the removal holds, which makes an owned path.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How many times the removal looks at the name it removed and takes what stands there.
/// Why:
///   A writer whose write has ended leaves the folder at the first look and the removal takes it;
///   a writer whose write lands between a look and the removal's own `rmdir` leaves it at the
///   second;
///  a third look is what makes the two ends of that window (a look that finds nothing and
///   a write that arrives after it) rare enough that the words for a folder that stays are true
///   when they are printed.
///  A look is one `statx` through the held parent,
///  and a look that finds a folder pays the one walk of that folder,
///  so a look holds no command up,
///  and neither do three of them
///  (`subvolume/fs_beneath_identity.rs`,
///  `identity_at`;
///  `worktree_trash_remove.rs`,
///  `remove_tree_beneath`).
///  What the looks cost is measured,
///  on one `c3-16-flex` machine on 2026-12-01,
///  by `measure_what_a_look_costs_where_nothing_stands_and_where_the_folder_does`
///  over its `LOOK_COST_SAMPLES` samples:
///  a look at a name nothing holds took 1.173 us at the median and 85.968 us at the slowest,
///  and a look that finds the folder a writer left and takes it took 283.485 us at the median
///  and 589.011 us at the slowest,
///  so three looks cost under a millisecond at the median even when each finds a writer's work.
///  The count itself is a choice and not a measurement,
///  because the frequency it covers has no recorded measurement:
///  a control cannot time a real writer against a real destroy,
///  and the one count of a writer putting the folder back is two of eight runs,
///  whose own runs are not recorded
///  (`worktree_removal_the_folder_a_removal_left_tests.rs`).
///  Whether three is the count to ship,
///  and whether the look should keep taking the name until it stays free or a deadline passes,
///  is the owner's to decide,
///  and issue 6808 holds the question;
///  no record of this repository decides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOKS = 3;
/// ```
pub(crate) const LOOKS: u32 = 3;

/// What:
///  The names of what a folder holds at its top,
///  at most as many as the words name.
/// Why:
///  A person reading the line needs to know what wrote there rather than that something did,
///  and the first names of the folder are what tells a copy of an ignored `node_modules` from
///  something else;
///  the listing reads the top only,
///  follows no link,
///  and counts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstEntries(folder: string): { names: string[]; more: boolean };
/// ```
fn first_entries(folder: &Path) -> (Vec<String>, bool) {
    // What:     the names kept, which the words print in one list.
    // Why:      a folder of thousands of entries is one line, so the count of names is the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    // What:     the listing of the folder, which a folder this process may not read answers as none.
    // Why:      the words are worth less than the removal, so an unreadable listing is no failure here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = fs.readdirSync(folder, { withFileTypes: true }); // throws -> []
    // ```
    let listing = match std::fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(_unreadable) => return (names, false),
    };
    // What:     the count of names the words name before they say "and more".
    // Why:      one line stays one line, whatever a writer left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const NAMED = 3;
    // ```
    const NAMED: usize = 3;
    for entry in listing.flatten() {
        if names.len() == NAMED {
            return (names, true);
        }
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    return (names, false);
}

/// What:
///  The records that name a worktree.
/// Why:
///  The words name the writer when this wrapper wrote,
///  and the copy and the package repair keep their
///  records in different places under the common directory;
///  a control answers this trait with its own record rather than writing a journal or queueing work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheRecordsThatNameAWorktree { writerFor(target: string): AWriterOfOurs | undefined }
/// ```
pub(crate) trait TheRecordsThatNameAWorktree {
    /// The record this wrapper keeps about a write into `target`,
    /// when it keeps one.
    fn writer_for(
        &self,
        target: &Path,
    ) -> Option<AWriterOfOurs>;
}

/// What:
///  The records of one repository,
///  read as they are.
/// Why:
///  The copy's journal and the package state's work item are the two writes this wrapper makes into a
///  worktree after its add returned,
///  and both live under the common directory the removal already knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records: TheRecordsThatNameAWorktree = presentRecords(commonDir);
/// ```
pub(crate) struct TheRecordsPresent<'a> {
    /// The common Git directory of the repository the removal runs in.
    pub(crate) common_dir: &'a Path,
}

impl TheRecordsPresent<'_> {
    /// What:
    ///  The copy of a worktree's ignored state,
    ///  when a pending journal names that worktree.
    /// Why:
    ///  A copy that is staging,
    ///  or that was cut short,
    ///  has a journal under the common directory
    ///  naming the worktree it fills,
    ///  and no later command finishes it while that record stands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const journal = readPendingJournals(commonDir).find((one) => one.journal.destinationRoot === target);
    /// ```
    fn the_copy(
        &self,
        target: &Path,
    ) -> Option<AWriterOfOurs> {
        let pending = crate::worktree_copy_journal::read_pending_journals(self.common_dir).ok()?;
        for found in pending {
            if found.journal.destination_root != target {
                continue;
            }
            return Some(AWriterOfOurs {
                record: found.path,
                what: "the copy of this worktree's ignored state",
                ends: "that copy ends on its own when the command making it ends, and nothing copies into the worktree after it",
            });
        }
        return None;
    }

    /// What:
    ///  The package state of a worktree,
    ///  when the queue still holds work for it.
    /// Why:
    ///  The relink and the Cargo build directory of a new worktree are the service's work after the
    ///  add returned,
    ///  so an item naming this worktree among the queue's states is a writer that may still run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const queued = [PENDING, CLAIMED, RECOVERING].flatMap((state) => entries(workDir, state)).map(decode).find((item) => item.repository === target);
    /// ```
    fn the_package_state(
        &self,
        target: &Path,
    ) -> Option<AWriterOfOurs> {
        let work: PathBuf =
            crate::service_work_handlers_replanning_and_acceptance::work_directory(self.common_dir);
        for state in [
            crate::work_item::PENDING,
            crate::work_item::CLAIMED,
            crate::work_item::RECOVERING,
        ] {
            for (name, _queued) in crate::work_item::entries_oldest_first(work.as_path(), state) {
                let record: PathBuf =
                    crate::work_item::state_directory(work.as_path(), state).join(name.as_str());
                // A record this command cannot read proves nothing either way, so the loop goes on: the
                //  words say what a record names, never a guess at one.
                let Ok(text) = crate::plain_file::read_plain_text(record.as_path()) else {
                    continue;
                };
                let Ok(item) = crate::work_item::WorkItem::decode(text.as_str()) else {
                    continue;
                };
                if item.repository != target {
                    continue;
                }
                // Only the two kinds that write into a worktree after its add returned: a removal's own
                //  queue item, a push and a review write nothing there.
                let what: &'static str = match item.kind {
                    crate::work_item::WorkKind::Relink => {
                        "the package state of this worktree, which is still to be relinked"
                    }
                    crate::work_item::WorkKind::Prewarm => {
                        "the Cargo build directory of this worktree, which is still to be filled"
                    }
                    _ => continue,
                };
                return Some(AWriterOfOurs {
                    record,
                    what,
                    ends: "that command ends on its own, or the commit service's own stop ends it, and it writes nothing into the worktree after that",
                });
            }
        }
        return None;
    }
}

impl TheRecordsThatNameAWorktree for TheRecordsPresent<'_> {
    fn writer_for(
        &self,
        target: &Path,
    ) -> Option<AWriterOfOurs> {
        return match self.the_copy(target) {
            Some(copy) => Some(copy),
            None => self.the_package_state(target),
        };
    }
}

/// What:
///  Whether the name a removal removed is free of the folder a writer put back,
///  taking what stands there and saying what it met when it cannot.
/// Why:
///  The removal promises a folder that is gone,
///  and this is the one place that answer is checked and
///  made true:
///  a folder that came back after the destroy or after Git's walk is taken by the walk above,
///  and a folder that a writer keeps putting back,
///  or that this walk may not touch,
///  is answered with
///  the reason the words need.
///  Nothing here changes the registration,
///  the volumes below the worktree or the trash's records:
///  it acts on one name in the directory the removal already holds,
///  which is the name the person asked
///  to be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = theFolderALeftLookFinds({ parent, parentPath, name, records }); // undefined when the name is free
/// ```
pub(crate) fn the_folder_a_look_finds(
    parent: &File,
    native_parent_path: &Path,
    name: &OsStr,
    records: &dyn TheRecordsThatNameAWorktree,
) -> Option<String> {
    let folder: PathBuf = native_parent_path.join(name);
    // What:     the last reason the walk gave, which the words quote when the folder stays.
    // Why:      a walk that refuses says what it met (a link, a volume of its own, a name that leads to
    //           another object), and that answer is what the person has to act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refused: string | undefined;
    // ```
    let mut refused: Option<String> = None;
    for _look in 0..LOOKS {
        // The name is asked through the held parent: a `NotFound` here is the promise kept.
        match identity_at(parent, name) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
            Err(error) => {
                refused = Some(format!("{} cannot be examined ({error})", folder.display()));
                continue;
            }
            Ok(_identity) => {}
        }
        // What:     the walk's answer for the name that stands there.
        // Why:      the answer is one of removed or absent, or the reason it may not be removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removal = removeTreeBeneath(nativeParentPath, parent, name, undefined);
        // ```
        match remove_tree_beneath(native_parent_path, parent, name, None) {
            Ok(Removal::Removed | Removal::Absent) => refused = None,
            Err(reason) => refused = Some(reason),
        }
    }
    // One look more, so the words are only printed when the folder is really still there.
    match identity_at(parent, name) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            return Some(format!("{} cannot be examined ({error})", folder.display()));
        }
        Ok(_identity) => {}
    }
    let (names, more): (Vec<String>, bool) = first_entries(folder.as_path());
    return Some(a_folder_that_came_back_report(
        folder.as_path(),
        names.as_slice(),
        more,
        records.writer_for(folder.as_path()),
        refused.as_deref(),
    ));
}

/// What:
///  The one call a run makes that holds no descriptor of the directory that holds the worktree,
///  from the path the person named.
/// Why:
///  The removal holds the parent open and the settled run does not,
///  so the two callers differ in the
///  descriptor they have and not in what they ask;
///  the walk needs a held parent,
///  which this call opens for itself and closes again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = theFolderARemovalLeft(target, records); // undefined when the folder is gone
/// ```
pub(crate) fn the_folder_a_removal_left(
    target: &Path,
    records: &dyn TheRecordsThatNameAWorktree,
) -> Option<String> {
    let parent_path: &Path = target.parent()?;
    let name: &OsStr = target.file_name()?;
    // What:     the directory that holds the worktree, held open for the length of this call.
    // Why:      the walk takes a descriptor and never a path, so the name is read in the directory that
    //           holds it as this call found it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = fs.openSync(parentPath, fs.constants.O_DIRECTORY | fs.constants.O_NOFOLLOW);
    // ```
    let parent: File = match crate::fs_beneath::open_root(parent_path) {
        Ok(opened) => opened,
        // A parent that is gone took the name with it, so nothing is left there.
        Err(_gone) => return None,
    };
    // The path the words print is the one the person's command named, never the descriptor this call
    // holds: `/proc/self/fd/<n>` is nothing they typed and nothing a later command could use.
    return the_folder_a_look_finds(&parent, parent_path, name, records);
}

/// What:
///  How a removal of a subvolume worktree ends once the registration is cleared:
///  the destroy's record forgotten,
///  the name it freed proved free of a folder a writer put back,
///  and the ending this command reports.
/// Why:
///  The promise of the command is checked in one place whoever performs the pass,
///  and the removal's own steps are already at the length a reader keeps in mind,
///  so the check
///  and its two endings sit here with the look they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = theEndingOfAFinishedRemoval({ held, registration, request, marked }); // Removed | DestroyedInPlace | Incomplete
/// ```
pub(crate) fn the_ending_of_a_finished_removal(
    held: &crate::worktree_removal_holds_the_worktree::Held,
    registration: &crate::worktree_remove_registry::Registration,
    request: &crate::worktree_remove_request_and_last_look::RemoveRequest<'_>,
    marked: bool,
) -> crate::worktree_remove_outcome::RemoveOutcome {
    crate::worktree_removal_interrupted_destroy::forget_destroy(
        request.common_dir,
        registration.id.as_os_str(),
    );
    let records: TheRecordsPresent<'_> = TheRecordsPresent {
        common_dir: request.common_dir,
    };
    if let Some(report) = the_folder_a_look_finds(
        &held.parent,
        held.parent_path.as_path(),
        held.name.as_os_str(),
        &records,
    ) {
        crate::diagnostic_log::warn(
            crate::worktree_remove_request_and_last_look::TAG,
            report.as_str(),
        );
        return crate::worktree_remove_outcome::RemoveOutcome::Incomplete(report);
    }
    // The files went in this command, not in a later round of the commit service, so the ending says
    // which of the two happened: the hand-over's line promises a delete on this path that nobody will
    // make.
    return match marked {
        true => crate::worktree_remove_outcome::RemoveOutcome::DestroyedInPlace,
        false => crate::worktree_remove_outcome::RemoveOutcome::Removed,
    };
}

/// Controls of the folder a removal left stay out of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "worktree_removal_the_folder_a_removal_left_tests.rs"]
mod tests;
