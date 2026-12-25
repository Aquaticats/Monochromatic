//! What:
//!  Finds the paths a merge would write over whose bytes are only an earlier commit's bytes of that path on this branch.
//! Why:
//!  A landed commit can leave its old bytes in the worktree or index for a moment,
//!  and a merge that took them for a person's edit wrote conflict markers into files nobody edited.
//!  A path whose index and worktree hold an earlier commit's content and nothing of a person is no uncommitted change,
//!  so the merge resets it to the branch and takes its own side there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stale = staleBranchPaths(session, root, head, candidatePaths);
//! resetStalePathsToBranch(session, head, stale);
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
///  The commits on the branch's first history that last changed one path.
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

/// What:
///  The candidates whose worktree content equals an earlier commit's content of that path on this branch,
///  with an index entry that is that content or the branch's own.
/// Why:
///  Exactly those paths are the landing's leftovers,
///  never a person's uncommitted edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staleBranchPaths(session, root, head, candidates): Uint8Array[];
/// ```
pub(crate) fn stale_branch_paths(
    session: &Session,
    root: &Path,
    head: &str,
    candidates: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, Bail> {
    let mut stale: Vec<Vec<u8>> = Vec::new();
    for path in candidates {
        let state: WorktreeState =
            worktree_state(&session.context, root, path.as_slice()).map_err(Bail::from)?;
        let WorktreeState::Content {
            object,
            mode,
        } = state
        else {
            continue;
        };
        let worktree_entry: (String, String) = (mode, object);
        let head_entries = tree_entries(&session.context, root, head, std::slice::from_ref(path))
            .map_err(|code| {
                return Bail::from(format!("the branch tree cannot be read ({code:?})"));
            })?;
        let head_entry: Option<(String, String)> = head_entries.get(path).cloned();
        let index_entry: Option<(String, String)> =
            index_entry_of(session, path.as_slice()).map_err(Bail::from)?;
        if index_entry.as_ref() != Some(&worktree_entry) && index_entry != head_entry {
            // The index holds staging that is neither the worktree's bytes nor the branch's.
            continue;
        }
        let commits: Vec<String> =
            earlier_commits(session, head, path.as_slice()).map_err(Bail::from)?;
        for commit in commits {
            if commit == head {
                continue;
            }
            let entries =
                tree_entries(&session.context, root, commit.as_str(), std::slice::from_ref(path))
                    .map_err(|code| {
                        return Bail::from(format!("an earlier tree cannot be read ({code:?})"));
                    })?;
            if entries.get(path) == Some(&worktree_entry) {
                stale.push(path.clone());
                break;
            }
        }
    }
    return Ok(stale);
}

/// What:
///  Resets the stale paths' index and worktree entries to the branch's head.
/// Why:
///  Nothing of a person stands there,
///  and the branch's own bytes are what the merge must start from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of paths) await git(['reset', '--hard', head, '--', spec]);
/// ```
pub(crate) fn reset_stale_paths_to_branch(
    session: &Session,
    head: &str,
    paths: &[Vec<u8>],
) -> Result<(), Bail> {
    for path in paths {
        let arguments: Vec<OsString> = vec![
            OsString::from("reset"),
            OsString::from("--hard"),
            OsString::from(head),
            OsString::from("--"),
            literal_spec(path.as_slice()),
        ];
        let output: GitOutput = run_arguments(session, arguments).map_err(Bail::from)?;
        if !output.succeeded() {
            return Err(Bail::from(format!(
                "the stale path {} cannot be reset to the branch: {}",
                String::from_utf8_lossy(path.as_slice()),
                output.error_text()
            )));
        }
    }
    return Ok(());
}
