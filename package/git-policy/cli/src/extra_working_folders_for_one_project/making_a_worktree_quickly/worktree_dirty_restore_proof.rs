//! What:
//!  The proof that the stage equals what Git's checkout of the target commit makes,
//! plus the ignored paths the restore carried:
//! the index equals the commit's tree,
//! Git shows no untracked file besides those,
//! and no tracked file differs from the index except where the commit's own blob and its clean filter differ,
//! while the file holds exactly the mode and bytes Git's checkout of the index entry writes.
//! Why:
//!   The restore trusts Git's reset and clean,
//! so the proof asks Git again from the other side,
//! and a state either of them left ends the rung instead of reaching the person.
//! A commit can record a plain blob under a clean filter that writes another one,
//! as 389007173c8 did for plain videos,
//! fonts and PDFs under Git LFS,
//! so Git's own checkout leaves those files equal to the smudged index entry and `git diff-files` still names them;
//! the proof accepts such a path only when both its mode and its bytes are the checkout's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await proveRestored({ context, target, workTree, carried }); // throws the first thing that is not as Git's checkout leaves it
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::{
    is_nul_byte,
    is_space_byte,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    open_plain_file,
    read_bounded,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore_stage_git_questions::{
    ask,
    ask_with_arguments,
    is_nonempty_name,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::Target;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    CandidateMode,
    mode_from_git,
    parse_object_id,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// What:
///  Whether a name Git lists as untracked is one the restore carried through:
/// the same name,
/// or a file below a carried directory.
/// Why:
///   A carried directory is one name ending in `/`,
/// while a path inside it is listed whole when a tracked file of the new tree also lives there,
/// so the prefix decides for the rest of one directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// carried.some((kept) => name.equals(kept) || (kept.endsWith('/') && name.startsWith(kept)))
/// ```
fn is_carried(
    name: &[u8],
    carried: &[Vec<u8>],
) -> bool {
    for kept in carried {
        if name == kept.as_slice() || (kept.ends_with(b"/") && name.starts_with(kept.as_slice())) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a name Git lists as untracked is a whole directory that holds a path the restore carried.
/// Why:
///   `--directory` collapses a directory whose every path is untracked into that one name,
/// so `cache/private/token` carried by the restore is reported as `cache/`;
/// the name matches no carried path and its content decides,
/// which needs the same query without the collapse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.endsWith('/') && carried.some((kept) => kept.startsWith(name))
/// ```
fn holds_carried(
    name: &[u8],
    carried: &[Vec<u8>],
) -> bool {
    if !name.ends_with(b"/") {
        return false;
    }
    for kept in carried {
        if kept.starts_with(name) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a name lies below one of the directories Git reported as one collapsed name.
/// Why:
///   Only the paths inside such a directory are judged when the collapse is opened;
/// every other name was carried already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// directories.some((directory) => name.startsWith(directory))
/// ```
fn lies_below(
    name: &[u8],
    directories: &[Vec<u8>],
) -> bool {
    for directory in directories {
        if name.starts_with(directory.as_slice()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether one path Git calls changed holds exactly what a checkout of its index entry writes:
/// its bytes are the filtered bytes of the index object at that path,
///  and its owner-execute bit is the entry's.
/// Why:
///   `git diff-files` compares the file through its clean filter with the recorded blob,
///  while a checkout writes the blob through its smudge side.
/// Where a commit records a blob the clean filter does not reproduce,
///  Git's own checkout leaves a file Git calls modified;
///  the filtered index object is the bytes that checkout writes,
///  and matching those bytes and the entry's mode accepts no other difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathIsWhatGitsCheckoutWrites(context, target, workTree, path, mode, object): boolean;
/// ```
fn path_is_what_gits_checkout_writes(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
    path: &[u8],
    mode: CandidateMode,
    object: &str,
) -> Result<bool, String> {
    let mut arguments: Vec<OsString> =
        vec![OsString::from("cat-file"), OsString::from("--filters")];
    let mut path_option: OsString = OsString::from("--path=");
    path_option.push(OsStr::from_bytes(path));
    arguments.push(path_option);
    arguments.push(OsString::from(object));
    let (code, expected): (Option<i32>, Vec<u8>) =
        ask_with_arguments(context, target, work_tree, arguments.as_slice())?;
    if code != Some(0) {
        return Ok(false);
    }
    let location: std::path::PathBuf = work_tree.join(OsStr::from_bytes(path));
    let file: std::fs::File = match open_plain_file(location.as_path()) {
        Ok(opened) => opened,
        Err(_) => return Ok(false),
    };
    let metadata: std::fs::Metadata = match file.metadata() {
        Ok(found) => found,
        Err(_) => return Ok(false),
    };
    let executable: bool = metadata.permissions().mode() & 0o100 != 0;
    if executable != (mode == CandidateMode::Executable) {
        return Ok(false);
    }
    let actual: Vec<u8> = match read_bounded(file, expected.len() as u64) {
        Ok(bytes) => bytes,
        Err(_) => return Ok(false),
    };
    return Ok(actual == expected);
}

/// What:
///  Whether every path `git diff-files` reports is one the commit's own conversion makes Git call modified.
/// Why:
///   Only a failure of `diff-files --quiet` asks this.
///  The raw `-z` listing names each changed path with its index mode and object,
///  and a status other than a plain content modification,
///  a link or a gitlink,
///  or a path whose mode or bytes differ from its checked-out index entry is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyDifferenceIsCommitCaused(context, target, workTree): boolean;
/// ```
fn every_difference_is_commit_caused(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
) -> Result<bool, String> {
    let (code, listed): (Option<i32>, Vec<u8>) = ask(
        context,
        target,
        work_tree,
        &["diff-files", "--raw", "-z", "--no-abbrev"],
    )?;
    if code != Some(0) {
        return Ok(false);
    }
    let Some(body) = listed.strip_suffix(&[0_u8]) else {
        return Ok(false);
    };
    if body.is_empty() {
        return Ok(false);
    }
    let mut chunks = body.split(is_nul_byte);
    loop {
        let Some(header) = chunks.next() else {
            break;
        };
        let Some(path) = chunks.next() else {
            return Ok(false);
        };
        let fields: Vec<&[u8]> = header.split(is_space_byte).collect();
        if fields.len() != 5 || fields[4] != b"M" {
            return Ok(false);
        }
        let Some(old_mode_text) = fields[0].strip_prefix(b":") else {
            return Ok(false);
        };
        let Some(mode) = mode_from_git(old_mode_text) else {
            return Ok(false);
        };
        if !matches!(mode, CandidateMode::Regular | CandidateMode::Executable) {
            return Ok(false);
        }
        let Some(object) = parse_object_id(fields[2]) else {
            return Ok(false);
        };
        if !path_is_what_gits_checkout_writes(
            context,
            target,
            work_tree,
            path,
            mode,
            object.as_str(),
        )? {
            return Ok(false);
        }
    }
    return Ok(true);
}

/// What:
///  Prove that the stage equals what Git's checkout of the target commit makes,
/// plus the ignored paths the restore carried:
/// the index equals the commit's tree,
/// Git shows no untracked file besides those,
/// and every tracked file matches its index or is the file Git's checkout leaves for a commit whose clean filter differs.
/// Why:
///   The restore trusts Git's reset and clean;
/// the proof asks Git again from the other side,
/// so a state either of them left
///  (a path the reset skipped,
/// a directory the clean could not remove) ends the rung instead of reaching the person.
/// A carried path is what the source ignored and the new commit does not,
/// which the person keeps and the ignored-state copy hands over on every other filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await proveRestored({ context, target, workTree, carried }); // throws the first thing that is not as Git's checkout leaves it
/// ```
pub fn prove_restored(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
    carried: &[Vec<u8>],
) -> Result<(), String> {
    return prove_restored_asking(context, target, work_tree, carried, true);
}

/// What:
///  Prove the stage's untracked files when the tracked checks were already answered before the reset was left out.
/// Why:
///  The stage's status run answered the index against the commit and the tracked files against the index before the
///  clean,
///  whose removal of untracked files and empty folders leaves tracked files and the index unchanged,
///  so the proof only needs what that status did not answer:
///  the untracked files are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await proveRestoredWithoutTrackedQuestions({ context, target, workTree, carried }); // throws the untracked name
/// ```
pub(crate) fn prove_restored_without_tracked_questions(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
    carried: &[Vec<u8>],
) -> Result<(), String> {
    return prove_restored_asking(context, target, work_tree, carried, false);
}

/// What:
///  Prove the restored worktree,
///  asking the two tracked checks when `ask_tracked` says they were not already answered.
/// Why:
///   The two callers differ only in whether the stage status already answered the tracked questions,
///  so the untracked check and its carried-directory handling stand once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await proveRestoredAsking({ context, target, workTree, carried }, askTracked);
/// ```
fn prove_restored_asking(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
    carried: &[Vec<u8>],
    ask_tracked: bool,
) -> Result<(), String> {
    if ask_tracked {
        let cached: Option<i32> = ask(
            context,
            target,
            work_tree,
            &["diff-index", "--cached", "--quiet", target.commit.as_str()],
        )?
        .0;
        if cached != Some(0) {
            return Err(String::from(
                "the restored index does not equal the tree of the new HEAD",
            ));
        }
    }
    let (listed, untracked) = ask(
        context,
        target,
        work_tree,
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "--directory",
            "--no-empty-directory",
            "-z",
        ],
    )?;
    if listed != Some(0) {
        return Err(String::from(
            "Git could not list the untracked files of the restored worktree",
        ));
    }
    let names: Vec<Vec<u8>> = untracked
        .split(is_nul_byte)
        .filter(is_nonempty_name)
        .map(<[u8]>::to_vec)
        .collect();
    // The first untracked name the restore did not carry; the loop stops there, as `find` did.
    let mut first_untracked: Option<Vec<u8>> = None;
    let mut collapsed: Vec<Vec<u8>> = Vec::new();
    for name in &names {
        if is_carried(name.as_slice(), carried) {
            continue;
        }
        if holds_carried(name.as_slice(), carried) {
            collapsed.push(name.clone());
            continue;
        }
        first_untracked = Some(name.clone());
        break;
    }
    // A whole directory that holds carried paths is decided by its content, which the collapsed listing does not carry:
    //  the same query without `--directory` names every path below it.
    if first_untracked.is_none() && !collapsed.is_empty() {
        let (expanded_code, expanded) = ask(
            context,
            target,
            work_tree,
            &["ls-files", "--others", "--exclude-standard", "-z"],
        )?;
        if expanded_code != Some(0) {
            return Err(String::from(
                "Git could not list the untracked files below the carried directories of the restored worktree",
            ));
        }
        // Inside a reported directory only its own paths are judged; every other name was carried already.
        for name in expanded.split(is_nul_byte).filter(is_nonempty_name) {
            if lies_below(name, collapsed.as_slice()) && !is_carried(name, carried) {
                first_untracked = Some(name.to_vec());
                break;
            }
        }
    }
    if let Some(name) = first_untracked {
        return Err(format!(
            "{} is still untracked in the restored worktree",
            crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::plain(
                String::from_utf8_lossy(name.as_slice()).as_ref()
            )
        ));
    }
    if ask_tracked {
        let files: Option<i32> = ask(context, target, work_tree, &["diff-files", "--quiet"])?.0;
        if files != Some(0) && !every_difference_is_commit_caused(context, target, work_tree)? {
            return Err(String::from(
                "a tracked file of the restored worktree differs from its index entry",
            ));
        }
    }
    return Ok(());
}
