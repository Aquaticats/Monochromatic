//! What:
//!  The cleanliness proof a removal makes before it destroys a worktree:
//!  the crate's own reading of the index,
//!  of the files and of the untracked entries,
//!  which reads through the four marks and heads Git's own removal deletes without a force.
//! Why:
//!  Git's own removal runs its proof only while the command carries no force,
//!  and it refuses a worktree that holds a change with "use --force to delete it"
//!  (`builtin/worktree.c:1464` at Git `v2.56.1`).
//!  That proof is two questions and not one
//!  (`check_clean_worktree`,
//!  `builtin/worktree.c:1372` to `:1407` at Git `v2.56.1`):
//!  `validate_no_submodules` refuses a worktree whose own Git directory holds a `modules` folder,
//!  or whose index holds a gitlink,
//!  before Git reads anything else,
//!  and `git status --porcelain --ignore-submodules=none` at the worktree decides the rest.
//!  Neither question asks whether a bisect is in progress,
//!  whether a rebase is stopped on a clean tree,
//!  whether `HEAD` names a commit at all,
//!  or how a repository keeps its references.
//!  The `modules` folder is where `git submodule update` keeps each submodule's own repository,
//!  so a worktree that once populated one and whose index no longer names it still holds a person's commits there,
//!  and a proof that judged the index alone would pass a removal Git refuses.
//!  This route answers before Git does,
//!  so a proof that stopped at those four spoke for Git and refused states Git deletes without a force.
//!  Issue 6689 measured the nine states where this crate's proof was the stricter of the two with Git 2.56.1,
//!  and the owner answered on 2026-11-29 that the removal goes without a force in four of them,
//!  where the files are clean and only Git's own state is unusual
//!  (`doc/handover/questions-for-the-owner.md`,
//!  "Nine shapes Git removes without a force and the wrapper's cleanliness proof refuses",
//!  and the round's brief,
//!  "Follow Git for four",
//!  whose text the coordinating session put to the owner):
//!  a bisect in progress,
//!  a rebase stopped on a clean tree,
//!  an unborn `HEAD`,
//!  and a `HEAD` kept in a reftable store.
//!  The other five stay refused,
//!  and the owner's answer covers states whose files are clean and no others,
//!  so a state whose change this proof could not see stays refused:
//!  none of the four is taken on Git's word alone.
//!  What each of the four leaves this proof able to read:
//!
//! - A bisect and a stopped rebase write marks in the Git directory and touch no index entry and no file,
//!   so the index,
//!   the tree of `HEAD` and every tracked file are read exactly as they are for any other worktree,
//!   and the proof reads through those four marks alone
//!   (`worktree_clean_state::MARKS_A_REMOVAL_READS_THROUGH`).
//!   A merge,
//!   a cherry-pick,
//!   a revert,
//!   a sequence and a held index lock still stop it.
//! - An unborn `HEAD` has no commit to compare the index with,
//!   so "clean" is what Git's own proof makes it:
//!   the index holds no entry
//!   (every entry of an unborn `HEAD` is a staged addition,
//!   which `git status` lists) and no untracked file stands that no ignore rule covers.
//!   The index is read in process where it is there and absent where Git left it absent
//!   (`git worktree add --orphan` writes none),
//!   and the untracked files are listed by the same Git run every other proof makes.
//! - A reftable store keeps its references in tables this crate's readers do not parse,
//!   so `HEAD` names no commit in process.
//!   The object reader's own proof answers that the ref store is one of those
//!   (`whether_the_refs_or_objects_are_kept_elsewhere::the_repository_moved_its_refs_or_objects`),
//!   and the one question of Git's own proof that the tables keep is then asked of Git:
//!   whether the index equals the tree of `HEAD`
//!   (`git diff-index --cached --exit-code --name-only HEAD`,
//!   which reads the index
//!   and writes nothing).
//!   Every other question stays the crate's own:
//!   the index in process,
//!   every tracked file hashed against the blob its entry names,
//!   and the untracked file listed by the same Git run as everywhere else,
//!   because an entry the index marks skip-worktree or assume-unchanged hides a
//!   changed file from `git status` and this proof refuses that flag before it asks Git anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkCleanForARemoval(context, { root, gitDir, commonDir }); // throws the CleanRefusal
//! checkCleanForARemovalByContent(context, { root, gitDir, commonDir }); // the same, settling by content
//! ```

