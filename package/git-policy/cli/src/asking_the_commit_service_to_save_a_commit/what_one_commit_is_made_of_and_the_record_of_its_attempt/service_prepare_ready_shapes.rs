//! What:
//!  The shapes a service preparation hands back:
//! the scratch directory that removes itself,
//! what a preparation came to
//!  (conflict,
//! ended,
//! ready),
//! the inputs of the native Git run,
//! the `Ready` record,
//! and the record that builds a `Ready` for the ways out that share their parts.
//! Why:
//!  The preparation (`service_prepare.rs`),
//! the replay of captured changes and the commit loop all speak in these;
//! they sit in a file that uses none of those.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Prepared = Conflict | Ended | Ready; type Ready = { repository, reference, base, changes, events, inputs, scratch, ... }
//! ```

/// The names the scratch places are made under,
///  which this program states and the library spells none of.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionResult;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::{
    Removal,
    SCRATCH_REMOVAL_CEILING,
    remove_within,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::prepare_commit_scratch_holding;
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::uses_lfs;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{Change, Cleanup};
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::{
    AddedPath,
    Conclusion,
    TransactionMode,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
/// The commit's scratch directory:
/// the private indexes and Git's scratch repository,
/// and who removes it.
/// The resident service removes it once the landing that reads it is over,
/// when that landing put the commit on the branch (`held_by_the_service`);
/// a request the service answered as not landed leaves the tree to this process,
/// which reads the private index of the attempt for the rebuild and then removes it itself.
/// A command that never handed it over,
/// because the service refused it or because the preparation stopped where it was,
/// removes it itself as it goes out of scope,
/// bounded by `SCRATCH_REMOVAL_CEILING`,
/// and a tree that removal leaves behind is inside the repository scratch directory the sweep covers.
/// Why not here on the ordinary path:
/// a recursive removal after the commit landed waited on the person
/// (one `unlinkat` of 2.5 s in a shaped fixture,
/// `doc/planning/cli-git-commit-latency-under-many-agents.md`),
/// while nothing after it needed the bytes.
pub struct Scratch(
    /// Where the tree is.
    pub PathBuf,
    /// Whether the service holds it,
    /// so this process must leave it alone.
    pub bool,
    /// The renewal that keeps the tree from aging out while this command lives,
    /// and that stops when this value goes.
    pub Option<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_renewal::ScratchRenewal>,
);

impl Scratch {
    /// What:
    ///  The commit's scratch directory,
    ///  made where the sweep of the repository scratch directory covers it,
    ///  and renewed while this command lives.
    /// Why:
    ///   A directory there is collected after a day even if this command is killed at any instruction and no service ever holds
    ///  it,
    ///  which a directory in the worktree's Git directory is not,
    ///  and the renewal is what tells a later command whether this one still runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const scratch = makeScratch(commonDir, gitDir, name);
    /// ```
    pub fn make(
        common_dir: &Path,
        git_dir: &Path,
        name: &str,
    ) -> std::io::Result<Self> {
        // The tree is claimed as it is made, so the renewal below takes the claim the making already gave it and no sweep
        //  can find a made tree unheld.
        let (path, claim): (
            PathBuf,
            Option<crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree>,
        ) = prepare_commit_scratch_holding(
            common_dir,
            git_dir,
            name,
            SCRATCH_REMOVAL_CEILING,
            SCRATCH_PLACES,
        )?;
        let renewal: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_renewal::ScratchRenewal =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_renewal::ScratchRenewal::start_marking_and_holding(
                path.as_path(),
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::SCRATCH_REFRESH_EVERY,
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::renew,
                claim,
            );
        return Ok(Self(path, false, Some(renewal)));
    }

    /// What:
    ///  Records whether the service holds the directory,
    ///  so this process must not remove a held one.
    /// Why:
    ///   A landing that puts the commit on the branch is the service's claim on the directory,
    ///  and the service removes it once that landing is over;
    ///  every other answer leaves the directory to this process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scratch.heldByTheService(theServiceLandedTheCommit);
    /// ```
    pub fn held_by_the_service(
        &mut self,
        held: bool,
    ) {
        self.1 = held;
    }
}

impl Drop for Scratch {
    /// Removes the directory a command that never handed it over leaves,
    /// and waits for it no longer than a scratch removal may take.
    fn drop(&mut self) {
        if self.1 {
            return;
        }
        let _removed: Removal = remove_within(self.0.as_path(), SCRATCH_REMOVAL_CEILING);
    }
}

/// A tree the service answered it did not land,
///  removed by this command when the answer's arm ends.
/// Why:
///   The tree is this command's again,
///  and it is read while the arm runs,
///  so the removal waits for the arm to end.
///  It runs here and now,
///  bounded by `SCRATCH_REMOVAL_CEILING`,
///  and not as a task of this process's runtime:
///  the arm is the last thing a commit that stops here does,
///  and the command then ends with `std::process::exit`,
///  which ends a task that has not run,
///  which left the whole tree in the repository until a sweep found it two hours later.
///  Such a task also needs a worker,
///  and the first worker this command asks for is one this drop builds,
///  so a build that outlasted `BUILD_DEADLINE` left the tree the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HandedBackTree { #path; [Symbol.dispose]() { removeWithin(#path, SCRATCH_REMOVAL_CEILING); } }
/// ```
pub struct HandedBackTree(pub(crate) PathBuf);

impl Drop for HandedBackTree {
    /// What:
    ///  Removes the tree the service handed back,
    ///  and waits for it no longer than a scratch removal may take.
    /// Why:
    ///  Nothing this command does after it needs the tree,
    ///  and a command that ended is not one a later sweep can ask whether its removal ran.
    fn drop(&mut self) {
        // What: `remove_within` removes this one entry on a thread of its own and answers what became of it at the ceiling.
        // Why:  the command is not held by a device that stalls, and it does not hand the removal to a thread nothing waits for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removed = removeWithin(this.#path, SCRATCH_REMOVAL_CEILING);
        // ```
        let _removed: Removal = remove_within(self.0.as_path(), SCRATCH_REMOVAL_CEILING);
    }
}

/// What a preparation came to.
pub enum Prepared {
    /// The policies stopped the commit,
    /// or the preparation itself found the commit's ending (a staged deletion that is still on disk,
    /// a normalization that removed every change).
    Ended(TransactionResult),
    /// The change is ready to land.
    Ready(Box<Ready>),
    /// A retry could not merge the captured change onto the branch;
    /// nothing was changed.
    Conflict(Box<ReplayConflict>),
}

/// What real Git needs from the preparation to build the commit in a scratch repository.
pub struct NativeInputs {
    /// The invocation capture the scratch repository is made from.
    pub capture: InvocationCapture,
    /// The arguments after the policies' fixed transforms.
    pub arguments: Vec<OsString>,
    /// The positional pathspecs of the command line,
    /// which the private index already holds,
    /// each with its own bytes.
    pub pathspecs: Vec<OsString>,
    /// Whether the line commits named paths or the index.
    pub mode: TransactionMode,
    /// Whether `-a` staged tracked changes into the private index.
    pub staged_all: bool,
    /// Whether the private index already holds a selection by `--include`,
    /// `--patch`,
    /// `--interactive`.
    pub selected_privately: bool,
    /// The private index the policies settled.
    pub commit_index: PathBuf,
}

/// Everything a landing needs,
/// from one preparation.
pub struct Ready {
    /// The worktree root.
    pub repository: PathBuf,
    /// The common Git directory.
    pub common_dir: PathBuf,
    /// The branch,
    /// or `HEAD` for a detached head.
    /// The branch reference,
    /// by the bytes Git printed for its name.
    pub reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    /// The commit prepared against;
    /// the all-zero name for a branch that does not exist yet.
    pub base: String,
    /// The changes between the base and the private index,
    /// when the embedded route can carry them;
    /// nothing when a name is not text,
    /// a mode is not an ordinary file,
    /// a symbolic link or an executable,
    /// or there are too many.
    pub changes: Option<Vec<Change>>,
    /// The exact path names the command asked this commit to record,
    /// at repository-relative paths;
    /// empty when it named none or only a pattern.
    pub(crate) named_paths: Vec<Vec<u8>>,
    /// The policies' events,
    /// with the fix summary when a correction changed a file.
    pub events: Vec<PolicyEvent>,
    /// Whether the repository uses Git LFS.
    pub uses_lfs: bool,
    /// The commit's scratch directory,
    /// kept until the commit is landed because Git's scratch repository lives in it.
    pub scratch: Scratch,
    /// Whether only Git can build this commit:
    /// the configuration asks for something the service does not embed,
    /// or the head,
    /// the branch or the state is not an ordinary one,
    /// or Git alone can say what the line means.
    pub needs_native: bool,
    /// What real Git needs to build the commit,
    /// or what the embedded route needs to make its tree.
    pub inputs: NativeInputs,
    /// The files a policy rewrote that the worktree receives once the commit has landed.
    pub worktree_records: Vec<AddedPath>,
    /// What:
    ///  The proven winning commit a retry merges onto,
    ///  when the branch moved before files follow.
    /// Why:
    ///  Only its exact tree bytes may be accepted beside the original input,
    ///  so a genuine worktree edit stays kept.
    pub(crate) winning_commit: Option<String>,
    /// The conclusion state the landing removes,
    /// for the commit that concludes a merge,
    /// a cherry-pick or a revert.
    pub cleanup: Option<Cleanup>,
    /// Whether the person chose what to commit interactively,
    /// so that a rebuild keeps the private index holding that choice and asks no selection option again.
    pub interactive: bool,
    /// Whether a moved branch makes another build on the new tip meaningless (a conclusion).
    /// Why:
    ///   A conclusion's parents come from the state the worktree holds,
    ///  so the same build makes it on the tip as it is now;
    ///  a branch that did not exist is not one of these:
    ///  the change captured against it is a whole root tree,
    ///  which the replay puts on the branch as it is now.
    pub fixed_parents: bool,
    /// When the worktree's bytes were captured (`service_replay::capture_stamp`);
    /// a retry keeps the first capture's stamp.
    pub captured_at: u64,
    /// The paths this commit commits that the unfinished merge or pick left in conflict.
    /// Their worktree bytes,
    /// conflict markers included,
    /// are what is committed;
    /// the person is warned once the commit has landed (`conflicted_path_warning`).
    pub committed_conflicted: Vec<Vec<u8>>,
    /// The tracked paths deleted in the working tree that a merge conclusion does not stage,
    /// so the commit keeps them and the person is warned once the commit has landed.
    pub(crate) left_out_deletions: Vec<Vec<u8>>,
    /// The operation a commit of named paths leaves in progress:
    /// the merge,
    /// the cherry-pick or the revert whose state the commit does not conclude.
    /// The person is told once the commit has landed.
    pub leaves_open: Option<Conclusion>,
    /// What the merge,
    /// cherry-pick or revert state named when this commit was prepared,
    /// so a replay made on a later tip concludes the same operation;
    /// nothing when the commit concluded none.
    /// Why:
    ///   A conclusion's parents come from that state,
    /// and another command that concluded or abandoned the operation leaves nothing to conclude,
    /// so the commit is refused rather than becoming an ordinary commit of the same tree
    /// (`service_replay.rs`,
    /// `Captured::conclusion`).
    pub conclusion_state: Option<String>,
}

impl Ready {
    /// What:
    ///  The exact path names the command asked this commit to record,
    ///  as owned paths.
    /// Why:
    ///  A request carries paths,
    ///  and the preparation records them as the bytes Git listed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ready.named_paths.map((bytes) => pathFromBytes(bytes))
    /// ```
    pub(crate) fn named_paths_as_paths(&self) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = Vec::with_capacity(self.named_paths.len());
        for path in &self.named_paths {
            paths.push(PathBuf::from(
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(path),
            ));
        }
        return paths;
    }
}

