//! What:
//!  The names one queued item says its writer writes at the top of a worktree,
//!  or nothing when the item's record names its writer and no path.
//! Why:
//!  A removal that freed a name may find a folder there,
//!  and it takes such a folder only when a record of this program,
//!  read at `extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_removal_the_folder_a_removal_left.rs`,
//!  says that its own writer wrote every name in it;
//!  a filling's record names each build directory it fills,
//!  and each staging name it moves the worktree's own state into,
//!  while a relink's record names the tools it runs and no path at all.
//!  The question is the kind's own because the payload's grammar is:
//!  the queue stores one text field per kind and only that kind's decoder reads it,
//!  so a reader outside this folder could hold a filling's text to a relink's grammar.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = theNamesAWriterWrites(item); // ['target'] | undefined
//! ```

// What:     `use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;` imports the record of one queued item.
// Why:      The answer is about one item, and this file is below the facade that re-exports it, so it
//           names the record's own module and stands in no loop with that facade.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorkItem } from './work_item_record';
// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
// What:     `use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;` imports the kind that picks which
//           payload grammar an item carries.
// Why:      The kind is what decides whether the record names any path at all, and it is read from the
//           module that writes the kinds' names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WorkKind } from './work_item_kinds_and_their_names';
// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
// What:     `use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::{PrewarmEntry, decode};` imports the repair's own entry
//           and the reading of a filling's payload, which the library the split gives the repair owns.
// Why:      The record's grammar is the repair's, so a reader of a filling's payload takes the repair's own reader
//           and the types it answers with, and this program file names the library file for them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type PrewarmEntry, decode } from '../repair/package_repair_prewarm_entry';
// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::{
    PrewarmEntry,
    decode,
};
// What:     `use std::ffi::OsString;` imports an owned name that keeps every byte a filesystem
//           accepts. Its borrowed sibling is `&OsStr`; the UTF-8 pair is `String`/`&str`.
// Why:      The names are compared with what a folder holds, whose names need not be text.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — `string` there always holds text.
// ```
use std::ffi::OsString;
// What:     `use std::path::{Component, Path};` imports the borrowed path type and one path's parts;
//           the first name of a path is its first ordinary component. The owned sibling is `PathBuf`,
//           and the text pair is `&str`/`String`, which cannot hold every path.
// Why:      A record's path is read as components, so the name at the top of it is a name and not the
//           text of a path.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::{
    Component,
    Path,
};

/// What:
///  The names one item's record says its writer writes at the top of the worktree it names,
///  or nothing when the record names no path.
/// Why:
///  A removal takes a folder at a freed name only when every name in it is one of these,
///  so an item whose record names no path keeps the folder where it stands.
///  A payload this build cannot read,
///  and an item of a kind that writes nothing into a worktree,
///  answer nothing as well:
///  a record this command cannot read proves nothing either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamesAWriterWrites(item: WorkItem): string[] | undefined;
/// ```
pub(crate) fn the_names_a_writer_writes(item: &WorkItem) -> Option<Vec<OsString>> {
    return match item.kind {
        WorkKind::Prewarm => the_names_a_filling_fills(item),
        _ => None,
    };
}

/// What:
///  The names a filling's record says it fills,
///  as the first name below the worktree the record names.
/// Why:
///  A filling writes each workspace's build directory,
///  and the staging name it moved the worktree's own state into,
///  and a path of either that lies outside the worktree,
///  or names the worktree's root itself,
///  says nothing about what stands at that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamesAFillingFills(item: WorkItem): string[] | undefined;
/// ```
fn the_names_a_filling_fills(item: &WorkItem) -> Option<Vec<OsString>> {
    // What:     the workspaces the filling's payload names.
    // Why:      a payload this build cannot read proves nothing about the worktree, so it answers
    //           nothing rather than an empty list, which would say the writer writes no name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: PrewarmEntry[] = decode(item.parent); // throws -> undefined
    // ```
    let entries: Vec<PrewarmEntry> = match decode(item.parent.as_str()) {
        Ok(decoded) => decoded,
        Err(_unreadable) => return None,
    };
    // What:     the names kept, in the order the record lists its workspaces.
    // Why:      the line a person reads prints them, so the record's own order tells which came first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<OsString> = Vec::new();
    for entry in entries {
        // What:     the build directory and the staging name one workspace's entry names.
        // Why:      both stand inside the worktree the item names, and both are what the filling
        //           writes there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const written = [entry.to, ...(entry.stagedIn === undefined ? [] : [entry.stagedIn])];
        // ```
        let mut written: Vec<&Path> = vec![entry.to.as_path()];
        if let Some(staged) = entry.staged_in.as_deref() {
            written.push(staged);
        }
        for path in written {
            // What:     the part of the record's path below the worktree, when it lies in it at all.
            // Why:      a build directory the machine holds elsewhere is no name at this root, and the
            //           record says nothing about this root by naming it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relative: PathBuf = path.stripPrefix(item.repository) ?? continue;
            // ```
            let Ok(relative) = path.strip_prefix(item.repository.as_path()) else {
                continue;
            };
            // What:     the first name of that path below the root.
            // Why:      only a name at the top of the worktree can stand at the name a removal freed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const first = relative.split('/')[0];
            // ```
            let Some(Component::Normal(first)) = relative.components().next() else {
                continue;
            };
            let mut already_named: bool = false;
            for known in &names {
                if known == first {
                    already_named = true;
                    break;
                }
            }
            if !already_named {
                names.push(first.to_os_string());
            }
        }
    }
    return Some(names);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "work_item_names_a_writer_writes_tests.rs"]
mod tests;
