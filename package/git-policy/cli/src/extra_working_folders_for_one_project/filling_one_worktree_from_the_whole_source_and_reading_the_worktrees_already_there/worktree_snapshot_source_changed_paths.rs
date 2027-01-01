//! What:
//!  What Git's status lists as changed or untracked in a worktree:
//! how many paths,
//! the first,
//! and whether a `.gitattributes` file is among them.
//! Why:
//!  Only Git's own status tells a real change from a stale record of file times.
//! The person is told how many paths and one name,
//!  and the restore refuses a changed `.gitattributes` file.
//! The names Git lists as untracked are kept too:
//!  the ZFS route's preflight judges the untracked folders from them instead of asking Git again.
//! The read sits in a file of its own so `worktree_snapshot_source.rs`
//!  stays under the file-size limit and this file needs nothing from it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const changed = await changedPaths(context, root); // throws the reason Git could not say
//! ```

// What:
//  Whether a byte is NUL,
// the end of each entry of Git's `-z` output.
// Why:
//   Status entries are split on it,
// and a path may hold any other byte.
//
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

/// Import the search of the untracked folders.
/// What:
///     the question whether a wholly untracked folder may hold a `.gitattributes` file,
///     and how much such a search reads before it gives up.
/// Why:
///     Git's status names such a folder and none of the files below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anUntrackedFolderMayHoldAnAttributesFile } from './worktree_snapshot_source_attributes_in_untracked_folders';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_attributes_in_untracked_folders::an_untracked_folder_may_hold_an_attributes_file;
/// Import the bound of that search.
/// What:
///     the most folder entries one search reads before Git is asked instead.
/// Why:
///     The caller states it,
///     so a test can state a small one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED } from './worktree_snapshot_source_attributes_in_untracked_folders';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_attributes_in_untracked_folders::ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use std::ffi::OsString;
use std::path::Path;

/// What:
///  What Git's status lists as changed or untracked in a worktree.
/// Why:
///   The person is told how many paths and one name;
/// the restore refuses a changed `.gitattributes` file,
/// whose rules could change how the restore writes other files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangedPaths = { count: number; first?: string; attributesChanged: boolean; untracked: Buffer[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangedPaths {
    /// How many paths `git status` lists;
    /// none when Git finds every file equal to its commit by content although the stat data
    ///  of the index cannot vouch for it (files as new as the index,
    /// or touched without a change).
    pub count: usize,
    /// How many of them Git tracks,
    /// so each one's change is a path a checkout of the tree has to write;
    /// an untracked path is none of them,
    /// because no worktree takes it.
    pub tracked: usize,
    /// The first of them,
    /// with control characters shown as `?`;
    /// nothing when `count` is zero.
    pub first: Option<String>,
    /// Whether a `.gitattributes` file is changed or untracked.
    pub attributes_changed: bool,
    /// What:
    ///  The names Git lists as untracked,
    ///  as it prints them:
    ///  a wholly untracked folder is one name that ends in `/`.
    ///  `Vec<Vec<u8>>` is a list of owned byte strings (not `String`,
    ///  which must be valid UTF-8,
    ///  where a file name need not be).
    /// Why:
    ///  The ZFS route's preflight asks which of the untracked folders hold a repository of their own,
    ///  and these are the names it judges,
    ///  from the same moment as the counts beside them.
    pub(crate) untracked: Vec<Vec<u8>>,
    /// What:
    ///  The names Git lists as ignored paths,
    ///  as it prints them:
    ///  an ignored folder is one name that ends in `/`.
    /// Why:
    ///  The leave-out walk starts at these and the untracked names,
    ///  so it never enters a folder that holds only tracked files.
    pub(crate) ignored: Vec<Vec<u8>>,
    /// What:
    ///  The tracked paths Git lists as changed,
    ///  in status order.
    /// Why:
    ///  The ZFS preflight asks whether any of them is a folder where the index records a file,
    ///  and asks no other tracked path.
    pub(crate) tracked_paths: Vec<Vec<u8>>,
}

/// What:
///  The folder paths among the untracked and ignored names Git printed,
///  with their trailing slash removed,
///  sorted and without repeats.
/// Why:
///  The leave-out walk begins at folders that can hold something to leave out;
///  a file can hold no directory to move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folders = [...untracked, ...ignored].filter((path) => path.endsWith('/')).map((path) => path.slice(0, -1));
/// ```
pub(crate) fn candidate_folders(
    untracked: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    let mut folders: Vec<Vec<u8>> = Vec::new();
    for path in untracked.iter().chain(ignored.iter()) {
        if let Some(folder) = path.strip_suffix(b"/")
            && !folder.is_empty()
        {
            folders.push(folder.to_vec());
        }
    }
    folders.sort();
    folders.dedup();
    return folders;
}