/// What:
///  What every `Ready` of one preparation shares:
/// the pathspecs,
/// the selection mode,
/// the private index,
/// the branch and base the preparation announced,
/// the cleanup of the conclusion state and the stamps.
/// Why:
///  The preparation makes a `Ready` on two of its ways out;
/// one record builds both,
/// so the two are the same by construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shape = { pathspecs, mode, stagedAll, selectedPrivately, commitIndex, reference, announcedBase, cleanup, interactive, fixedParents, capturedAt };
/// const ready = byGit(shape, taken, events, changes, records, args, scratch);
/// ```
pub(crate) struct ReadyShape {
    /// The positional pathspecs,
    /// each with its own bytes.
    pub(crate) pathspecs: Vec<OsString>,
    /// Whether the line commits named paths or the index.
    pub(crate) mode: TransactionMode,
    /// Whether `-a` staged tracked changes into the private index.
    pub(crate) staged_all: bool,
    /// Whether the private index already holds a selection.
    pub(crate) selected_privately: bool,
    /// The private index the commit is built from.
    pub(crate) commit_index: PathBuf,
    /// The branch reference the preparation announced,
    /// by the bytes Git printed for its name.
    pub(crate) reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    /// The base the preparation announced.
    pub(crate) announced_base: String,
    /// The conclusion state to remove after the landing.
    pub(crate) cleanup: Option<Cleanup>,
    /// Whether an interactive selection was made.
    pub(crate) interactive: bool,
    /// Whether the parents of the commit are fixed.
    pub(crate) fixed_parents: bool,
    /// The stamp of the capture.
    pub(crate) captured_at: u64,
    /// What the merge,
    /// cherry-pick or revert state named,
    /// nothing when the preparation concluded none.
    pub(crate) conclusion_state: Option<String>,
}

