//! What:
//!  Whether a worktree whose registration holds no index at all is the clean checkout of a commit the repository
//!  reaches from a branch.
//! Why:
//!  An add that was cut off before its index was written leaves a registered worktree with checked-out files and no
//!  index,
//!  and Git's own removal compares the missing index with the tree of `HEAD` and refuses it as if every tracked file
//!  were deleted (issue 7002).
//!  This proof first asks Git itself against a temporary private index built from `HEAD`:
//!  one `read-tree`,
//!  then one `status` whose empty listing is the clean answer,
//!  so Git's own attributes and filters,
//!  its ignore rules,
//!  and its judgement of every tracked file stay one rule.
//!  A worktree whose files differ from `HEAD` is then matched against the tree of every commit a branch reaches,
//!  so a clone of a later commit on a branch holds no work the repository lacks.
//!  A modified or missing tracked file,
//!  an extra non-ignored file,
//!  a submodule,
//!  or a Git that cannot run keeps the worktree and names what stopped it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! worktreeWithoutIndexIsClean(context, root, gitDir, commonDir); // throws CleanRefusal
//! ```

// What:     `use` imports the tree match against the commits branches reach.
// Why:      The worktree's tree is built from a temporary index seeded by `HEAD` and matched against every branch commit's tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { filesEqualABranchCommit } from './worktree-clean-tree-matches-a-branch-commit';
// ```
use super::worktree_clean_tree_matches_a_branch_commit::files_equal_a_branch_commit;
// What:     `use` imports the NUL separator of Git's `-z` path listing.
// Why:      Each status entry is one NUL-terminated byte string.
//
// In TS you'd write (pseudocode):
// ```ts
// const isNulByte = (byte) => byte === 0;
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
// What:     `use` imports the request and context types every Git child runs with.
// Why:      The runs name the registration and worktree explicitly and remove a caller's repository variables.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GitContext, GitOutput } from './transaction-git-request-and-reply-types';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
// What:     `use` imports the object format of a repository.
// Why:      Object names are twenty bytes for SHA-1 and thirty-two for SHA-256.
//
// In TS you'd write (pseudocode):
// ```ts
// type ObjectFormat = 'sha1' | 'sha256';
// ```
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
// What:     `use` imports the refusal type and kind of the removal proof.
// Why:      The clean answer and every refusal share the indexed proof's vocabulary.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CleanRefusal, CleanRefusalKind } from './worktree-clean-stat-verdicts';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};
// What:     `use` imports the indexed proof's refusal of a reset-dead entry in the commit's tree.
// Why:      A submodule in the tree of `HEAD` is refused before any file is read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { entryAResetCannotUndoOf } from './worktree-clean-tracked-proof';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tracked_proof::entry_a_reset_cannot_undo_of;
// What:     `use` imports the flattened tree entry type, the tree flattener and the commit header reader.
// Why:      The tree of `HEAD` is read from the repository's own store to refuse a submodule entry.
//
// In TS you'd write (pseudocode):
// ```ts
// import { flattenTree, parseCommit } from './trees-and-commits';
// import type { FlatEntry } from './trees-and-commits';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    FlatEntry,
    flatten_tree,
};
// What:     `use` imports the commit header reader.
// Why:      The root tree name is read from the commit `HEAD` names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { parseCommit } from './the-fields-and-subject-of-a-commit';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_fields_and_subject_of_a_commit::parse_commit;
// What:     `use` imports the object database reader.
// Why:      The commit and tree are read from the repository's own store in process.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ObjectDatabase } from './the-object-database';
// ```
// What: A function of the object reader's file that says why a database did not open.
// Why:  A refusal names the reason that applies, such as a shallow history, instead of a general sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// import { whyNoObjectDatabase } from './the-object-database';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::why_the_object_reader_stands_down::why_no_object_database;
// What:     `use` imports the hex-object reader.
// Why:      The commit name `HEAD` prints is converted to the bytes the database reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fromHex } from './object-shapes-and-zlib';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;
// What:     `use` imports the configuration reader for the hash length and `HEAD`'s commit.
// Why:      The object format and the commit `HEAD` names are read from the repository's own files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { headCommit } from './worktree-clean-state';
// import { repositoryHashLength } from './subvolume-index-file-options';
// ```
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::head_commit;
// What:     `use` imports the repository scratch preparation and its names.
// Why:      The temporary index lives in the repository's private scratch directory and never in `/tmp`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { prepareRepositoryScratch } from './private-scratch-places-repository';
// import { SCRATCH_PLACES } from './wrapper-names-old-and-new';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::prepare_repository_scratch;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
// What:     `use` imports the borrowed and owned OS text types.
// Why:      Git arguments and paths may hold bytes no UTF-8 string can.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { OsString } from './os-text';
// ```
use std::ffi::OsString;
// What:     `use` imports the borrowed path type.
// Why:      The worktree and its Git directories are lent to this proof, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from './paths';
// ```
use std::path::Path;

