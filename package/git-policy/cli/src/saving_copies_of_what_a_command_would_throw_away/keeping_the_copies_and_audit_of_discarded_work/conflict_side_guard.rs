//! What:
//!  The linked-worktree policy's reading of a `git checkout` or `git restore` command line
//!  that would replace a conflicted file while a merge,
//!  a rebase,
//!  a cherry-pick or a revert waits,
//!  and the refusal that names only the files holding work a person wrote.
//! Why:
//!  A conflicted path still holding exactly what Git wrote at the conflict is safe to replace,
//!  while a file whose worktree or index differs from Git's recorded result holds work that exists nowhere else.
//!  The guard finds the operation and the unmerged entries in process,
//!  reads the same `AUTO_MERGE` and `rerere` result the abort carve-out compares against,
//!  and judges every named file;
//!  a reading that cannot vouch for a path refuses as before.
//!  A line whose paths cannot be read as single files (`--patch`,
//!  a wildcard,
//!  pathspec magic,
//!  a directory) is never let through on its literal names alone,
//!  and the usual rejection stands without an extra sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = judgeConflictSides({ context, arguments }); // 'not-applicable' | { kind: 'would-replace', paths }
//! ```

// Whether a byte separates the segments of a path.
// The answer is the shared one: `is_slash`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_slash;

use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::command_conflict_side::{
    SideRequest,
    conflict_side_request,
};
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::operation_in_progress::{
    Operation,
    conflicted_paths,
    operation_in_progress,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::command_tokens;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::parse_index;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::{
    RepoLayout,
    read_layout,
};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use std::collections::BTreeSet;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// Module tag for diagnostics.
const TAG: &str = "judgeConflictSides";

/// The largest index file this reads.
const INDEX_LIMIT_BYTES: u64 = 1 << 30;

/// What the reading of one command line came to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SideVerdict {
    /// Not a form this reads,
    /// no operation in progress,
    /// a path the reading cannot judge,
    /// or no named path is unmerged:
    /// the usual rejection stands as it is.
    NotApplicable,
    /// Every literal named path still holds what Git left at the conflict,
    /// so the form runs.
    AllAsGitLeftIt,
    /// The command would replace these repository-relative paths,
    /// each of which holds work a person wrote,
    /// in the order named,
    /// while this operation waits for its conflicts.
    WouldReplace {
        /// The operation whose resolution the command would replace.
        operation: Operation,
        /// Named unmerged paths that differ from Git's recorded result,
        /// or could not be judged because Git recorded none.
        conflicted: Vec<String>,
        /// Named paths without a conflict whose uncommitted work differs from Git's recorded result.
        edited: Vec<String>,
        /// Whether no result could be read,
        ///  so the conflicted paths are refused unjudged.
        unrecorded: bool,
    },
}

/// What:
///  The operation that waits and the paths it left unmerged,
///  or why the line cannot be judged.
/// Why:
///   Both are read in process from the Git directory,
///  so the refusal and the command it refuses see the same moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waiting(layout: RepoLayout): { operation: Operation; conflicted: Set<string> } | undefined;
/// ```
fn waiting(layout: &RepoLayout) -> Option<(Operation, BTreeSet<Vec<u8>>)> {
    let operation: Operation = operation_in_progress(layout.git_dir.as_path())?;
    if std::env::var_os("GIT_INDEX_FILE").is_some() {
        debug(
            TAG,
            "declined: GIT_INDEX_FILE names another index, so no path can be shown to be unmerged",
        );
        return None;
    }
    let Ok(bytes) = read_regular_file(layout.git_dir.join("index").as_path(), INDEX_LIMIT_BYTES)
    else {
        debug(
            TAG,
            "declined: the index cannot be read in process, so no path can be shown to be unmerged",
        );
        return None;
    };
    let Some(entries) = parse_index(bytes.as_slice(), layout.object_format) else {
        debug(
            TAG,
            "declined: the index is split, sparse or carries an extension the reader cannot vouch for",
        );
        return None;
    };
    return Some((operation, conflicted_paths(entries.as_slice())));
}

