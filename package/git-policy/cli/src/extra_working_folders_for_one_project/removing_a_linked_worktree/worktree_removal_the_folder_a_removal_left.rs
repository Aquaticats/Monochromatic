//! What:
//!  The last look a removal takes at the name it removed,
//!  the folder a writer puts back there,
//!  the wrapper's own records that say which writer it is,
//!  and the words for a folder that stays.
//! Why:
//!  A removal reports success only when the folder the person named is gone;
//! a program of this wrapper may still be writing into that worktree after the add returned,
//! and a write whose own directories are made again can put the folder back after the destroy or after Git's walk.
//!  The look is made through the descriptor of the parent the removal holds,
//!  so the name is taken in that directory and never through a path another process could have pointed elsewhere;
//!  what stands there is removed by the same walk the trash uses,
//!  which refuses a volume this program did not make and follows no link,
//!  so a folder this program's own writer left goes,
//!  a folder the removal may not touch is named instead,
//!  and a folder no record of this program shows to be its writer's leftovers is kept.
//!  The records are read for the words and for the decision:
//!  the copy of a worktree's ignored state writes a journal under the repository's
//!  common directory that names the ignored roots it copies,
//!  the package state a new worktree still has relinked or filled is a work item there,
//!  and only a filling's record names the paths it fills,
//!  so a folder at the name goes only when every name in it is one a record names,
//!  and a folder no record accounts for stays and is said to be kept.
//!  Who owes the look:
//!  a removal Git performed owes it after the walk ends,
//!  and a removal this program performed answers for the name itself,
//!  because a worktree it went around a volume someone else put inside it stands by design,
//!  and its own report says so
//!  (`what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/worktree_copy_forward_the_name_a_removal_freed.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const whatStands = await theFolderARemovalLeft(request, held);
//! if (whatStands) return { incomplete: aFolderThatCameBackReport({ target, entries, whose, removal }) };
//! ```

