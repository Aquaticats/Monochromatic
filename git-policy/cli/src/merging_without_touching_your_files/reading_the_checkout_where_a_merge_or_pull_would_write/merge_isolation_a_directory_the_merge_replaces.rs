//! What:
//!  A directory standing where the merge puts a file,
//! a file standing where the merge needs a directory,
//! and the words that stop the merge before anything is written.
//! Why:
//!   Git's own update of the checkout replaces such a directory with the merge's file,
//! and everything in it goes with it:
//! measured,
//! an untracked `a.txt/nested/file.txt` was gone after a merge that added `a.txt`,
//! and so was a *staged* `a.txt/nested/file.txt`,
//! with its index entry,
//! after a merge the wrapper reported as made.
//!  Nothing in the carry can hold a directory:
//! a capture refuses one,
//! and the merge's file and the person's directory cannot both stand at the same path.
//!  So the merge stops before the first byte is written,
//! and says which directory holds what for the person (`SPEC.md`,
//! "Merges and commits never fail",
//! "A merge whose paths hold the person's own work carries it forward",
//! and the owner's rule "never discard user data").
//!  A file below it that the merge deletes is the branch's own by its path,
//! so the directory is judged again by what those files hold:
//! a person's edit or staged entry there is theirs,
//! and the merge stops for it too rather than deleting it with the directory.
//!  That is the answer the recovery of a killed merge already gives such a directory,
//! so a directory the merge meets now is judged the same way before the merge runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const inTheWay = aDirectoryTheMergeWouldReplace(context, root, head, target, touched);
//! if (inTheWay) return refused(1, theLine(reference, inTheWay));
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Whether the files below a directory standing where the merge puts a file are the branch's own.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_a_directory_the_branch_explains::the_directory_holds_only_what_the_merge_deletes;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::{
    changes_between,
    path_argument,
    run_bytes_awaiting,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::{
    Change,
    worktree_path,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::listed;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
/// Every directory on the way to a path of the merge,
/// each once.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::with_ancestors;
/// The merge's own paths,
/// looked up by name.
use std::collections::BTreeSet;
/// `OsString` spells a path Git reads as bytes that need not be text.
use std::ffi::OsString;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A non-directory entry standing where the merge needs a directory.
/// Why:
///   Git removes a file standing at a parent of a path it writes,
/// and the merge's diff names only the path written below it,
/// so the file would be lost with no path of the merge to carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = aFileTheMergeWouldReplace(root, touched);
/// ```
pub(crate) fn a_file_the_merge_would_replace(
    root: &Path,
    touched: &[Vec<u8>],
) -> Option<Vec<u8>> {
    return files_where_the_merge_needs_a_directory(root, touched)
        .into_iter()
        .next();
}

/// What:
///  Every directory on the way to a path of the merge that the worktree holds as something else,
/// in the order of their names,
/// without the paths the merge itself writes or deletes.
/// Why:
///   A large merge names thousands of paths below a few directories,
/// so each directory is looked at once and the merge's own paths are looked up in a set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = new Set(touched);
/// return withAncestors(touched).filter((path) => !own.has(path) && standsAndIsNoDirectory(join(root, path)));
/// ```
pub(crate) fn files_where_the_merge_needs_a_directory(
    root: &Path,
    touched: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    let own: BTreeSet<&[u8]> = touched.iter().map(Vec::as_slice).collect();
    let mut found: Vec<Vec<u8>> = Vec::new();
    for path in with_ancestors(touched) {
        if own.contains(path.as_slice()) {
            continue;
        }
        let location: PathBuf = worktree_path(root, path.as_slice());
        // A path the worktree holds as a file, link or other non-directory is replaced by the directory the merge needs.
        if let Ok(standing) = std::fs::symlink_metadata(location.as_path())
            && !standing.file_type().is_dir()
        {
            found.push(path);
        }
    }
    return found;
}

/// What:
///  The sentence a merge that met a file where it needs a directory ends with.
/// Why:
///   The person must know which path stands in the way,
/// that the merge was not made,
/// and that nothing of theirs was removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `git merge ${reference}: ${path} stands where this merge needs a directory, so the merge was not made ...`;
/// ```
pub(crate) fn the_file_line(
    reference: &str,
    path: &[u8],
) -> String {
    let named: String = String::from_utf8_lossy(path).into_owned();
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {named} stands where this merge needs a directory, so the merge \
         was not made and nothing in the worktree, the index or the branch changed, and no file of yours was removed. Move \
         it somewhere else, or commit it, and run the merge again; it is not in the merge.\n"
    );
}