/// What:
///  The text with every control character replaced by `?`.
/// Why:
///   A path in a sentence on a terminal or in the journal must not carry an escape sequence or start a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/\p{Cc}/gu, '?')
/// ```
pub fn plain(text: &str) -> String {
    let mut shown: String = String::new();
    for character in text.chars() {
        shown.push(if character.is_control() {
            '?'
        } else {
            character
        });
    }
    return shown;
}

impl ChangedPaths {
    /// Whether Git lists any change;
    /// false for a worktree whose files equal its commit by content.
    pub fn has_changes(&self) -> bool {
        return self.count > 0;
    }
}

/// What:
///  A changed path as printable text,
/// with control characters shown as `?`.
/// Why:
///   The first changed path goes into a log line and must not carry a terminal escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plain(path.toString())
/// ```
fn plain_path_text(path: &&[u8]) -> String {
    return plain(String::from_utf8_lossy(path).as_ref());
}

/// What:
///  The subcommand word of one listing's arguments:
/// the first token that is not a global option.
/// Why:
///   The failure sentence names the Git run,
///  and every listing here writes one or more global options before its subcommand,
///  so `arguments[1]` is not the subcommand any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args.find((word) => !word.startsWith('--'))
/// ```
fn subcommand_word(arguments: &[OsString]) -> String {
    // `global_layout` is the crate's one reader of Git's global options, so no second list here can drift from it.
    let layout: crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::GlobalLayout =
        crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::global_layout(arguments);
    return arguments
        .get(layout.prefix_len)
        .map_or_else(String::new, word_text);
}

/// What:
///  One argument as the text a failure sentence shows.
/// Why:
///  A named function keeps the conversion out of a closure the linter cannot keep.
fn word_text(word: &OsString) -> String {
    return word.to_string_lossy().into_owned();
}

/// What:
///  Run Git with `arguments` in `root` and give its standard output;
/// the error says what Git said or why it did not start.
/// Why:
///   Both listings of the changed paths ask the same way and word a failure the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await git(root, arguments) // throws a sentence
/// ```
fn ask_git(
    context: &GitContext,
    root: &Path,
    arguments: &[&str],
) -> Result<Vec<u8>, String> {
    return ask_git_request(context, GitRequest::new(root, arguments));
}

/// What:
///  Run one request whose pathspecs are the wrapper's own,
///  and give Git's standard output;
/// the error says what Git said or why it did not start.
/// Why:
///   A listing built on a generated pathspec must run without the caller's modes,
///  and `own_pathspecs` is the one way the wrapper says that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await gitOwnPathspecs(root, arguments) // throws a sentence
/// ```
fn ask_git_own_pathspecs(
    context: &GitContext,
    root: &Path,
    arguments: &[&str],
) -> Result<Vec<u8>, String> {
    return ask_git_request(context, own_pathspecs(GitRequest::new(root, arguments)));
}

/// The runner both listings share:
/// the request,
/// its words for a failure,
/// and Git's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await gitRequest(request) // throws a sentence
/// ```
fn ask_git_request(
    context: &GitContext,
    mut request: GitRequest,
) -> Result<Vec<u8>, String> {
    request.without_prefix = true;
    let words: String = subcommand_word(request.arguments.as_slice());
    return match run_git(context, &request) {
        Ok(found) if found.code == Some(0) => Ok(found.stdout),
        Ok(found) => {
            let said: String = String::from_utf8_lossy(found.stderr.as_slice())
                .trim()
                .to_string();
            let code: String = match found.code {
                Some(number) => format!("ended with exit code {number}"),
                None => String::from("was stopped by a signal"),
            };
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "changedPaths",
                format!("Git could not list the changes (`git {words}` {code}: {said})").as_str(),
            );
            Err(if said.is_empty() {
                format!("`git {words}` {code} and said nothing")
            } else {
                format!("`git {words}` {code}: {}", plain(said.as_str()))
            })
        }
        Err(error) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "changedPaths",
                format!("Git could not list the changes ({error})").as_str(),
            );
            Err(format!("`git {words}` could not be started ({error})"))
        }
    };
}

