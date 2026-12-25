//! What:
//!  Finds paths whose bytes equal an earlier commit's content of that path on this branch,
//!  and the ones where carrying those bytes through the merge would write conflict markers.
//! Why:
//!  A landed commit can leave its old bytes behind for a moment,
//!  but a person may also set a file back to an earlier commit's content on purpose.
//!  The wrapper never overwrites uncommitted work:
//!  a record of the owed landing settles its own stale paths,
//!  and without one the merge refuses before changing anything when carrying the path would write markers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stale = staleBranchPaths(session, root, head, candidatePaths);
//! const conflict = aStalePathThatWouldGetMarkers(session, root, head, mergeTree, stale);
//! ```

/// The questions a merge asks its configuration and repository.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The failure a merge hands back to native Git.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::Bail;
/// What the worktree holds at one path.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::{
    WorktreeState,
    worktree_state,
};
/// Reading the word-level result of a three-way text merge.
use crate::combining_two_versions_of_the_same_file::merging_text_by_line_and_by_word::word_merge::{
    WordMerge,
    merge_by_word,
};
/// Reading the entries a tree holds at named paths.
use crate::the_background_commit_helper::landing_commits::owed_index_entries::tree_entries;
/// The Git runner.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The request and its answer.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await session.runBytes(arguments);
/// ```
fn run_arguments(
    session: &Session,
    arguments: Vec<OsString>,
) -> Result<GitOutput, String> {
    let mut request: GitRequest = GitRequest::new::<&str>(Path::new("."), &[]).own_pathspecs();
    request.arguments = arguments;
    return match run_git(&session.context, &request) {
        Ok(output) => Ok(output),
        Err(error) => Err(format!("git could not start: {error}")),
    };
}

/// What:
///  The stage-zero index entry of one path,
///  or nothing when the index holds none.
/// Why:
///  A path whose index entry is the branch's or the worktree's old bytes holds no staging of a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = (await git(['ls-files', '-s', '-z', '--full-name', '--', spec]))[0];
/// ```
fn index_entry_of(
    session: &Session,
    path: &[u8],
) -> Result<Option<(String, String)>, String> {
    let arguments: Vec<OsString> = vec![
        OsString::from("ls-files"),
        OsString::from("-s"),
        OsString::from("-z"),
        OsString::from("--full-name"),
        OsString::from("--"),
        literal_spec(path),
    ];
    let output: GitOutput = run_arguments(session, arguments)?;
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
            return Ok(Some((String::from(fields[0]), String::from(fields[1]))));
        }
    }
    return Ok(None);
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
    session: &Session,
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
    let output: GitOutput = run_arguments(session, arguments)?;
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
pub(crate) struct StalePath {
    /// The repository-relative path.
    pub(crate) path: Vec<u8>,
    /// The earlier commit whose content this path holds.
    pub(crate) commit: String,
    /// The worktree content's object name.
    pub(crate) object: String,
}