/// What:
///  The repository-relative path a pathspec token names,
///  when it names exactly one file by its literal spelling.
/// Why:
///   Git resolves a pathspec below the directory the command runs in.
///  Magic (`:(glob)`,
///  `:/`),
///  wildcards and a trailing slash are not a single file,
///  so they resolve to nothing and add no name to the refusal.
///  A folder named without a slash at its end resolves to its own path,
///  and the judgement looks at every file below it.
///  `.` and `..` segments are folded;
///  a path that leaves the worktree resolves to nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function literalPath(prefix: string, root: string, token: string): string | undefined;
/// ```
fn literal_path(
    prefix: &[u8],
    root: &Path,
    token: &OsStr,
) -> Option<Vec<u8>> {
    let bytes: &[u8] = token.as_bytes();
    if bytes.is_empty()
        || bytes[0] == b':'
        || bytes.ends_with(b"/")
        || bytes.iter().any(is_wildcard)
    {
        return None;
    }
    let joined: Vec<u8> = if bytes[0] == b'/' {
        let below: &Path = Path::new(token).strip_prefix(root).ok()?;
        below.as_os_str().as_bytes().to_vec()
    } else {
        [prefix, bytes].concat()
    };
    let mut kept: Vec<&[u8]> = Vec::new();
    for segment in joined.split(is_slash) {
        match segment {
            b"" | b"." => {}
            b".." => {
                kept.pop()?;
            }
            other => kept.push(other),
        }
    }
    if kept.is_empty() {
        return None;
    }
    return Some(kept.join(&b'/'));
}

/// Whether a byte makes a pathspec token more than a literal name.
fn is_wildcard(byte: &u8) -> bool {
    return matches!(byte, b'*' | b'?' | b'[' | b'\\');
}

/// What:
///  The paths of `tokens` that the index marks as unmerged,
///  each once and in the order named.
/// Why:
///   Only a token that names exactly one file below the working directory can be shown to be one of them,
///  so every other token adds no name:
///  the rejection stays either way,
///  and it never claims a path the command would not replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unmergedAmong(tokens, prefix, root, conflicted): string[];
/// ```
#[cfg(test)]
fn unmerged_among(
    tokens: &[OsString],
    prefix: &[u8],
    root: &Path,
    conflicted: &BTreeSet<Vec<u8>>,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for token in tokens {
        let Some(path) = literal_path(prefix, root, token.as_os_str()) else {
            continue;
        };
        if !conflicted.contains(&path) {
            continue;
        }
        let shown: String = String::from_utf8_lossy(path.as_slice()).into_owned();
        if !found.contains(&shown) {
            found.push(shown);
        }
    }
    return found;
}

/// What:
///  The literal repository-relative paths `tokens` name,
///  each once and in the order named,
///  and whether every token named one.
/// Why:
///   Every named file is judged against Git's recorded result,
///  while a wildcard,
///  pathspec magic or directory leaves a file unjudged,
///  so a line carrying one can never be let through on the literal names alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedAmong(tokens, prefix, root): [Buffer[], boolean];
/// ```
fn named_among(
    tokens: &[OsString],
    prefix: &[u8],
    root: &Path,
) -> (Vec<Vec<u8>>, bool) {
    let mut found: Vec<Vec<u8>> = Vec::new();
    let mut all_literal: bool = true;
    for token in tokens {
        let Some(path) = literal_path(prefix, root, token.as_os_str()) else {
            all_literal = false;
            continue;
        };
        if !found.contains(&path) {
            found.push(path);
        }
    }
    return (found, all_literal);
}

