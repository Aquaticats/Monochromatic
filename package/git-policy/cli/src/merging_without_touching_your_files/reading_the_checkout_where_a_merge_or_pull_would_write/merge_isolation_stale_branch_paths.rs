//! What:
//!  Finds the paths of a merge that hold what an earlier commit of the branch held there,
//!  and of those the ones the merge would write conflict markers into.
//! Why:
//!  A landed commit can leave its old bytes on disk for a moment,
//!  and a person may set a file back on purpose.
//!  Nobody edited such a file in this merge,
//!  so markers in it look like somebody's work:
//!  the merge keeps the file whole and names it.
//!  This is a kindness beside the merge and never a condition of it:
//!  when a question here goes unanswered,
//!  the merge goes on as if no such file stood there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = pathsKeptWhole(git, root, head, target, pathsInTheWay);
//! ```

/// One path the merge keeps whole,
/// as the steps that write the merge take it.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    KeptStalePath,
    TAG,
};
/// Lines for the log of a person who asks for them.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Reading the word-level result of a three-way text merge.
use crate::combining_two_versions_of_the_same_file::merging_text_by_line_and_by_word::word_merge::{
    WordMerge,
    merge_by_word,
};
/// Reading the entries a tree holds at named paths.
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::tree_entries;
/// The Git runner.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The request and its answer.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// Owned operating-system text.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

/// What:
///  One pathspec naming a path literally from the top of the worktree.
/// Why:
///  The path's bytes are exact,
///  so no glob rule may widen it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spec = Buffer.concat([Buffer.from(':(top,literal)'), path]);
/// ```
fn literal_spec(path: &[u8]) -> OsString {
    let mut spec: Vec<u8> = b":(top,literal)".to_vec();
    spec.extend_from_slice(path);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt as _;
        return OsString::from_vec(spec);
    }
    #[cfg(not(unix))]
    {
        return OsString::from(String::from_utf8_lossy(spec.as_slice()).into_owned());
    }
}

/// What:
///  Runs one Git question whose arguments carry exact path bytes.
/// Why:
///  Paths that are not UTF-8 reach Git unchanged.
///  Git starts at the top of the work tree,
///  so `git` carries none of the options typed before the command:
///  a relative `-C` would be applied there a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await git(arguments, { cwd: root });
/// ```
fn run_arguments(
    git: &GitContext,
    root: &Path,
    arguments: Vec<OsString>,
) -> Result<GitOutput, String> {
    let mut request: GitRequest = GitRequest::new::<&str>(root, &[]).own_pathspecs();
    request.arguments = arguments;
    return match run_git(git, &request) {
        Ok(output) => Ok(output),
        Err(error) => Err(format!("git could not start: {error}")),
    };
}

/// What:
///  The commits on the branch's history that last changed one path.
/// Why:
///  The path's content is compared with the earlier commits that gave it that content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commits = (await git(['log', '--format=%H', '--max-count=2', head, '--', spec])).split('\n');
/// ```
fn earlier_commits(
    git: &GitContext,
    root: &Path,
    head: &str,
    path: &[u8],
) -> Result<Vec<String>, String> {
    let arguments: Vec<OsString> = vec![
        OsString::from("log"),
        OsString::from("--format=%H"),
        OsString::from("--max-count=2"),
        OsString::from(head),
        OsString::from("--"),
        literal_spec(path),
    ];
    let output: GitOutput = run_arguments(git, root, arguments)?;
    if !output.succeeded() {
        return Err(format!("git log failed: {}", output.error_text()));
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let mut commits: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            commits.push(String::from(trimmed));
        }
    }
    return Ok(commits);
}

/// One path whose worktree content equals an earlier commit's content of that path on this branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StalePath = { path: Uint8Array; commit: string; object: string };
/// ```
struct StalePath {
    /// The repository-relative path.
    path: Vec<u8>,
    /// The earlier commit whose content this path holds.
    commit: String,
    /// The worktree content's object name.
    object: String,
}