// What:     `use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::file_operations_that_never_follow_a_link::identity_at;` imports the question what object a name in a held
//           directory leads to.
// Why:      The name is asked through the descriptor of the directory that holds it, so the answer is
//           about that directory and never about a path resolved again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { identityAt } from '../fs_beneath';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::AWriterOfOurs;` imports the record of one writer of
//           this program, and `a_folder_that_came_back_report` the words for a folder that stays.
// Why:      A folder that comes back is answered in one line that names the writer this wrapper knows,
//           and the words are one subject in the file every refusal is worded in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AWriterOfOurs, aFolderThatCameBackReport } from './worktree_remove_reports';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::{
    AWriterOfOurs,
    WhyItStayed,
    a_folder_that_came_back_report,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::a_folders_first_names;`
//           imports the one listing of a folder's top this crate cuts to one line.
// Why:      The sentence about a folder a writer put back and the sentence about a folder a failed
//           removal left read one folder the same way, so they share the one listing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aFoldersFirstNames } from './worktree_removal_a_folder_a_failed_removal_left';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::a_folders_first_names;
// What:     `use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::{Removal, remove_tree_beneath};` imports the walk that
//           removes one directory tree below a held parent, and its two answers.
// Why:      The folder that came back is removed with the walk the wrapper already trusts: it follows
//           no link, refuses a volume it did not make, and reports what it met.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Removal, removeTreeBeneath } from './worktree_trash_remove';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::{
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
// What:     `use std::ffi::OsString;` imports the owned sibling of `OsStr`: a name that owns its bytes.
//           The UTF-8 pair is `String`/`&str`, which cannot hold every name a filesystem accepts.
// Why:      The names a record says its writer writes are held beside that record while the folder at
//           the name is measured against them, so they are owned and outlive the read of the record.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — `string` there always holds text.
// ```
use std::ffi::OsString;
// What:     `use std::fs::File;` imports the owned descriptor of a directory.
// Why:      The parent directory is only borrowed by the removal, and every call here asks it, not a
//           path.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — an owned handle.
// ```
use std::fs::File;
// What:     `use std::os::unix::ffi::OsStrExt;` imports the method that reads a byte slice as an
//           operating-system string, which is how the bytes of a record's path become a name.
// Why:      A repository path a record holds is bytes, so the name at the top of it is the same bytes.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — Buffer.toString() always decodes.
// ```
use std::os::unix::ffi::OsStrExt;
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
///   a writer whose write lands between a look and the removal's own `rmdir` leaves it at the second;
///  a third look is what makes the two ends of that window (a look that finds nothing and
///   a write that arrives after it) rare enough that the words below are true when they are printed.
///   A look costs one `rmdir`-shaped attempt and waits for nothing,
///  so three of them hold no command up,
///  and a look that finds a folder no record of this program accounts for ends them at once,
///  because the writer it would wait for is then not one of ours.
///  A look is one `statx` through the held parent
///  (`linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_beneath_identity.rs`,
///  `identity_at`),
///  and a look that finds a folder a record of this program names pays the one walk of that folder
///  (`worktree_trash_remove.rs`,
///  `remove_tree_beneath`).
///  What the looks cost is measured,
///  on one `c3-16-flex` machine on 2026-12-01,
///  by `measure_what_a_look_costs_where_nothing_stands_and_where_a_folder_no_record_names_does`
///  over its `LOOK_COST_SAMPLES` samples:
///  a look at a name nothing holds took 1.843 us at the median and 125.053 us at the slowest,
///  and a look that finds a folder no record of this program names took 43.996 us at the median
///  and 469.063 us at the slowest,
///  so three looks cost under a millisecond at the median in either of those states,
///  and the slowest of those four hundred looks was 469.063 us,
///  which is under half a millisecond.
///  The third state,
///  a folder a record of this program names,
///  pays the walk of that folder and is not timed by those samples.
///  The count itself is a choice and not a measurement,
///  because the frequency it covers has no recorded measurement:
///  a control cannot time a real writer against a real destroy,
///  and the one count of a writer putting the folder back is two of eight runs,
///  whose own runs are not recorded
///  (`worktree_removal_the_folder_a_removal_left_tests.rs`).
///  The count is the owner's answer of 2026-12-02T00:06:48-05:00,
///  "Keep three looks (Recommended)",
///  in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "The count of looks a removal makes for a folder a writer put back",
///  which issue 6808 was open for.
///  What it keeps:
///  three looks,
///  taken before the removal reports the folder,
///  rather than looks until the name stays free within a deadline.
///  What it gives up,
///  in the record's own words:
///  "a writer that keeps putting the folder back is reported and not chased."
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOKS = 3;
/// ```
pub(crate) const LOOKS: u32 = 3;