/// What:
///  Judge a command line against the operation that waits and what Git recorded for its conflicts.
/// Why:
///   The form must be one of the `checkout` and `restore` shapes that write a worktree file
///  (`command_conflict_side.rs`),
///  an operation must be waiting,
///  the index must be readable in process,
///  and at least one named path must be unmerged.
///  Every literal named file is then judged against `AUTO_MERGE`,
///  with a recorded `rerere` postimage beside it,
///  so a line whose files all still hold Git's own result runs,
///  and one naming work a person wrote is refused naming only those files.
///  A reading that cannot vouch for a path refuses as before and names no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeConflictSides(facts, arguments): SideVerdict;
/// ```
pub fn judge_conflict_sides(
    facts: &mut dyn RepositoryFacts,
    arguments: &[OsString],
) -> SideVerdict {
    let Some((word, region)) = command_tokens(arguments) else {
        return SideVerdict::NotApplicable;
    };
    let Some(request): Option<SideRequest> = conflict_side_request(word.as_encoded_bytes(), region)
    else {
        return SideVerdict::NotApplicable;
    };
    let context = facts.transaction_context();
    let Some(layout) = read_layout(context.global_prefix.as_slice(), context.overlay.as_slice())
    else {
        // A global option other than `-C` or a `GIT_` variable the layout reader does not tolerate lands here:
        //  a pathspec mode such as `--icase-pathspecs` among them, whose paths cannot be read as named.
        debug(
            TAG,
            "declined: the layout reader does not read this invocation, so its paths cannot be named",
        );
        return SideVerdict::NotApplicable;
    };
    let Some((operation, conflicted)) = waiting(&layout) else {
        return SideVerdict::NotApplicable;
    };
    let (named, all_literal): (Vec<Vec<u8>>, bool) = named_among(
        request.paths.as_slice(),
        layout.prefix.as_slice(),
        layout.worktree_root.as_path(),
    );
    let mut names_a_conflict: bool = false;
    for path in &named {
        if conflicted.contains(path) {
            names_a_conflict = true;
            break;
        }
    }
    if !names_a_conflict {
        debug(
            TAG,
            &format!(
                "{operation:?} waits, but no path this line names is unmerged among {} conflicted",
                conflicted.len()
            ),
        );
        return SideVerdict::NotApplicable;
    }
    let (worktree_paths, index_paths): (Vec<Vec<u8>>, Vec<Vec<u8>>) = match facts
        .work_beside_the_recorded_result()
    {
        Ok(Some(found)) => found,
        other => {
            match &other {
                Ok(_) => debug(
                    TAG,
                    "declined: Git recorded no result for the conflict, so the named paths stay refused",
                ),
                Err(message) => debug(TAG, &format!("declined: {message}")),
            }
            let mut paths: Vec<String> = Vec::new();
            for path in &named {
                if conflicted.contains(path) {
                    paths.push(String::from_utf8_lossy(path.as_slice()).into_owned());
                }
            }
            return SideVerdict::WouldReplace {
                operation,
                conflicted: paths,
                edited: Vec::new(),
                unrecorded: true,
            };
        }
    };
    let mut hit_conflicted: Vec<String> = Vec::new();
    let mut hit_edited: Vec<String> = Vec::new();
    for path in &named {
        // A folder named without a slash at its end reads as a literal name too,
        //  and the command replaces every file below it.
        let below: Vec<u8> = [path.as_slice(), b"/"].concat();
        for touched in worktree_paths.iter().chain(index_paths.iter()) {
            if touched != path && !touched.starts_with(below.as_slice()) {
                continue;
            }
            let shown: String = String::from_utf8_lossy(touched.as_slice()).into_owned();
            let hits: &mut Vec<String> = if conflicted.contains(touched) {
                &mut hit_conflicted
            } else {
                &mut hit_edited
            };
            if !hits.contains(&shown) {
                hits.push(shown);
            }
        }
    }
    if hit_conflicted.is_empty() && hit_edited.is_empty() {
        if !all_literal {
            return SideVerdict::NotApplicable;
        }
        debug(
            TAG,
            &format!("{operation:?} waits and every named path still holds Git's recorded result"),
        );
        return SideVerdict::AllAsGitLeftIt;
    }
    debug(
        TAG,
        &format!(
            "{operation:?} waits and this line would replace {hit_conflicted:?} and {hit_edited:?}"
        ),
    );
    return SideVerdict::WouldReplace {
        operation,
        conflicted: hit_conflicted,
        edited: hit_edited,
        unrecorded: false,
    };
}

/// The reading and the paths,
/// over a directory of fixtures and a real index.
#[cfg(test)]
#[path = "conflict_side_guard_tests.rs"]
mod tests;