/// What:
///  Whether the worktree alone holds exactly the files of a commit the repository reaches from a branch,
///  with no extra file Git's ignore rules do not cover.
/// Why:
///  The registration has no index,
///  so Git's own status against a temporary index built from `HEAD` proves a worktree equal to `HEAD` clean,
///  and when that differs a tree Git builds from the worktree through the same temporary index must equal the root
///  tree of a commit under `refs/heads`,
///  which an indexless clone of a later commit on a branch does;
///  Git's own attributes,
///  filters and ignore rules judge every file in both proofs.
///
/// # Errors
/// The first difference,
/// untracked file,
/// or unreadable tree,
/// temporary index or Git run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeWithoutIndexIsClean(context, root, gitDir, commonDir); // throws CleanRefusal
/// ```
pub(crate) fn worktree_without_index_is_clean(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
) -> Result<(), CleanRefusal> {
    let tree: Vec<FlatEntry> = read_the_head_tree(git_dir, common_dir)?;
    if let Some(refusal) = entry_a_reset_cannot_undo_of(&[], tree.as_slice(), &[]) {
        return Err(refusal);
    }
    let scratch: std::path::PathBuf = match prepare_repository_scratch(common_dir, SCRATCH_PLACES) {
        Ok(found) => found,
        Err(error) => {
            return Err(CleanRefusal::unreadable(format!(
                "the repository scratch directory cannot be prepared ({error})"
            )));
        }
    };
    let temporary: tempfile::TempDir = match tempfile::Builder::new()
        .prefix("indexless-clean-")
        .tempdir_in(scratch.as_path())
    {
        Ok(found) => found,
        Err(error) => {
            return Err(CleanRefusal::unreadable(format!(
                "a temporary index folder cannot be made in {} ({error})",
                scratch.display()
            )));
        }
    };
    let index_path: std::path::PathBuf = temporary.path().join("index");
    let read_tree_words: [OsString; 2] = [OsString::from("read-tree"), OsString::from("HEAD")];
    let built: GitOutput = git_with_private_index(
        context,
        root,
        git_dir,
        index_path.as_path(),
        &read_tree_words,
    )?;
    if built.code != Some(0) {
        return Err(CleanRefusal::unreadable(format!(
            "Git could not build a temporary index from HEAD: {}",
            String::from_utf8_lossy(built.stderr.as_slice()).trim()
        )));
    }
    let status_words: [OsString; 5] = [
        OsString::from("status"),
        OsString::from("--porcelain=v1"),
        OsString::from("-z"),
        OsString::from("--untracked-files=all"),
        OsString::from("--ignore-submodules=none"),
    ];
    let listed: GitOutput =
        git_with_private_index(context, root, git_dir, index_path.as_path(), &status_words)?;
    if listed.code != Some(0) {
        return Err(CleanRefusal::unreadable(format!(
            "Git could not check the worktree against HEAD: {}",
            String::from_utf8_lossy(listed.stderr.as_slice()).trim()
        )));
    }
    let Some(head_refusal) = the_status_refusal(listed.stdout.as_slice()) else {
        return Ok(());
    };
    if files_equal_a_branch_commit(
        context,
        root,
        git_dir,
        common_dir,
        temporary.path(),
        index_path.as_path(),
    )? {
        return Ok(());
    }
    return Err(head_refusal);
}