/// What:
///  The paths `git status` lists as changed or untracked in the worktree at `root`,
/// counted,
/// with how many of them Git tracks,
/// the first,
/// the untracked names,
/// and whether a `.gitattributes` file is among them (also one inside an untracked directory);
/// or the words that say which Git run failed
///  and how.
/// Why:
///   Only Git's own status tells a real change from a stale record of file times.
/// The read leaves Git's own untracked cache as the repository configures it,
/// so a cached name stands beside the counts the same status gave;
/// a stale cache that hides an untracked attributes file is met by the restore's proof,
/// which refuses and loses nothing.
/// The read takes no optional lock,
/// so it never disturbs the checkout a person works in.
/// A listing with nothing in it is an answer (every file equals its commit by content),
///  never a failure:
/// the stat data of an index that was just written,
/// or of a file that was touched,
/// proves nothing,
/// and Git settles those by content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = await changedPaths(context, root); // throws the reason Git could not say
/// ```
pub fn changed_paths(
    context: &GitContext,
    root: &Path,
) -> Result<ChangedPaths, String> {
    let listing: Vec<u8> = ask_git(
        context,
        root,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v2",
            "-z",
            "--untracked-files=normal",
            "--ignored=matching",
            "--no-renames",
        ],
    )?;
    // Each version 2 status record opens with its kind and a space: `?` names an untracked path, `!` an ignored one,
    // `1`, `2` and `u` name tracked paths whose change a checkout has to write.
    let mut paths: Vec<&[u8]> = Vec::new();
    let mut untracked: Vec<Vec<u8>> = Vec::new();
    let mut ignored: Vec<Vec<u8>> = Vec::new();
    let mut tracked_paths: Vec<Vec<u8>> = Vec::new();
    let mut tracked: usize = 0;
    for entry in listing.split(is_nul_byte) {
        if entry.is_empty() {
            continue;
        }
        if let Some(path) = entry.strip_prefix(b"? ") {
            paths.push(path);
            // What: `path.to_vec()` copies the borrowed bytes into an owned list.
            // Why:  the names outlive Git's output.
            untracked.push(path.to_vec());
            continue;
        }
        if let Some(path) = entry.strip_prefix(b"! ") {
            ignored.push(path.to_vec());
            continue;
        }
        let path: Option<&[u8]> = if let Some(rest) = entry.strip_prefix(b"1 ") {
            status_v2_path(rest, 7)
        } else if let Some(rest) = entry.strip_prefix(b"2 ") {
            status_v2_path(rest, 7)
        } else if let Some(rest) = entry.strip_prefix(b"u ") {
            status_v2_path(rest, 9)
        } else {
            None
        };
        if let Some(path) = path {
            paths.push(path);
            tracked += 1;
            tracked_paths.push(path.to_vec());
        }
    }
    let mut names_attributes: bool = false;
    for path in &paths {
        if *path == b".gitattributes" || path.ends_with(b"/.gitattributes") {
            names_attributes = true;
            break;
        }
    }
    // What: status names each untracked file on its own, except below a wholly untracked folder, which it names alone.
    // Why:  Git is asked for untracked attributes files only where the names above give no answer and such a folder
    //       may hold one; everywhere else a second listing could not add a name.
    let attributes_changed: bool = if names_attributes {
        true
    } else if an_untracked_folder_may_hold_an_attributes_file(
        root,
        untracked.as_slice(),
        ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED,
    ) {
        !untracked_attributes_files(context, root)?.is_empty()
    } else {
        false
    };
    let first: Option<String> = paths.first().map(plain_path_text);
    return Ok(ChangedPaths {
        count: paths.len(),
        tracked,
        first,
        attributes_changed,
        untracked,
        ignored,
        tracked_paths,
    });
}

/// What:
///  The path after `fields` space-separated fields of one version 2 status record,
///  or nothing when it holds fewer.
/// Why:
///  A version 2 tracked record names its status and mode fields before the path,
///  and a path may hold spaces itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parts = record.split(' '); return parts.slice(fields).join(' ');
/// ```
fn status_v2_path(
    record: &[u8],
    fields: usize,
) -> Option<&[u8]> {
    let mut rest: &[u8] = record;
    for _ in 0..fields {
        let at: usize = rest.iter().position(|byte| return *byte == b' ')?;
        rest = &rest[at + 1..];
    }
    return Some(rest);
}

/// What:
///  Git's own list of the untracked `.gitattributes` files no ignore rule covers,
///  as its `-z` output.
/// Why:
///  Only Git's ignore rules can say whether a file the search met below an untracked folder counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await gitOwnPathspecs(root, ['ls-files', '--others', '--exclude-standard', '-z', '--', ':(glob)**/.gitattributes']);
/// ```
fn untracked_attributes_files(
    context: &GitContext,
    root: &Path,
) -> Result<Vec<u8>, String> {
    // `:(glob)**/.gitattributes` is pathspec magic the wrapper writes, so every pathspec mode the caller set is
    // removed from this start: under literal mode the pattern would match nothing and an untracked attributes file
    // deep in the tree would go unnoticed, two glob modes at once make Git refuse the listing, and case-insensitive
    // matching would let it reach a file of another name.
    return ask_git_own_pathspecs(
        context,
        root,
        &[
            "--no-optional-locks",
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            ":(glob)**/.gitattributes",
        ],
    );
}

/// Controls for the two listings.
#[cfg(test)]
#[path = "worktree_snapshot_source_changed_paths_tests.rs"]
mod tests;