/// Builders of a `Ready` from a shape.
impl ReadyShape {
    /// The inputs of the native Git run for an invocation capture and the arguments after the policies' transforms.
    pub(crate) fn native_inputs(
        &self,
        arguments: Vec<OsString>,
        captured: InvocationCapture,
    ) -> NativeInputs {
        return NativeInputs {
            arguments,
            pathspecs: self.pathspecs.clone(),
            mode: self.mode,
            staged_all: self.staged_all,
            selected_privately: self.selected_privately,
            commit_index: self.commit_index.clone(),
            capture: captured,
        };
    }

    /// A preparation that Git builds:
    /// the `Ready` that needs the native run.
    pub(crate) fn by_git(
        &self,
        taken: InvocationCapture,
        events: Vec<PolicyEvent>,
        changes: Option<Vec<Change>>,
        records: Vec<AddedPath>,
        arguments: Vec<OsString>,
        scratch_dir: Scratch,
    ) -> Box<Ready> {
        return Box::new(Ready {
            repository: taken.layout.repository_root.clone(),
            common_dir: taken.layout.common_dir.clone(),
            reference: self.reference.clone(),
            base: self.announced_base.clone(),
            changes,
            named_paths: Vec::new(),
            events,
            uses_lfs: taken.layout.config_snapshot.as_ref().is_none_or(uses_lfs),
            scratch: scratch_dir,
            needs_native: true,
            inputs: self.native_inputs(arguments, taken),
            worktree_records: records,
            winning_commit: None,
            cleanup: self.cleanup.clone(),
            interactive: self.interactive,
            fixed_parents: self.fixed_parents,
            captured_at: self.captured_at,
            committed_conflicted: Vec::new(),
            left_out_deletions: Vec::new(),
            leaves_open: None,
            conclusion_state: self.conclusion_state.clone(),
        });
    }
}

/// The first commit on the branch since the preparation base that changed one of the conflicting paths.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandedFirst {
    /// Its abbreviated name,
    /// as Git abbreviates it in this repository.
    pub short: String,
    /// Its subject.
    pub subject: String,
}

/// A retry that could not combine the captured change with the branch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayConflict {
    /// The conflicting paths in Git's byte order,
    /// as the exact bytes Git reported.
    pub paths: Vec<Vec<u8>>,
    /// The commit that landed first on them,
    /// when it could be found.
    pub landed: Option<LandedFirst>,
    /// The Git directory of the worktree,
    /// where a saved message is kept.
    pub git_dir: PathBuf,
}

/// The scratch directory and its two controls stay out of the release executable.
#[cfg(test)]
#[path = "service_prepare_ready_shapes_tests.rs"]
mod tests;