/// What:
///  The records that name a worktree.
/// Why:
///  The words name the writer when this wrapper wrote,
///  and the copy and the package repair keep their records in different places under the common directory;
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
    ///  when a pending journal names that worktree,
    ///  with the names that journal says the copy writes there.
    /// Why:
    ///  A copy that is staging,
    ///  or that was cut short,
    ///  has a journal under the common directory naming the worktree it fills,
    ///  and no later command finishes it while that record stands;
    ///  the journal also holds the ignored roots it represents and every path it created,
    ///  which is the whole of what it writes at the top of the worktree,
    ///  so a folder there can be held against those names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const journal = readPendingJournals(commonDir).find((one) => one.journal.destinationRoot === target);
    /// ```
    fn the_copy(
        &self,
        target: &Path,
    ) -> Option<AWriterOfOurs> {
        let pending =
            crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::read_pending_journals(self.common_dir)
                .ok()?;
        for found in pending {
            if found.journal.destination_root != target {
                continue;
            }
            // What:     the names the journal says the copy writes at the top of the worktree.
            // Why:      the ignored roots and every path the copy recorded belong to one worktree, and
            //           the first name of each is what can stand at its root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const writes = namesOfTheTopOf([...found.journal.selectedRoots, ...found.journal.intendedEntries, ...found.journal.createdEntries.map((entry) => entry.relativePath)]);
            // ```
            let writes: Vec<OsString> = the_first_names_of(
                found
                    .journal
                    .selected_roots
                    .iter()
                    .chain(found.journal.intended_entries.iter())
                    .chain(
                        found
                            .journal
                            .created_entries
                            .iter()
                            .map(relative_path_of_installed),
                    ),
            );
            return Some(AWriterOfOurs {
                record: found.path,
                what: "the copy of this worktree's ignored state",
                ends: "that copy ends on its own when the command making it ends, and nothing copies into the worktree after it",
                writes: Some(writes),
            });
        }
        return None;
    }

    /// What:
    ///  The package state of a worktree,
    ///  when the queue still holds work for it,
    ///  with the names that work says it fills there when its record names any.
    /// Why:
    ///  The relink and the Cargo build directory of a new worktree are the service's work after the add returned,
    ///  so an item naming this worktree among the queue's states is a writer that may still run;
    ///  a filling's record names the build directory of every workspace it fills,
    ///  while a relink's record names the tools it runs and no path,
    ///  so the first can be held to the names it writes and the second cannot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const queued = [PENDING, CLAIMED, RECOVERING].flatMap((state) => entries(workDir, state)).map(decode).find((item) => item.repository === target);
    /// ```
    fn the_package_state(
        &self,
        target: &Path,
    ) -> Option<AWriterOfOurs> {
        let work: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(self.common_dir);
        for state in [
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::CLAIMED,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::RECOVERING,
        ] {
            for (name, _queued) in
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::entries_oldest_first(
                    work.as_path(),
                    state,
                )
            {
                let record: PathBuf =
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
                        work.as_path(),
                        state,
                    )
                    .join(name.as_str());
                // A record this command cannot read proves nothing either way, so the loop goes on: the
                //  words say what a record names, never a guess at one.
                let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(record.as_path())
                else {
                    continue;
                };
                let Ok(item) = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem::decode(text.as_str())
                else {
                    continue;
                };
                if item.repository != target {
                    continue;
                }
                // Only the two kinds that write into a worktree after its add returned: a removal's own
                //  queue item, a push and a review write nothing there. A filling says which build
                //  directories it fills; a relink says which tools it runs, and no name of its own.
                let (what, writes): (&'static str, Option<Vec<OsString>>) = match item.kind {
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Prewarm => (
                        "the package state of this worktree, which is still to be filled",
                        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_names_a_writer_writes::the_names_a_writer_writes(
                            &item,
                        ),
                    ),
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Relink => (
                        "the package state of this worktree, which is still to be relinked",
                        None,
                    ),
                    _ => continue,
                };
                return Some(AWriterOfOurs {
                    record,
                    what,
                    ends: "that command ends on its own, or the commit service's own stop ends it, and it writes nothing into the worktree after that",
                    writes,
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
///  The first names of a list of repository paths:
///  the bytes of each path before its first separator,
///  each name once.
/// Why:
///  A record names paths below the worktree root,
///  and what can stand at the root is the folder or file named by the first of those paths,
///  so the two are compared as names and never as whole paths;
///  one copy of a name is enough for that comparison and keeps the line short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFirstNamesOf(paths: Iterable<Uint8Array>): string[] { return [...new Set([...paths].map((path) => path.toString().split('/')[0]))]; }
/// ```
fn the_first_names_of<'a>(paths: impl Iterator<Item = &'a Vec<u8>>) -> Vec<OsString> {
    // What:     the names kept, in the order the record lists them.
    // Why:      the line prints them, so the record's own order tells a person which came first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<OsString> = Vec::new();
    for path in paths {
        let end: usize = path
            .iter()
            .position(crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::is_separator_byte)
            .unwrap_or(path.len());
        // What:     the name as the operating system spells it, which keeps every byte of the path.
        // Why:      a repository path is bytes and not text, so the name is bytes too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = Buffer.from(path).subarray(0, end);
        // ```
        let first: OsString = OsStr::from_bytes(&path[..end]).to_os_string();
        let mut seen: bool = false;
        for known in names.iter() {
            if known == &first {
                seen = true;
                break;
            }
        }
        if !seen {
            names.push(first);
        }
    }
    return names;
}

/// What:
///  Whether every name standing in the folder is one a record of this program says its own writer
///  writes at the top of this worktree.
/// Why:
///  This is the whole of what the look may take:
///  a folder whose every name the record holds is the leftovers of one of this program's writers,
///  and any other folder is somebody else's,
///  because this program exists to stop commands that discard what nobody recorded writing.
///  A folder that cannot be listed and a record that names no name both leave it where it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRecordShowsOurWriterLeftThis(folder: string, writer?: AWriterOfOurs): boolean;
/// ```
fn a_record_shows_our_writer_left_this(
    folder: &Path,
    writer: Option<&AWriterOfOurs>,
) -> bool {
    let Some(found) = writer else {
        return false;
    };
    let Some(writes) = found.writes.as_ref() else {
        return false;
    };
    // What:     the names standing in the folder.
    // Why:      a folder this command may not read proves nothing about its names, so it is kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listing: fs.Dir; try { listing = fs.readdirSync(folder, { withFileTypes: true }); } catch { return false; }
    // ```
    let listing = match std::fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(_unreadable) => return false,
    };
    // What:     how many names stand in the folder.
    // Why:      a folder holding nothing is no evidence of a write this program made, so it is kept
    //           even where a record names the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let standing = 0;
    // ```
    let mut standing: usize = 0;
    for entry in listing.flatten() {
        standing = standing.saturating_add(1);
        let mut named: bool = false;
        for known in writes.iter() {
            if known == &entry.file_name() {
                named = true;
                break;
            }
        }
        if !named {
            return false;
        }
    }
    return standing > 0;
}

/// What:
///  Whether the name a removal removed is free of the folder a writer put back,
///  taking what a record of this program shows its own writer left
///  and keeping everything else,
///  and saying what it met.
/// Why:
///  The removal promises a folder that is gone,
///  and this is the one place that answer is checked and made true:
///  a folder that came back after the destroy or after Git's walk and that a record of this program
///  accounts for is taken by the walk above,
///  a folder no record accounts for stays because this program's own reason to exist is that a command
///  never discards what nothing proves it wrote,
///  and the words say which of the two happened and why.
///  Nothing here changes the registration,
///  the volumes below the worktree or the trash's records:
///  it acts on one name in the directory the removal already holds,
///  which is the name the person asked to be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = theFolderALookFinds({ parent, parentPath, name, records }); // undefined when the name is free
/// ```
pub(crate) fn the_folder_a_look_finds(
    parent: &File,
    native_parent_path: &Path,
    name: &OsStr,
    records: &dyn TheRecordsThatNameAWorktree,
) -> Option<String> {
    let folder: PathBuf = native_parent_path.join(name);
    // What:     why the folder stood when the looks were over, which the words say.
    // Why:      a folder this program's own writer left and the walk refused is one thing to report,
    //           and a folder no record accounts for is another, and the person acts differently on
    //           each of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stayed: WhyItStayed = { kind: 'not-shown-to-be-ours' };
    // ```
    let mut stayed: WhyItStayed = WhyItStayed::NotShownToBeOurs;
    // What:     the writer this program's records name for the worktree, read once and once only.
    // Why:      the words and the decision have to rest on the same reading, and a record that ends
    //           between them would otherwise leave a line saying no record names what this command
    //           kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let writer: AWriterOfOurs | undefined;
    // let read = false;
    // ```
    let mut writer: Option<AWriterOfOurs> = None;
    let mut read: bool = false;
    for _look in 0..LOOKS {
        // The name is asked through the held parent: a `NotFound` here is the promise kept.
        match identity_at(parent, name) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
            Err(error) => {
                stayed = WhyItStayed::TheLookCouldNotTakeIt(format!(
                    "{} cannot be examined ({error})",
                    folder.display()
                ));
                continue;
            }
            Ok(_identity) => {}
        }
        // What:     the record of this program's own writer there, read the first time a look finds
        //           something standing.
        // Why:      a removal that ends with the name free pays for no record read at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!read) { writer = records.writerFor(folder); read = true; }
        // ```
        if !read {
            writer = records.writer_for(folder.as_path());
            read = true;
        }
        // What:     whether that record shows the folder to be what its writer left there.
        // Why:      a folder no record accounts for belongs to somebody else, and the look takes only what
        //           this program can show that it wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shown = aRecordShowsOurWriterLeftThis(folder, writer);
        // ```
        let shown: bool = a_record_shows_our_writer_left_this(folder.as_path(), writer.as_ref());
        if !shown {
            stayed = WhyItStayed::NotShownToBeOurs;
            break;
        }
        // What:     the walk's answer for the name that stands there.
        // Why:      the answer is one of removed or absent, or the reason it may not be removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removal = removeTreeBeneath(nativeParentPath, parent, name, undefined);
        // ```
        match remove_tree_beneath(native_parent_path, parent, name, None) {
            Ok(Removal::Removed | Removal::Absent) => stayed = WhyItStayed::NotShownToBeOurs,
            Err(reason) => stayed = WhyItStayed::TheLookCouldNotTakeIt(reason),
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
    let (names, more): (Vec<String>, bool) = a_folders_first_names(folder.as_path());
    return Some(a_folder_that_came_back_report(
        folder.as_path(),
        names.as_slice(),
        more,
        writer,
        &stayed,
    ));
}

/// What:
///  The one call a run makes that holds no descriptor of the directory that holds the worktree,
///  from the path the person named.
/// Why:
///  The removal holds the parent open and the settled run does not,
///  so the two callers differ in the descriptor they have and not in what they ask;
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
    let parent: File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(parent_path) {
        Ok(opened) => opened,
        // A parent that is gone took the name with it, so nothing is left there.
        Err(_gone) => return None,
    };
    // The path the words print is the one the person's command named, never the descriptor this call
    // holds: `/proc/self/fd/<n>` is nothing they typed and nothing a later command could use.
    return the_folder_a_look_finds(&parent, parent_path, name, records);
}

/// What:
///  The ending a finished removal gets when a program of this wrapper put the folder back at the name it freed.
/// Why:
///  The promise of the command is checked in one place whoever performs the pass,
///  so a removal that emptied or destroyed the worktree reports the same words for the folder a writer left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = aFolderARemovalLeftKeepsItUnfinished({ held, registration, request }); // Incomplete | undefined
/// ```
pub(crate) fn a_folder_a_removal_left_keeps_it_unfinished(
    held: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held,
    registration: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration,
    request: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest<'_>,
) -> Option<crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome>{
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::forget_destroy(
        request.common_dir,
        registration.id.as_os_str(),
    );
    let records: TheRecordsPresent<'_> = TheRecordsPresent {
        common_dir: request.common_dir,
    };
    let report: String = the_folder_a_look_finds(
        &held.parent,
        held.parent_path.as_path(),
        held.name.as_os_str(),
        &records,
    )?;
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::TAG,
        report.as_str(),
    );
    return Some(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome::Incomplete(report));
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
    held: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held,
    registration: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration,
    request: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest<'_>,
    marked: bool,
) -> crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome{
    if let Some(outcome) = a_folder_a_removal_left_keeps_it_unfinished(held, registration, request)
    {
        return outcome;
    }
    // The files went in this command, not in a later round of the commit service, so the ending says
    // which of the two happened: the hand-over's line promises a delete on this path that nobody will
    // make.
    return match marked {
        true => crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome::DestroyedInPlace,
        false => crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome::Removed,
    };
}

/// What:
///  The relative path an installed entry wrote.
/// Why:
///  `the_first_names_of` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativePathOfInstalled(entry: InstalledPath): string { return entry.relativePath; }
/// ```
fn relative_path_of_installed(
    entry: &crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_entry::InstalledPath
) -> &Vec<u8> {
    return &entry.relative_path;
}

/// Controls of the folder a removal left stay out of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "worktree_removal_the_folder_a_removal_left_tests.rs"]
mod tests;