// What: A function of the object reader's file that says why a database did not open.
// Why:  A refusal names the reason that applies, such as a shallow history, instead of a general sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// import { whyNoObjectDatabase } from './why-the-object-reader-stands-down';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::why_the_object_reader_stands_down::why_no_object_database;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::the_repository_moved_its_refs_or_objects;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::FlatEntry;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content::CONTENT_LIMIT;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::{
    ConversionEnvironment,
    for_context,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::{
    State,
    head_commit,
    read_state,
    read_the_index,
    the_index_is_absent,
    the_operation_a_removal_reads_through,
};
// What:     `use` imports the proof of an indexless worktree against the tree of `HEAD`.
// Why:      An add cut off before its index was written leaves checked-out files and no index, which this proof can prove clean.
//
// In TS you'd write (pseudocode):
// ```ts
// import { worktreeWithoutIndexIsClean } from './worktree-clean-tree-without-index';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_without_index::worktree_without_index_is_clean;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tracked_proof::{
    entry_a_reset_cannot_undo_of,
    the_tracked_proof_of,
    the_tracked_proof_of_within,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::{
    ContentTarget,
    tree_differs_from_index_by_content_within,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_untracked_scan::scan_for_untracked_file;
use std::path::{
    Path,
    PathBuf,
};

/// The most bytes of tracked files the content proof of an ordinary worktree's removal reads in all;
/// a larger set whose stat fields prove nothing leaves that removal to Git.
/// A removal Git cannot take over (a slot's own,
/// and one beside a foreign volume) reads without this bound,
/// because its refusal would stop a clean worktree's removal for good.
/// Why:
///  Measured on 2026-12-29 on a fixture of 20 tracked files of 1 MiB each whose index was older:
///  Git's own removal through this wrapper mapped 41,943,040 bytes in all:
///  20,971,520 for the audit's status,
///  and 20,971,520 for Git's own status.
///  This proof reads the same files once for 20,971,520 bytes.
///  `CONTENT_LIMIT` is the 32 MiB one landing reads in all,
///  where 32 MiB of SHA-1 costs 10 to 20 ms on this host,
///  so the quick route reads at most that one pass,
///  and a larger set goes to Git's own removal.
pub(crate) const REMOVAL_CONTENT_READ_LIMIT: u64 = CONTENT_LIMIT;

/// What:
///  The three places one removal's proof reads.
/// Why:
///  A removal destroys a worktree,
///  the registration whose index and `HEAD` the proof reads,
///  and the repository both belong to,
///  and no caller may pass one where another belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWorktreeToProve = { root; gitDir; commonDir };
/// ```
pub(crate) struct TheWorktreeToProve<'a> {
    /// The worktree the command names.
    pub(crate) root: &'a Path,
    /// The registration directory Git keeps for it.
    pub(crate) git_dir: &'a Path,
    /// The repository's common Git directory.
    pub(crate) common_dir: &'a Path,
}

/// What:
///  Whether the worktree at `places` holds a change Git's own removal would refuse,
///  judged by the stat data its index recorded.
/// Why:
///  This is the cheap face:
///  it starts one Git run for the untracked files and hashes nothing,
///  and where the stat data cannot vouch for a file it refuses,
///  which is the state the content face below settles.
///
/// # Errors
/// The first state the proof found,
/// as the crate's cleanliness reading names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkCleanForARemoval(context, places); // throws the CleanRefusal
/// ```
pub(crate) fn check_clean_for_a_removal(
    context: &GitContext,
    places: &TheWorktreeToProve<'_>,
) -> Result<(), CleanRefusal> {
    the_proof::<false>(context, places, None)?;
    return Ok(());
}

/// What:
///  The content face of the removal's proof,
///  settling every entry its stat data cannot vouch for by reading the file,
///  and answering how many tracked files it read.
/// Why:
///  A worktree added a moment ago holds files whose whole-second times are the index's,
///  and by Git's own racy rule that proves nothing either way;
///  Git settles such an entry by comparing the file with its entry's blob,
///  and so does this face.
///  `read_limit` stops the reading at that many bytes,
///  and only a caller that can hand the removal to Git gives one.
///
/// # Errors
/// The first state the proof found,
/// as the crate's cleanliness reading names it.
///
pub(crate) fn check_clean_for_a_removal_by_content_counting(
    context: &GitContext,
    places: &TheWorktreeToProve<'_>,
    read_limit: Option<u64>,
) -> Result<u64, CleanRefusal> {
    return the_proof::<true>(context, places, read_limit);
}