/// Reads the index entries of all candidates in one Git start.
fn index_entries_all(
    session: &Session,
    candidates: &[Vec<u8>],
) -> Result<std::collections::BTreeMap<Vec<u8>, (String, String)>, Bail> {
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
    let output: GitOutput = run_arguments(session, arguments).map_err(Bail::from)?;
    if !output.succeeded() {
        return Err(Bail::from(format!(
            "git ls-files failed: {}",
            output.error_text()
        )));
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
            std::fs::read(location.as_path()).ok()?,
            if metadata.permissions().mode() & 0o111 != 0 {
                "100755"
            } else {
                "100644"
            },
        )
    } else {
        return None;
    };
    let digest: Vec<u8> = crate::the_background_commit_helper::landing_commits::index_reset_worktree_stat_proofs::blob_name(bytes.as_slice(), format);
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
/// function staleBranchPaths(session, root, head, candidates): StalePath[];
/// ```
pub(crate) fn stale_branch_paths(
    session: &Session,
    root: &Path,
    head: &str,
    candidates: &[Vec<u8>],
) -> Result<Vec<StalePath>, Bail> {
    let mut stale: Vec<StalePath> = Vec::new();
    if candidates.is_empty() {
        return Ok(stale);
    }
    let head_entries = tree_entries(&session.context, root, head, candidates)
        .map_err(|code| return Bail::from(format!("the branch tree cannot be read ({code:?})")))?;
    let index_entries_map = index_entries_all(session, candidates)?;
    let format = if head_entries.values().any(|(_, oid)| oid.len() == 64) {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha256
    } else {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1
    };
    for path in candidates {
        let Some(worktree_entry) = disk_entry(root, path.as_slice(), format) else {
            continue;
        };
        let head_entry: Option<(String, String)> = head_entries.get(path).cloned();
        if head_entry.as_ref() == Some(&worktree_entry) {
            continue;
        }
        let index_entry: Option<(String, String)> = index_entries_map.get(path).cloned();
        if index_entry.as_ref() != Some(&worktree_entry) && index_entry != head_entry {
            continue;
        }
        let commits: Vec<String> =
            earlier_commits(session, head, path.as_slice()).map_err(Bail::from)?;
        for commit in commits {
            if commit == head {
                continue;
            }
            let entries = tree_entries(
                &session.context,
                root,
                commit.as_str(),
                std::slice::from_ref(path),
            )
            .map_err(|code| {
                return Bail::from(format!("an earlier tree cannot be read ({code:?})"));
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
    session: &Session,
    arguments: Vec<OsString>,
) -> Result<String, String> {
    let output: GitOutput = run_arguments(session, arguments)?;
    if !output.succeeded() {
        return Err(format!("git failed: {}", output.error_text()));
    }
    return Ok(String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned());
}

/// Reads one blob's bytes.
fn blob_bytes(
    session: &Session,
    oid: &str,
) -> Result<Vec<u8>, String> {
    let output: GitOutput = run_arguments(
        session,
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
///  The first stale path on which carrying the person's bytes through the merge would write markers.
/// Why:
///  The merge then refuses before changing anything,
///  naming the path,
///  the commit whose content it holds,
///  and both ways on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aStalePathThatWouldGetMarkers(session, root, head, mergeTree, stale): StalePath | undefined;
/// ```
pub(crate) fn a_stale_path_that_would_get_markers(
    session: &Session,
    root: &Path,
    head: &str,
    merge_tree: &str,
    stale: &[StalePath],
) -> Result<Option<StalePath>, Bail> {
    for path in stale {
        let head_entries = tree_entries(
            &session.context,
            root,
            head,
            std::slice::from_ref(&path.path),
        )
        .map_err(|code| return Bail::from(format!("the branch tree cannot be read ({code:?})")))?;
        let merged_entries = tree_entries(
            &session.context,
            root,
            merge_tree,
            std::slice::from_ref(&path.path),
        )
        .map_err(|code| return Bail::from(format!("the merge tree cannot be read ({code:?})")))?;
        let Some((_mode, head_oid)) = head_entries.get(&path.path) else {
            continue;
        };
        let Some((_merged_mode, merged_oid)) = merged_entries.get(&path.path) else {
            continue;
        };
        if head_oid == merged_oid {
            continue;
        }
        let base: Vec<u8> = blob_bytes(session, head_oid.as_str()).map_err(Bail::from)?;
        let ours: Vec<u8> = blob_bytes(session, path.object.as_str()).map_err(Bail::from)?;
        let theirs: Vec<u8> = blob_bytes(session, merged_oid.as_str()).map_err(Bail::from)?;
        if matches!(
            merge_by_word(base.as_slice(), ours.as_slice(), theirs.as_slice()),
            WordMerge::Conflict { .. }
        ) {
            return Ok(Some(StalePath {
                path: path.path.clone(),
                commit: path.commit.clone(),
                object: path.object.clone(),
            }));
        }
    }
    return Ok(None);
}

/// The tree `git merge-tree --write-tree` computes for two commits,
/// even when it reports conflicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeTreeObject(session, head, target): string | undefined;
/// ```
pub(crate) fn merge_tree_object(
    session: &Session,
    head: &str,
    target: &str,
) -> Result<Option<String>, Bail> {
    let output: GitOutput = run_arguments(
        session,
        vec![
            OsString::from("merge-tree"),
            OsString::from("--write-tree"),
            OsString::from("-z"),
            OsString::from("--no-messages"),
            OsString::from(head),
            OsString::from(target),
        ],
    )
    .map_err(Bail::from)?;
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
pub(crate) fn short_commit(
    session: &Session,
    commit: &str,
) -> Result<String, Bail> {
    return git_text(
        session,
        vec![
            OsString::from("rev-parse"),
            OsString::from("--short"),
            OsString::from(commit),
        ],
    )
    .map_err(Bail::from);
}