/// The object format of a tree's entries,
/// by the length of their object names.
fn object_format_of<'a>(mut oids: impl Iterator<Item = &'a (String, String)> + 'a) -> crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat{
    if oids.any(|(_, oid)| return oid.len() == 64) {
        return crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha256;
    }
    return crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1;
}

/// Reads the index entries of all candidates in one Git start.
fn index_entries_all(
    git: &GitContext,
    root: &Path,
    candidates: &[Vec<u8>],
) -> Result<std::collections::BTreeMap<Vec<u8>, (String, String)>, String> {
    let mut found: std::collections::BTreeMap<Vec<u8>, (String, String)> =
        std::collections::BTreeMap::new();
    if candidates.is_empty() {
        return Ok(found);
    }
    let mut arguments: Vec<OsString> = vec![
        OsString::from("ls-files"),
        OsString::from("-s"),
        OsString::from("-z"),
        OsString::from("--full-name"),
        OsString::from("--"),
    ];
    for path in candidates {
        arguments.push(literal_spec(path.as_slice()));
    }
    let output: GitOutput = run_arguments(git, root, arguments)?;
    if !output.succeeded() {
        return Err(format!("git ls-files failed: {}", output.error_text()));
    }
    for record in output.stdout.split(|byte| {
        return *byte == 0;
    }) {
        let Some(tab) = record.iter().position(|byte| {
            return *byte == b'\t';
        }) else {
            continue;
        };
        let header: String = String::from_utf8_lossy(&record[..tab]).into_owned();
        let fields: Vec<&str> = header.split(' ').collect();
        if fields.len() == 3 && fields[2] == "0" {
            found.insert(
                record[tab + 1..].to_vec(),
                (String::from(fields[0]), String::from(fields[1])),
            );
        }
    }
    return Ok(found);
}

/// Hashes the bytes on disk at one path with Git's blob hash and mode.
fn disk_entry(
    root: &Path,
    path: &[u8],
    format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat,
) -> Option<(String, String)> {
    let location: std::path::PathBuf = root.join(
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(path),
    );
    let metadata = std::fs::symlink_metadata(location.as_path()).ok()?;
    let (bytes, mode): (Vec<u8>, &str) = if metadata.file_type().is_symlink() {
        let target = std::fs::read_link(location.as_path()).ok()?;
        (
            std::os::unix::ffi::OsStrExt::as_bytes(target.as_os_str()).to_vec(),
            "120000",
        )
    } else if metadata.is_file() {
        (
            crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(location.as_path(), crate::waits_logs_names_and_checksums_used_everywhere::the_largest_fixed_file_the_wrapper_accepts::max_fixed_bytes::MAX_FIXED_BYTES as u64).ok()?,
            if metadata.permissions().mode() & 0o111 != 0 {
                "100755"
            } else {
                "100644"
            },
        )
    } else {
        return None;
    };
    let digest: Vec<u8> =
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::blob_name::blob_name(
            bytes.as_slice(),
            format,
        );
    let oid: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(digest.as_slice());
    return Some((String::from(mode), oid));
}