/// What:
///  Whether a worktree's own Git directory holds the `modules` folder `git submodule update` fills.
/// Why:
///  Git refuses to move or remove such a worktree before it reads any gitlink
///  (`validate_no_submodules`,
///  called from `check_clean_worktree`,
///  `builtin/worktree.c:1383` and `:1250` to `:1290` at Git `v2.56.1`),
///  and it refuses on the folder alone where the index names no submodule:
///  that folder is where each submodule's own repository stands,
///  with the commits a person made there and pushed nowhere else.
///  Git asks the folder's own type through `is_directory`,
///  which follows a symbolic link,
///  so this reading follows one the same way;
///  a file of that name is no folder and so no refusal.
///  The removal's settle and the registration's recipe ask this question too,
///  and each asks it of the descriptor it already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holds = theRegistrationHoldsASubmoduleRepository(gitDir); // Git's own is_directory
/// ```
pub(crate) fn the_registration_holds_a_submodule_repository(git_dir: &Path) -> bool {
    return match std::fs::metadata(git_dir.join("modules")) {
        Ok(metadata) => metadata.is_dir(),
        Err(_) => false,
    };
}

/// What:
///  The proof itself,
///  by content where `BY_CONTENT` holds and by stat data alone where it does not.
/// Why:
///  The two faces differ in one call,
///  and every mark they read through,
///  every state they judge and every refusal they word are the same,
///  so a state one face refuses is never one the other takes.
///  The `modules` folder is the first question,
///  as it is in Git's own proof,
///  because that folder holds a submodule's own repository and no entry of the
///  index and no file of the worktree names it.
///
/// # Errors
/// The first state the proof found,
/// as the crate's cleanliness reading names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theProof(context, places, byContent); // throws the CleanRefusal
/// ```
fn the_proof<const BY_CONTENT: bool>(
    context: &GitContext,
    places: &TheWorktreeToProve<'_>,
    read_limit: Option<u64>,
) -> Result<u64, CleanRefusal> {
    if the_registration_holds_a_submodule_repository(places.git_dir) {
        return Err(CleanRefusal::new(
            CleanRefusalKind::SubmoduleRepository,
            format!("{} holds a `modules` folder", places.git_dir.display()),
        ));
    }
    if let Some(name) = the_operation_a_removal_reads_through(places.git_dir) {
        return Err(CleanRefusal::new(
            CleanRefusalKind::OperationInProgress(name),
            format!("{name} exists in {}", places.git_dir.display()),
        ));
    }
    let environment: ConversionEnvironment = for_context(context);
    let proved: Result<u64, CleanRefusal> = match read_state(places.git_dir, places.common_dir) {
        Ok(state) => {
            the_tracked_proof::<BY_CONTENT>(context, places, &environment, (&state, read_limit))
        }
        // A worktree whose HEAD names no commit is in one of two states, and each is judged by what it leaves readable.
        Err(refusal) => match why_no_commit_is_named(places) {
            NoCommitNamed::Unborn => match the_proof_where_head_is_unborn(context, places) {
                Ok(()) => Ok(0),
                Err(refusal) => Err(refusal),
            },
            NoCommitNamed::InReftableTables => {
                the_proof_where_the_store_is_reftable(context, places, &environment, read_limit)
            }
            // An absent index leaves the files of the commit to judge: a worktree whose add was cut off before
            // that index was written is proven clean when every file matches the tree of HEAD and no
            // non-ignored extra file stands beside them.
            NoCommitNamed::NothingElseExplainsIt if the_index_is_absent(places.git_dir)? => {
                match worktree_without_index_is_clean(
                    context,
                    places.root,
                    places.git_dir,
                    places.common_dir,
                ) {
                    Ok(()) => Ok(0),
                    Err(refusal) => Err(refusal),
                }
            }
            // A commit is named and could not be read: this is the state `main` refused, and it still refuses.
            NoCommitNamed::NothingElseExplainsIt => Err(refusal),
        },
    };
    return proved;
}

