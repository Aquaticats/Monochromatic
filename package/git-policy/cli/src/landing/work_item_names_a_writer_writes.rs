//! What:
//!  The names one queued item says its writer writes at the top of a worktree,
//!  or nothing when the item's record names its writer and no path.
//! Why:
//!  A removal that freed a name may find a folder there,
//!  and it takes such a folder only when a record of this program,
//!  read at `worktree/worktree_removal_the_folder_a_removal_left.rs`,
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

// What:     `use crate::landing::work_item_record::WorkItem;` imports the record of one queued item.
// Why:      The answer is about one item, and this file is below the facade that re-exports it, so it
//           names the record's own module and stands in no loop with that facade.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorkItem } from './work_item_record';
// ```
use crate::landing::work_item_record::WorkItem;
// What:     `use crate::landing::work_item_kinds_and_their_names::WorkKind;` imports the kind that picks which
//           payload grammar an item carries.
// Why:      The kind is what decides whether the record names any path at all, and it is read from the
//           module that writes the kinds' names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WorkKind } from './work_item_kinds_and_their_names';
// ```
use crate::landing::work_item_kinds_and_their_names::WorkKind;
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
    PathBuf,
};

/// What:
///  One workspace whose build state the service fills or cleans:
/// the workspace to ask Cargo about,
/// where the builds worth keeping come from,
/// the new worktree's build directory,
/// the members whose own artifacts must not be carried,
/// and whether the add already moved the worktree's own copied state into the filling's staging name.
/// Why:
///   The facts are what the add already read from `cargo metadata`,
/// so the service runs no metadata read of its own,
/// and the record says exactly what the add would have done.
/// An entry the add staged itself carries no source directory:
/// the state to clean is the worktree's own copy,
/// moved aside in one rename before the add answered so that no build could trust it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrewarmEntry = { root: string; from?: string; to: string; members: string[]; stagedIn?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrewarmEntry {
    /// The workspace root in the new worktree,
    /// where the clean runs.
    pub root: PathBuf,
    /// The source workspace's build directory,
    /// which holds the dependency builds worth keeping;
    /// nothing for an entry the add staged itself.
    pub from: Option<PathBuf>,
    /// The new worktree's build directory,
    /// which does not exist yet.
    pub to: PathBuf,
    /// The package names the clean removes from the copy.
    pub members: Vec<String>,
    /// Where the add moved the worktree's own copied build state before it answered,
    /// or nothing when the filling clones one from `from` instead.
    ///
    /// The path lies beside the build directory it takes,
    /// inside the worktree:
    /// btrfs refuses to rename a directory out of a worktree that is a subvolume (`EXDEV`),
    /// and the repository's `info/exclude` names the staging patterns so the person's `git status`
    /// and `git add -A` never see them.
    pub staged_in: Option<PathBuf>,
}

/// What:
///  One text field of a prewarm record's payload,
/// or nothing when it is missing or is not text.
/// Why:
///   A record written by another release,
/// or damaged,
/// must be refused rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textField = (value, name) => typeof value?.[name] === 'string' ? value[name] : undefined;
/// ```
fn text_field(
    entry: &serde_json::Value,
    name: &str,
) -> Option<PathBuf> {
    return entry
        .get(name)
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from);
}

/// What:
///  The entries a prewarm record carries.
/// Why:
///   A payload that is not the JSON array `encode` writes is refused,
/// and so is an entry missing a field or carrying no member:
/// there would be nothing to clean,
/// and cleaning nothing would leave the source's own artifacts in the copy.
///
/// # Errors
///
/// Text that is not the array,
/// and an entry whose fields do not say where and what to clean.
pub fn decode(payload: &str) -> Result<Vec<PrewarmEntry>, String> {
    let parsed: serde_json::Value = match serde_json::from_str(payload) {
        Ok(value) => value,
        Err(error) => return Err(format!("the prewarm payload is not JSON ({error})")),
    };
    let Some(list) = parsed.as_array() else {
        return Err(String::from(
            "the prewarm payload is not a list of workspaces",
        ));
    };
    let mut entries: Vec<PrewarmEntry> = Vec::with_capacity(list.len());
    for value in list {
        let (Some(root), Some(to)) = (text_field(value, "root"), text_field(value, "to")) else {
            return Err(String::from(
                "a prewarm entry names no workspace or no destination",
            ));
        };
        let staged_in: Option<PathBuf> = text_field(value, "stagedIn");
        let from: Option<PathBuf> = text_field(value, "from");
        // An entry says where the builds come from, or where the add staged the worktree's own state, and never both:
        // the two are clean-ups of different directories, and a payload that claims both cannot be acted on.
        match (staged_in.is_some(), from.is_some()) {
            (false, false) => {
                return Err(String::from(
                    "a prewarm entry names no source directory to clone",
                ));
            }
            (true, true) => {
                return Err(String::from(
                    "a prewarm entry both stages the worktree's own state and names a source directory",
                ));
            }
            _ => {}
        }
        let Some(members) = value.get("members").and_then(serde_json::Value::as_array) else {
            return Err(String::from("a prewarm entry names no members"));
        };
        let names: Vec<String> = members
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(String::from)
            .collect();
        if names.len() != members.len() || names.is_empty() {
            return Err(String::from("a prewarm entry names no members"));
        }
        entries.push(PrewarmEntry {
            root,
            from,
            to,
            members: names,
            staged_in,
        });
    }
    if entries.is_empty() {
        return Err(String::from("the prewarm payload names no workspaces"));
    }
    return Ok(entries);
}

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
            if !names.iter().any(|known: &OsString| {
                return known == first;
            }) {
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