/// What:
///  The candidates whose worktree content equals an earlier commit's content of that path on this branch,
///  with an index entry that is that content or the branch's own.
/// Why:
///  Such a path may be a person's deliberate restore of earlier bytes,
///  so the merge must never overwrite it silently.
///  All candidates' branch tree,
///  index and disk state are read once;
///  only those left ask history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staleBranchPaths(git, root, head, candidates): StalePath[];
/// ```
fn stale_branch_paths(
    git: &GitContext,
    root: &Path,
    head: &str,
    candidates: &[Vec<u8>],
) -> Result<Vec<StalePath>, String> {
    let mut stale: Vec<StalePath> = Vec::new();
    if candidates.is_empty() {
        return Ok(stale);
    }
    let head_entries = tree_entries(git, root, head, candidates)
        .map_err(|code| return format!("the branch tree cannot be read ({code:?})"))?;
    let index_entries_map = index_entries_all(git, root, candidates)?;
    let format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat = object_format_of(head_entries.values());
    for path in candidates {
        let Some(worktree_entry) = disk_entry(root, path.as_slice(), format) else {
            continue;
        };
        let head_entry: Option<(String, String)> = head_entries.get(path).cloned();
        // A path the branch does not hold is never kept whole,
        // and Git would walk the whole history to say that no commit names it.
        if head_entry.is_none() || head_entry.as_ref() == Some(&worktree_entry) {
            continue;
        }
        let index_entry: Option<(String, String)> = index_entries_map.get(path).cloned();
        if index_entry.as_ref() != Some(&worktree_entry) && index_entry != head_entry {
            continue;
        }
        let commits: Vec<String> = earlier_commits(git, root, head, path.as_slice())?;
        for commit in commits {
            if commit == head {
                continue;
            }
            let entries = tree_entries(git, root, commit.as_str(), std::slice::from_ref(path))
                .map_err(|code| {
                    return format!("an earlier tree cannot be read ({code:?})");
                })?;
            if entries.get(path) == Some(&worktree_entry) {
                stale.push(StalePath {
                    path: path.clone(),
                    commit,
                    object: worktree_entry.1.clone(),
                });
                break;
            }
        }
    }
    return Ok(stale);
}

/// Runs Git and requires success.
fn git_text(
    git: &GitContext,
    root: &Path,
    arguments: Vec<OsString>,
) -> Result<String, String> {
    let output: GitOutput = run_arguments(git, root, arguments)?;
    if !output.succeeded() {
        return Err(format!("git failed: {}", output.error_text()));
    }
    return Ok(String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned());
}

/// Reads one blob's bytes.
fn blob_bytes(
    git: &GitContext,
    root: &Path,
    oid: &str,
) -> Result<Vec<u8>, String> {
    let output: GitOutput = run_arguments(
        git,
        root,
        vec![
            OsString::from("cat-file"),
            OsString::from("blob"),
            OsString::from(oid),
        ],
    )?;
    if !output.succeeded() {
        return Err(format!("git cat-file failed: {}", output.error_text()));
    }
    return Ok(output.stdout);
}

/// What:
///  The stale paths on which carrying the bytes through the merge would write markers.
/// Why:
///  Only these are kept whole:
///  on every other one the two sides fit together,
///  and the merge writes the result as for any edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stalePathsThatWouldGetMarkers(git, root, head, mergeTree, stale): StalePath[];
/// ```
fn stale_paths_that_would_get_markers(
    git: &GitContext,
    root: &Path,
    head: &str,
    merge_tree: &str,
    stale: &[StalePath],
) -> Result<Vec<StalePath>, String> {
    let mut found: Vec<StalePath> = Vec::new();
    for path in stale {
        let head_entries = tree_entries(git, root, head, std::slice::from_ref(&path.path))
            .map_err(|code| return format!("the branch tree cannot be read ({code:?})"))?;
        let merged_entries = tree_entries(git, root, merge_tree, std::slice::from_ref(&path.path))
            .map_err(|code| return format!("the merge tree cannot be read ({code:?})"))?;
        let Some((_mode, head_oid)) = head_entries.get(&path.path) else {
            continue;
        };
        let Some((_merged_mode, merged_oid)) = merged_entries.get(&path.path) else {
            continue;
        };
        if head_oid == merged_oid {
            continue;
        }
        let base: Vec<u8> = blob_bytes(git, root, head_oid.as_str())?;
        let ours: Vec<u8> = blob_bytes(git, root, path.object.as_str())?;
        let theirs: Vec<u8> = blob_bytes(git, root, merged_oid.as_str())?;
        if matches!(
            merge_by_word(base.as_slice(), ours.as_slice(), theirs.as_slice()),
            WordMerge::Conflict { .. }
        ) {
            found.push(StalePath {
                path: path.path.clone(),
                commit: path.commit.clone(),
                object: path.object.clone(),
            });
        }
    }
    return Ok(found);
}