/// A directory the merge would replace with a file,
/// and the entries below it,
/// as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InTheWay = { path: Uint8Array; entries: string[] };
/// ```
pub struct InTheWay {
    /// Path from the top of the worktree,
    /// exact bytes.
    pub path: Vec<u8>,
    /// Everything below it,
    /// named from the top of the worktree.
    pub entries: Vec<String>,
}

/// What:
///  The directory a merge would replace with a file,
/// when it holds anything the merge does not delete itself,
/// or anything of the person's own that the merge would delete with it.
/// Why:
///   A path the merge changes is a path a merge of the two commits writes,
/// so a directory standing there is in the merge's way;
/// it is the branch's own only when the merge deletes every file below it and every one of
///  those files still holds what `HEAD` holds,
/// and otherwise it is someone else's and nothing may be written over it.
///  A file whose bytes or whose index entry the person changed is theirs even though the branch deletes that path,
/// so the merge would delete their work with the directory;
/// measured,
/// a staged edit there was gone with its index entry
///  while the command exited 0 with an empty status
/// (a cross-vendor review,
/// round 133,
/// its first finding;
///  owner's rule "never discard user data").
///  A path the merge only deletes holds nothing to replace,
/// so a directory there is left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aDirectoryTheMergeWouldReplace(context, root, head, target, touched): InTheWay | null;
/// ```
pub fn a_directory_the_merge_would_replace(
    context: &GitContext,
    root: &Path,
    head: &str,
    target: &str,
    touched: &[Vec<u8>],
) -> Result<Option<InTheWay>, String> {
    let mut candidates: Vec<Vec<u8>> = Vec::new();
    for path in touched {
        let location: PathBuf = worktree_path(root, path.as_slice());
        if !is_a_directory(location.as_path()) {
            continue;
        }
        // An empty directory holds nothing of anyone's, and Git replaces it as it replaces a missing path.
        if the_entries_below(root, path.as_slice()).is_empty() {
            continue;
        }
        candidates.push(path.clone());
    }
    if candidates.is_empty() {
        return Ok(None);
    }
    let changes: Vec<Change> = changes_between(context, root, head, target)?;
    for path in candidates {
        let Some(change) = change_named(changes.as_slice(), path.as_slice()) else {
            continue;
        };
        // A path neither side holds after the merge is one the merge deletes, which leaves a directory standing.
        if !change.exists_after() {
            continue;
        }
        if the_directory_holds_only_what_the_merge_deletes(change, changes.as_slice(), root)
            && the_directory_holds_only_the_branchs_own_bytes(context, root, change.path.as_slice())
        {
            continue;
        }
        let entries: Vec<String> = the_entries_below(root, path.as_slice());
        return Ok(Some(InTheWay {
            path,
            entries,
        }));
    }
    return Ok(None);
}

/// The change a merge makes to one path,
/// when the difference between its two commits names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changeNamed = (changes, path) => changes.find((one) => one.path === path);
/// ```
fn change_named<'a>(
    changes: &'a [Change],
    path: &[u8],
) -> Option<&'a Change> {
    for change in changes {
        if change.path == path {
            return Some(change);
        }
    }
    return None;
}