/// What:
///  The tracked proof of a worktree whose `HEAD` names a commit,
///  and then the untracked file's,
///  which answers a clean worktree as `()`.
/// Why:
///  The two checks read different things,
///  and the tracked proof answers first as it always did,
///  so a state both of them refuse keeps the kind and the words it had.
///
/// # Errors
/// The first of the two refusals,
/// in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theTrackedProof(context, places, environment, state); // throws the CleanRefusal
/// ```
fn the_tracked_proof<const BY_CONTENT: bool>(
    context: &GitContext,
    places: &TheWorktreeToProve<'_>,
    environment: &ConversionEnvironment,
    (state, read_limit): (&State, Option<u64>),
) -> Result<u64, CleanRefusal> {
    let files_read: u64 = match BY_CONTENT {
        false => {
            let proved: Option<CleanRefusal> = the_tracked_proof_of(
                (places.root, places.git_dir, places.common_dir),
                state,
                None,
                Some(state.index_nanos),
            );
            if let Some(refusal) = proved {
                return Err(refusal);
            }
            0
        }
        true => the_tracked_proof_of_within(
            (places.root, places.git_dir, places.common_dir),
            state,
            Some(environment),
            Some(state.index_nanos),
            read_limit,
        )?,
    };
    the_untracked_file_is_absent((context, places.root))?;
    return Ok(files_read);
}

/// What:
///  The first untracked file Git lists,
///  as the refusal it is,
///  or nothing when every untracked file is one an ignore rule covers.
/// Why:
///  Both faces of the removal's proof and every state one of them reads ask this one question the index cannot answer,
///  and the kind it refuses with is the same everywhere,
///  so a person reads one sentence for one state.
///
/// # Errors
/// The first untracked name,
/// or the reason Git could not list them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theUntrackedFileIsAbsent(context, root); // throws the CleanRefusal
/// ```
fn the_untracked_file_is_absent((context, root): (&GitContext, &Path)) -> Result<(), CleanRefusal> {
    return match scan_for_untracked_file((context, root))? {
        Some(name) => Err(CleanRefusal::new(
            CleanRefusalKind::Untracked,
            format!("{name} is untracked and not ignored"),
        )),
        None => Ok(()),
    };
}

/// What:
///  What explains a worktree whose `HEAD` names no commit.
/// Why:
///  The two states the owner's answer names are judged by two different readings,
///  and a third answer exists so that a `HEAD` this crate cannot read for any other
///  reason is refused exactly as `main` refused it rather than judged as one of the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NoCommitNamed = 'unborn' | 'in-reftable-tables' | 'nothing-else-explains-it';
/// ```
enum NoCommitNamed {
    /// `HEAD` names a branch,
    /// and no commit is at that name.
    Unborn,
    /// The repository keeps its references in the reftable backend's tables,
    /// where the plain `HEAD` file holds a placeholder and nothing else.
    InReftableTables,
    /// Some other state,
    /// which is refused as it was before this proof existed.
    NothingElseExplainsIt,
}

/// What:
///  Which of the two states,
///  if either,
///  the repository is in when `HEAD` names no commit in process.
/// Why:
///  The owner's answer covers two states and no others.
///  A repository that keeps its references in tables is asked first,
///  because the `HEAD` file there holds `ref: refs/heads/.invalid` and this reading
///  would otherwise call every reftable repository unborn.
///  Git writes that placeholder with the tables
///  (`refs_create_refdir_stubs` in `refs.c:2208` at Git `v2.56.1`,
///  called from `refs.c:2233` and from `builtin/worktree.c:453`;
///  `REFTABLE_PLACEHOLDER` in `the_background_commit_helper/landing_commits/service_head.rs`),
///  and the store is named by the tables folder or by `extensions.refStorage`
///  (`the_repository_moved_its_refs_or_objects`).
///  The plain reading then answers the unborn state:
///  a `HEAD` that is a symbolic reference to a name neither a loose file nor `packed-refs` holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = whyNoCommitIsNamed(places);
/// ```
fn why_no_commit_is_named(places: &TheWorktreeToProve<'_>) -> NoCommitNamed {
    if the_repository_moved_its_refs_or_objects(places.common_dir) {
        return NoCommitNamed::InReftableTables;
    }
    let Some(hash_length) = repository_hash_length(places.common_dir) else {
        return NoCommitNamed::NothingElseExplainsIt;
    };
    let format: ObjectFormat = if hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    if head_commit(places.git_dir, places.common_dir, format).is_some() {
        // The commit is there, so the reading was refused for another reason and nothing about HEAD explains it.
        return NoCommitNamed::NothingElseExplainsIt;
    }
    return NoCommitNamed::Unborn;
}