/// The tree `git merge-tree --write-tree` computes for two commits,
/// even when it reports conflicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeTreeObject(git, root, head, target): string | undefined;
/// ```
fn merge_tree_object(
    git: &GitContext,
    root: &Path,
    head: &str,
    target: &str,
) -> Result<Option<String>, String> {
    let output: GitOutput = run_arguments(
        git,
        root,
        vec![
            OsString::from("merge-tree"),
            OsString::from("--write-tree"),
            OsString::from("-z"),
            OsString::from("--no-messages"),
            OsString::from(head),
            OsString::from(target),
        ],
    )?;
    if !matches!(output.code, Some(0) | Some(1)) {
        return Ok(None);
    }
    let first = output
        .stdout
        .split(|byte| {
            return *byte == 0;
        })
        .next()
        .unwrap_or(&[]);
    let tree: String = String::from_utf8_lossy(first).trim().to_owned();
    if tree.len() == 40 || tree.len() == 64 {
        return Ok(Some(tree));
    }
    return Ok(None);
}

/// The short name of a commit as Git writes it.
fn short_commit(
    git: &GitContext,
    root: &Path,
    commit: &str,
) -> Result<String, String> {
    return git_text(
        git,
        root,
        vec![
            OsString::from("rev-parse"),
            OsString::from("--short"),
            OsString::from(commit),
        ],
    );
}

/// What:
///  The paths of the merge that are kept whole,
///  each with the short name of the commit whose content it holds,
///  or an error that says which question Git did not answer.
/// Why:
///  The question mark ends every step early,
///  and the one caller decides what an unanswered question means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findPathsKeptWhole(git, root, head, target, inTheWay): KeptStalePath[]; // throws
/// ```
fn find_paths_kept_whole(
    git: &GitContext,
    root: &Path,
    head: &str,
    target: &str,
    in_the_way: &[Vec<u8>],
) -> Result<Vec<KeptStalePath>, String> {
    let mut kept: Vec<KeptStalePath> = Vec::new();
    let stale: Vec<StalePath> = stale_branch_paths(git, root, head, in_the_way)?;
    if stale.is_empty() {
        return Ok(kept);
    }
    let Some(tree) = merge_tree_object(git, root, head, target)? else {
        return Ok(kept);
    };
    for found in
        stale_paths_that_would_get_markers(git, root, head, tree.as_str(), stale.as_slice())?
    {
        let short: String = short_commit(git, root, found.commit.as_str())?;
        kept.push(KeptStalePath {
            path: found.path,
            short_commit: short,
        });
    }
    return Ok(kept);
}

/// What:
///  The paths of the merge that are kept whole,
///  and none when a question to Git goes unanswered.
/// Why:
///  A merge must not fail,
///  nor go to native Git which refuses it over the person's own files,
///  because this look at history failed.
///  Without the answer the merge treats those files as it treats every edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsKeptWhole(git, root, head, target, inTheWay): KeptStalePath[];
/// ```
pub(crate) fn paths_kept_whole(
    git: &GitContext,
    root: &Path,
    head: &str,
    target: &str,
    in_the_way: &[Vec<u8>],
) -> Vec<KeptStalePath> {
    return match find_paths_kept_whole(git, root, head, target, in_the_way) {
        Ok(kept) => kept,
        Err(reason) => {
            debug(
                TAG,
                format!("files set back to an earlier commit were not looked for: {reason}")
                    .as_str(),
            );
            Vec::new()
        }
    };
}

/// The paths a person set back,
/// read from a real repository.
#[cfg(test)]
#[path = "merge_isolation_stale_branch_paths_tests.rs"]
mod tests;