/// What:
///  The refusal a non-empty status listing of the worktree against `HEAD` gives,
///  or nothing when the listing names no change.
/// Why:
///  An untracked file is named before a missing tracked one,
///  and a folder left by an add cut off before its checkout lacks every tracked file,
///  so the person's file beside the `.git` pointer is the entry the refusal must name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStatusRefusal(listed: Uint8Array): CleanRefusal | undefined;
/// ```
fn the_status_refusal(listed: &[u8]) -> Option<CleanRefusal> {
    let mut first_tracked_change: Option<String> = None;
    for entry in listed.split(is_nul_byte) {
        if entry.is_empty() {
            continue;
        }
        let text: String = String::from_utf8_lossy(entry).into_owned();
        let code: &str = text.get(0..2).unwrap_or("");
        let path: &str = text.get(3..).unwrap_or(text.as_str());
        if code == "??" {
            return Some(CleanRefusal::new(
                CleanRefusalKind::Untracked,
                format!("{path} is untracked and not ignored"),
            ));
        }
        if first_tracked_change.is_none() {
            first_tracked_change = Some(text);
        }
    }
    let text: String = first_tracked_change?;
    let code: &str = text.get(0..2).unwrap_or("");
    let path: &str = text.get(3..).unwrap_or(text.as_str());
    if code.contains('U') {
        return Some(CleanRefusal::new(
            CleanRefusalKind::Unmerged,
            format!("{path} is unmerged in the worktree"),
        ));
    }
    return Some(CleanRefusal::new(
        CleanRefusalKind::FileChanged,
        format!("{path} differs from the committed content"),
    ));
}

/// What:
///  The flattened tree of the commit `HEAD` names.
/// Why:
///  The submodule check reads every entry of that tree before Git is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readTheHeadTree(gitDir, commonDir); // FlatEntry[]
/// ```
fn read_the_head_tree(
    git_dir: &Path,
    common_dir: &Path,
) -> Result<Vec<FlatEntry>, CleanRefusal> {
    let hash_length: usize = or_unreadable_head(
        repository_hash_length(common_dir),
        "the repository configuration is unreadable",
    )?;
    let format: ObjectFormat = if hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    let commit: String = or_unreadable_head(
        head_commit(git_dir, common_dir, format),
        "HEAD is not a plain ref to a commit",
    )?;
    // `let Some(..) = .. else` takes the database or returns the reason it did not open, as a refusal about HEAD.
    let Some(database) = ObjectDatabase::open_of_the_repository_alone(common_dir, None, format)
    else {
        return Err(CleanRefusal::unreadable(why_no_object_database(common_dir)));
    };
    let commit_name: Vec<u8> =
        or_unreadable_head(from_hex(commit.as_bytes(), format), "HEAD names no object")?;
    let Some(commit_object) = database.read(commit_name.as_slice()) else {
        return Err(CleanRefusal::unreadable(
            database.unreadable_words("the commit of HEAD"),
        ));
    };
    let commit_fields = or_unreadable_head(
        parse_commit(commit_object.bytes.as_slice(), format),
        "the commit of HEAD has a layout the reader does not know",
    )?;
    let Some(tree) = flatten_tree(&database, commit_fields.tree.as_slice(), format) else {
        return Err(CleanRefusal::unreadable(
            database.unreadable_words("the tree of HEAD"),
        ));
    };
    return Ok(tree);
}

/// What:
///  A value or the unreadable refusal naming the step that found nothing.
/// Why:
///  Every optional read of the head tree refuses with the indexed proof's words without repeating a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orUnreadableHead(found, reason) { return found ?? throwUnreadable(reason); }
/// ```
fn or_unreadable_head<T>(
    found: Option<T>,
    reason: &'static str,
) -> Result<T, CleanRefusal> {
    return match found {
        Some(value) => Ok(value),
        None => Err(CleanRefusal::unreadable(reason)),
    };
}

/// What:
///  One Git run over this registration and worktree,
///  with the temporary private index named by its own variable.
/// Why:
///  The worktree may carry a copied `.git` folder of its own,
///  and the registration is the repository this removal serves,
///  so the command names both absolutely and removes the caller's repository variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitWithPrivateIndex(context, root, gitDir, index, words); // GitOutput
/// ```
fn git_with_private_index(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    index_path: &Path,
    words: &[OsString],
) -> Result<GitOutput, CleanRefusal> {
    let environment: Vec<(OsString, OsString)> = vec![(
        OsString::from("GIT_INDEX_FILE"),
        index_path.as_os_str().to_os_string(),
    )];
    return super::worktree_clean_tree_matches_a_branch_commit::git_for_the_registration(
        context,
        root,
        git_dir,
        environment.as_slice(),
        words,
    );
}