/// What:
///  Whether a worktree whose `HEAD` is unborn holds a change Git's own removal would refuse.
/// Why:
///  There is no commit to compare the index with,
///  so "clean" is what Git's own proof makes it:
///  the index holds no entry,
///  because every entry of an unborn `HEAD` is a staged addition `git status` lists,
///  and no untracked file stands that no ignore rule covers.
///  A worktree Git added `--orphan` has no index file at all,
///  and the operating system's own answer tells that absence from a file this reader could not read.
///  A changed tracked file is a file the index names,
///  so refusing every index entry is stricter here than Git's own status and never weaker.
///
/// # Errors
/// The first state the proof found,
/// as the crate's cleanliness reading names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theProofWhereHeadIsUnborn(context, places); // throws the CleanRefusal
/// ```
fn the_proof_where_head_is_unborn(
    context: &GitContext,
    places: &TheWorktreeToProve<'_>,
) -> Result<(), CleanRefusal> {
    if !the_index_is_absent(places.git_dir)? {
        let index = read_the_index(places.git_dir, places.common_dir)?;
        if let Some(staged) = index.entries.first() {
            return Err(CleanRefusal::new(
                CleanRefusalKind::StagedChange,
                format!(
                    "{} is staged and HEAD names no commit to hold it",
                    String::from_utf8_lossy(&staged.path)
                ),
            ));
        }
    }
    return the_untracked_file_is_absent((context, places.root));
}

/// What:
///  Whether a worktree whose references are kept in reftable tables holds a change Git's own removal would refuse.
/// Why:
///  The commit of `HEAD` is in the tables and not in the files this crate reads,
///  so the one question of Git's own proof that the tables keep is asked of Git:
///  whether the index equals the tree of `HEAD`.
///  Everything a person's own change could hide behind is read here first:
///  the index in process,
///  the entries a reset cannot undo,
///  every tracked file settled against the blob its entry names,
///  and the untracked files by the same run every other state makes,
///  so an entry the index marks skip-worktree or assume-unchanged,
///  which hides a changed file from `git status`,
///  is refused before Git is asked anything.
///  A repository whose object names mean more than the files say is refused as the object reader refuses it,
///  so the tree Git compares is one this reading can stand behind.
///
/// # Errors
/// The first state the proof found,
/// as the crate's cleanliness reading names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theProofWhereTheStoreIsReftable(context, places, environment); // throws the CleanRefusal
/// ```
fn the_proof_where_the_store_is_reftable(
    context: &GitContext,
    places: &TheWorktreeToProve<'_>,
    environment: &ConversionEnvironment,
    read_limit: Option<u64>,
) -> Result<u64, CleanRefusal> {
    if the_object_names_are_moved(places.common_dir) {
        // `why_no_object_database` names the file that applies: `shallow`, grafts or replaced objects.
        return Err(CleanRefusal::unreadable(format!(
            "{}; no tree of HEAD is proven here",
            why_no_object_database(places.common_dir)
        )));
    }
    let index = read_the_index(places.git_dir, places.common_dir)?;
    let no_commit: [FlatEntry; 0] = [];
    if let Some(refusal) = entry_a_reset_cannot_undo_of(
        index.entries.as_slice(),
        no_commit.as_slice(),
        index.stats.as_slice(),
    ) {
        return Err(refusal);
    }
    // Check the files against this index just as for a plain HEAD. Only Git can compare
    // the index with the commit in the reftable store, so that comparison follows the walk.
    let files_read: u64 = tree_differs_from_index_by_content_within(
        &ContentTarget {
            root: places.root,
            git_dir: places.git_dir,
            common_dir: places.common_dir,
            environment,
            format: index.format,
        },
        index.stats.as_slice(),
        index.entries.as_slice(),
        (index.index_seconds, Some(index.index_nanos)),
        read_limit,
    )?;
    the_untracked_file_is_absent((context, places.root))?;
    the_index_equals_the_tree_of_head(context, places.root)?;
    return Ok(files_read);
}