/// What:
///  Whether everything below one directory still holds what `HEAD` holds,
///  in the worktree and in the index.
/// Why:
///   A file the branch deletes is named as a deletion by the tree difference,
/// so by its name it is the branch's own;
///  a person who edited or staged that file has work there that the merge would delete with the directory,
/// and no layer of the carry can hold a path the merge puts a file over.
///  A read that answers nothing is not proof,
/// so it counts as a change and the merge stops with the person's files where they are
/// (a cross-vendor review,
/// round 133,
/// its first finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDirectoryHoldsOnlyTheBranchsOwnBytes(context, root, path): boolean; // git diff-index --quiet HEAD -- <path>
/// ```
fn the_directory_holds_only_the_branchs_own_bytes(
    context: &GitContext,
    root: &Path,
    path: &[u8],
) -> bool {
    let arguments: Vec<OsString> = vec![
        OsString::from("diff-index"),
        OsString::from("--quiet"),
        OsString::from("HEAD"),
        OsString::from("--"),
        path_argument(path),
    ];
    let output: GitOutput = match run_on_runtime(run_bytes_awaiting(
        context,
        root,
        arguments.as_slice(),
        None,
    )) {
        Ok(Ok(found)) => found,
        Ok(Err(refusal)) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "theDirectoryHoldsOnlyTheBranchsOwnBytes",
                format!("the difference could not be read, so the directory counts as changed: {refusal}").as_str(),
            );
            return false;
        }
        Err(refusal) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "theDirectoryHoldsOnlyTheBranchsOwnBytes",
                format!(
                    "the runtime refused the read, so the directory counts as changed: {refusal}"
                )
                .as_str(),
            );
            return false;
        }
    };
    return output.code == Some(0);
}

/// Whether what stands at `location` is a directory.
///  A symbolic link to a directory is not one:
/// the link is a file of its own,
/// and the merge writes over it without losing anything in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlinkMetadataSync(location).isDirectory();
/// ```
fn is_a_directory(location: &Path) -> bool {
    return std::fs::symlink_metadata(location)
        .map(is_a_directory_entry)
        .unwrap_or(false);
}

/// Whether one entry's own metadata says it is a directory.
///  A symbolic link is not one:
/// its metadata is the link's,
/// and a link to a directory is a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isADirectoryEntry = (found) => found.isDirectory();
/// ```
fn is_a_directory_entry(found: std::fs::Metadata) -> bool {
    return found.is_dir();
}

/// What:
///  Everything below one directory of the worktree,
/// named from the top of the worktree.
/// Why:
///   The line names what the merge would take,
/// and a person reads paths from the top of their checkout.
///  Every kind of entry is listed,
/// ignored files included,
/// because a merge that replaces the directory takes them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEntriesBelow(root, prefix): string[]; // walk every directory below, name each entry
/// ```
fn the_entries_below(
    root: &Path,
    prefix: &[u8],
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let location: PathBuf = worktree_path(root, prefix);
    let listing: std::fs::ReadDir = match std::fs::read_dir(location.as_path()) {
        Ok(found) => found,
        Err(_) => return names,
    };
    for entry in listing.flatten() {
        let mut child: Vec<u8> = prefix.to_vec();
        child.push(b'/');
        child.extend_from_slice(entry.file_name().as_encoded_bytes());
        let below: PathBuf = location.join(entry.file_name());
        if is_a_directory(below.as_path()) {
            names.extend(the_entries_below(root, child.as_slice()));
            continue;
        }
        names.push(String::from_utf8_lossy(child.as_slice()).into_owned());
    }
    names.sort();
    return names;
}

/// The bytes of one entry's name,
/// which the list of names prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theBytesOf = (name) => new TextEncoder().encode(name);
/// ```
fn the_bytes_of(name: &String) -> Vec<u8> {
    return name.as_bytes().to_vec();
}

/// What:
///  The sentence a merge that would replace such a directory ends with.
/// Why:
///   The person must know which path is in the way,
/// what stands in it,
/// and that nothing of theirs was changed,
///  before they decide what to do with their files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `git merge ${reference}: ${path} stands as a directory that holds ${listed}, and the merge puts a file there, so the merge was not made...`;
/// ```
pub fn the_line(
    reference: &str,
    found: &InTheWay,
) -> String {
    let path: String = String::from_utf8_lossy(found.path.as_slice()).into_owned();
    let named: Vec<Vec<u8>> = found.entries.iter().map(the_bytes_of).collect();
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {path} stands as a directory that holds {}, and this merge puts a file \
         at {path}, so the merge was not made and nothing in the worktree, the index or the branch changed, and no file of yours was \
         removed. Move those files somewhere else, or commit them, and run the merge again; they are not in the merge.",
        listed(named.as_slice())
    );
}
