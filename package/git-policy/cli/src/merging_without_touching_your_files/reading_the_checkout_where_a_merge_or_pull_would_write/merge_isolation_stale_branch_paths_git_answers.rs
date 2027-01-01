//! What:
//!  The Git questions that find a merge path holding an earlier commit's bytes:
//!  the literal pathspecs,
//!  the history of a path,
//!  the index entries,
//!  the disk blob and mode,
//!  the blob bytes,
//!  the merge tree object and a commit's short name.
//! Why:
//!  The finding of stale branch paths and the word-level check on them rest on these reads,
//!  and each read keeps the exact bytes of a path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const commits = await earlierCommits(git, root, head, path);
//! ```

/// The request,
/// its answer and the Git context every question runs with.
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// The Git runner.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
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
    let mut request: GitRequest = own_pathspecs(GitRequest::new::<&str>(root, &[]));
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
pub(crate) fn earlier_commits(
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

/// Reads the index entries of all candidates in one Git start.
pub(crate) fn index_entries_all(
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
pub(crate) fn disk_entry(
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
pub(crate) fn blob_bytes(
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

/// The tree `git merge-tree --write-tree` computes for two commits,
/// even when it reports conflicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeTreeObject(git, root, head, target): string | undefined;
/// ```
pub(crate) fn merge_tree_object(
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
pub(crate) fn short_commit(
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