/// What:
///  Whether the index holds exactly the tree of `HEAD`,
///  asked of Git because the store that names that tree is not one this crate reads.
/// Why:
///  This is the one fact a reftable repository keeps where this crate's readers cannot reach it,
///  and Git's answer to it is the answer its own removal makes,
///  whose `git status --porcelain` lists a staged change from the same comparison.
///  `--cached` reads the index and compares it with the tree,
///  `--exit-code` is what makes the run say so in its status
///  (`diff_result_code` in `diff.c` reads `exit_with_status`,
///  which only `--quiet` and `--exit-code` set),
///  and `--name-only` prints one path for each difference and no byte of a file,
///  so the run prints what a person reads in the refusal and writes nothing
///  (`builtin/diff-index.c` at Git `v2.56.1`).
///  Exit 0 is the index the commit holds,
///  1 is a difference,
///  and any other status is a reason the proof could not be made,
///  which is refused rather than passed.
///
/// # Errors
/// A staged change,
/// named with the first line Git printed for it,
/// or the reason the run could not be made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theIndexEqualsTheTreeOfHead(context, root); // throws the CleanRefusal
/// ```
fn the_index_equals_the_tree_of_head(
    context: &GitContext,
    root: &Path,
) -> Result<(), CleanRefusal> {
    let run: std::io::Result<GitOutput> = run_git(
        context,
        &GitRequest {
            cwd: root.to_path_buf(),
            arguments: INDEX_AGAINST_HEAD_WORDS
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
            without_prefix: true,
            ..GitRequest::default()
        },
    );
    let output: GitOutput = match run {
        Ok(finished) => finished,
        Err(error) => {
            return Err(CleanRefusal::unreadable(format!(
                "Git could not compare the index with the commit of HEAD ({error})"
            )));
        }
    };
    return match output.code {
        Some(0) => Ok(()),
        Some(1) => Err(CleanRefusal::new(
            CleanRefusalKind::StagedChange,
            format!(
                "Git lists `{}` between the index of {} and the commit of HEAD",
                first_line_of(output.stdout.as_slice()),
                root.display()
            ),
        )),
        other => Err(CleanRefusal::unreadable(format!(
            "Git could not compare the index with the commit of HEAD ({}): {}",
            match other {
                Some(code) => code.to_string(),
                None => String::from("ended without a status"),
            },
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ))),
    };
}

/// What:
///  The first line of Git's answer,
///  trimmed,
///  which is the one change a person reads.
/// Why:
///   `git diff-index` prints one line for each path that differs,
///  and a refusal names the first rather than every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = firstLineOf(stdout);
/// ```
fn first_line_of(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes)
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned();
}

/// What:
///  The words of the one run that answers whether the index equals the tree of `HEAD`.
/// Why:
///   `--cached` compares the index and not the worktree,
///  so this run changes no file,
///  `--exit-code` makes a difference the run's status,
///  and `--name-only` is the first of the paths that differ,
///  which is what a person reads in the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_AGAINST_HEAD_WORDS = ['diff-index', '--cached', '--exit-code', '--name-only', 'HEAD', '--'];
/// ```
const INDEX_AGAINST_HEAD_WORDS: &[&str] = &[
    "diff-index",
    "--cached",
    "--exit-code",
    "--name-only",
    "HEAD",
    "--",
];

/// What:
///  Whether the repository's own files change what an object name means.
/// Why:
///  A replace ref makes `HEAD` name another commit than the loose objects hold,
///  and the object reader refuses a repository holding one
///  (`ObjectDatabase::open`),
///  so a tree Git compares in a repository this proof could not read is not a tree this reading stands behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved = theObjectNamesAreMoved(commonDir);
/// ```
fn the_object_names_are_moved(common_dir: &Path) -> bool {
    let replace: PathBuf = common_dir.join("refs").join("replace");
    if let Ok(mut entries) = std::fs::read_dir(replace.as_path())
        && entries.next().is_some()
    {
        return true;
    }
    return common_dir.join("shallow").exists() || common_dir.join("info/grafts").exists();
}

#[cfg(test)]
#[path = "worktree_clean_a_removals_proof_tests.rs"]
mod tests;
