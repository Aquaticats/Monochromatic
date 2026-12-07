//! What:
//!  The preparation of a commit that goes through the resident service:
//! the private index,
//! the selection UI,
//! the policies,
//!  the settled changes,
//! and the facts the landing needs,
//! for every command line.
//! Why:
//!  The service lands what is prepared here,
//! so the preparation covers every shape of commit:
//! a branch,
//! a detached head or a
//!  branch that does not exist yet,
//! an ordinary commit or the conclusion of a merge,
//! a cherry-pick or a revert,
//! a selection
//!  by path,
//! by `--include`,
//! by `--patch`/`--interactive` or by a pathspec file,
//! and a policy that rewrote a file.
//! Whatever
//!  Git alone can answer (an unmerged index,
//! nothing to commit) is marked for Git to answer in the scratch repository,
//! so its
//!  words and its exit status are the person's.
//! Nothing here locks anything,
//! and nothing is registered
//!  (`doc/planning/cli-git-resident-service.md`,
//! "Landing every command line").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const prepared = await prepare(invocation, checks, request, scratchName, attempt);
//! ```

use crate::commit_conclusion::events_with_changed_summary;
use crate::commit_index::{
    IndexSelection,
    list_changed_index_paths,
    list_unmerged_index_paths,
    prepare_interactive_selection,
    the_private_index_or_refuse,
    write_private_tree,
};
use crate::commit_index_named_worktree_entries::StagedNamedFiles;
use crate::commit_index_staging::{
    elements_at,
    stage_the_named_files,
};
use crate::commit_prepare_part_durations::PreparePartClock;
use crate::commit_selection_staging::add_selected_paths;
use crate::commit_transaction::{
    CommitInvocation,
    TransactionResult,
    TransactionStop,
};
use crate::commit_worktree_records::selected_worktree_records;
use crate::policy_checks::ShippedChecks;
use crate::policy_engine::{
    StageRequest,
    pass_exit_code,
};
use crate::policy_events::PolicyEvent;
/// The object format a repository hashes its blobs under.
use crate::repo_read_layout::ObjectFormat;
use crate::repository_facts::RepositoryFacts;
use crate::service_prepare_changes_config_and_pathspec_steps::{
    changes_of,
    normalized,
};
pub use crate::service_prepare_changes_config_and_pathspec_steps::{
    config_needs_native,
    config_signs,
};
use crate::service_prepare_own_git_steps::{
    base_tree_of,
    stage_the_unmerged_files,
};
use crate::service_prepare_ready_shapes::ReadyShape;
pub use crate::service_prepare_ready_shapes::{
    HandedBackTree,
    NativeInputs,
    Prepared,
    Ready,
    Scratch,
};
use crate::service_prepare_selection_refusals::staged_deletion_ending;
use crate::service_prepare_the_commit_index::{
    IndexBuilt,
    staging_ending,
    the_commit_index,
};
use crate::service_prepare_the_policies::the_policies;
use crate::service_prepare_the_ready_shape::the_ready_shape;
use crate::service_prepare_what_it_reads::{
    Preparation,
    read_the_setup,
};
use crate::service_protocol::Change;
use crate::service_pruned::reach_service_phase;
use crate::service_replay::{
    Retry,
    already_committed_result,
    capture_stamp,
};
use crate::transaction_git::GitContext;
use crate::transaction_journal::{
    AddedPath,
    Conclusion,
};
use crate::transaction_phase::Phase;
use std::ffi::OsString;
use std::path::Path;

/// What the preparation reads that does not change between two preparations of one command.
pub struct PrepareInputs<'a> {
    /// The name of the commit's scratch directory under the Git directory.
    pub scratch_name: &'a str,
    /// Whether an empty commit is asked for.
    pub allow_empty: bool,
    /// The bytes of standard input when a pathspec file is read from it.
    pub standard_input: Option<&'a [u8]>,
    /// Whether this is the first preparation of the command,
    /// which says what a configuration warns about.
    pub first: bool,
    /// The change the first preparation captured,
    /// when the service sent the commit back because the branch moved:
    /// it is
    ///  merged onto the branch as it is now,
    /// and the worktree is not read again.
    pub replay: Option<Retry<'a>>,
}

/// Prepares the commit once against the branch as it is now.
pub fn prepare<F: RepositoryFacts>(
    invocation: &CommitInvocation<'_>,
    checks: &mut ShippedChecks<F>,
    request: &StageRequest,
    inputs: &PrepareInputs<'_>,
) -> Result<Prepared, TransactionStop> {
    let context: &GitContext = invocation.context;
    let cwd: &Path = invocation.cwd;
    let region = invocation.region;
    // The stretches of this preparation, one name at each seam; the Git children inside them are taken out of their figures,
    //  because the step ledger records those apart (`commit_prepare_part_durations.rs`).
    let mut part: PreparePartClock = PreparePartClock::begin("layout");
    let setup: Preparation = read_the_setup(
        invocation,
        inputs.first,
        inputs.scratch_name,
        inputs.standard_input,
        &mut part,
    )?;
    let retry: Option<&Retry<'_>> = inputs.replay.as_ref();
    let index_selection: IndexSelection<'_> = IndexSelection {
        mode: setup.selection.mode,
        pathspecs: setup.pathspecs.as_slice(),
        pathspec_file: setup.pathspec_file.as_deref(),
        pathspec_file_nul: region.pathspec_file_nul,
        stage_into_index: region.include,
        stage_tracked_changes: setup.selection.staged_all,
        base_revision: setup.base.as_str(),
    };
    part.next("stagedDeletions");
    if setup.named && retry.is_none() {
        // Before any private staging, so Git's "nothing to commit" or its force-add hint never stands in for the reason.
        //  The selection is asked as one thing, so a path a `--pathspec-from-file` names reaches this guard exactly as a
        //  path on the command line does (finding `commit-only/staged-deletion-worktree-present`).
        let present: Option<TransactionResult> = staged_deletion_ending(
            context,
            cwd,
            setup.capture.layout.repository_root.as_path(),
            setup.capture.layout.real_index_path.as_path(),
            setup.base.as_str(),
            &index_selection,
        )?;
        if let Some(ending) = present {
            return Ok(Prepared::Ended(ending));
        }
    }
    part.next("index");
    let word_merge_events: Option<PolicyEvent> =
        match the_commit_index(invocation, &setup, &index_selection, retry, inputs.first)? {
            IndexBuilt::Ended(prepared) => return Ok(prepared),
            IndexBuilt::Ready {
                word_merge_events,
            } => word_merge_events,
        };
    part.next("interactive");
    // The bytes are captured now; a retry keeps the stamp of the capture it replays.
    let captured_at: u64 = match retry {
        Some(again) => again.captured.captured,
        None => capture_stamp(),
    };
    // A test removes the staged content here, between the writing and the reading by the policies.
    reach_service_phase(Phase::ServiceStaged)?;
    // What: The private index this command staged, asked at the start of every read that builds what the commit lands.
    //  Why: `git write-tree` answers with the empty tree for an index that is gone, and a listing against it names every path of
    //  the base as deleted, so a commit that read such a copy landed a tree that held nothing and reported success
    //  (`commit_index_listings.rs`, `the_private_index_or_refuse`). The commit's scratch tree can go while this command waits,
    //  because the service removes one it answered, a sweep takes an abandoned one, and an attempt that ended leaves its own; the
    //  person's index is never written by this command, so the sentence says what they still have. Each question stands where its
    //  own read starts, so no read is left after a question that a later loss can take the answer of.
    let commit_index: &Path = setup.indexes.commit_index.as_path();
    the_private_index_or_refuse(commit_index)?;
    if (region.interactive || region.patch) && retry.is_none() {
        prepare_interactive_selection(
            context,
            cwd,
            setup.indexes.commit_index.as_path(),
            setup.indexes.object_directory.as_path(),
            region.patch,
            &index_selection,
        )?;
    }
    part.next("conclusionState");
    // What: `the_ready_shape` reads the conclusion state and builds the record every ending of this preparation shares.
    // Why: a retry is compared against the state read here, and each ending needs the same pathspecs, reference and scratch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [shape, statePresent] = theReadyShape(invocation, setup, capturedAt);
    // ```
    let (shape, state_present): (ReadyShape, bool) =
        the_ready_shape(invocation, &setup, captured_at)?;
    // Files still unmerged when the commit names no paths: Git refuses here (`builtin/commit.c:348`, `refresh_cache_or_die`, which
    //  exits with "Committing is not possible because you have unmerged files"). The owner's rule is "Warn and finish the merge"
    //  (2026-11-03), so the working copy of each unmerged file is staged in the commit's private index, exactly as `git add` stages
    //  it, and the commit that follows is the one Git would have built for a resolved merge. The files are named in the warning.
    part.next("unmergedFiles");
    let unmerged_files: Vec<Vec<u8>> =
        list_unmerged_index_paths(context, cwd, setup.indexes.commit_index.as_path())?;
    stage_the_unmerged_files(context, cwd, &setup.indexes, unmerged_files.as_slice())?;
    // What: the selected worktree files this preparation writes into the private index in process, which makes each
    //  one of them a candidate before any `git add` stages anything.
    // Why:  a policy reads a candidate only as an entry of the private index against the recorded base, so without
    //  this a commit that names its files knew no correction until `git add` had staged every one of them,
    //  and each corrected file was read and hashed twice inside one commit (`SPEC.md`, "Explicit-path commit").
    //  A retry rebuilds the index from the change it captured and stages nothing from the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = retry ? StagedNamedFiles.none() : await stageTheNamedFiles({...});
    // ```
    part.next("namedWorktree");
    let staged: StagedNamedFiles = if retry.is_none() {
        match stage_the_named_files(context, cwd, &setup, &index_selection) {
            Ok(staged) => staged,
            Err(stop) => return staging_ending(stop).map(Prepared::Ended),
        }
    } else {
        StagedNamedFiles::none()
    };
    part.next("changedPaths");
    // A test removes the private index here, between the staging's own question and the change list below.
    reach_service_phase(Phase::ServiceChangedPathsRead)?;
    let candidate_paths: Vec<Vec<u8>> = list_changed_index_paths(
        context,
        cwd,
        setup.indexes.commit_index.as_path(),
        setup.base.as_str(),
        setup.indexes.object_directory.as_path(),
    )?;
    // Nothing to commit is Git's to say, and an amend or an empty commit that was asked for is not nothing.
    if candidate_paths.is_empty() && !inputs.allow_empty && !setup.amends {
        if retry.is_some() {
            // Commits that landed meanwhile hold everything this one changes.
            return Ok(Prepared::Ended(already_committed_result(
                setup.reference.short().spoken().as_str(),
            )));
        }
        return Ok(Prepared::Ready(shape.by_git(
            setup.capture,
            Vec::new(),
            None,
            Vec::new(),
            invocation.arguments.to_vec(),
            setup.scratch,
        )));
    }
    part.next("policies");
    // What: `the_policies` runs the checks over the commit's own index and hands back the checks the records are read through.
    // Why: a selection the person made leaves them read-only, and a policy that refused the commit decides the exit status here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [private, pass, changedPasses, changedPaths] = thePolicies(invocation, checks, request, setup, candidatePaths);
    // ```
    let (private, pass, changed_passes, changed_paths) = the_policies(
        invocation,
        checks,
        request,
        &setup,
        candidate_paths.as_slice(),
        &staged,
    )?;
    let code: i32 = pass_exit_code(pass.events.as_slice(), pass.end);
    if code != 0 {
        return Ok(Prepared::Ended(TransactionResult {
            events: pass.events,
            exit_code: code,
            landed_oid: None,
            uses_lfs: false,
        }));
    }
    // What: the second seam of the selection's staging: the named paths the pass left alone, staged by the same start
    //  and with the same words as before.
    // Why:  a path the pass corrects was staged in process and then written over by the pass's own two starts, so
    //  `git add` stages it for nothing and reads it a second time; every other named path needs Git, because a path
    //  nothing staged may be one an ignore rule covers, a path the worktree no longer holds is staged as its deletion,
    //  and a link, an executable file or a submodule is a mode Git decides.
    //  An empty list stages nothing and starts nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!staged.isEmpty) await addSelectedPaths({...indexSelection, pathspecs: untaken(indexSelection, staged)});
    // ```
    part.next("selectionStaged");
    if staged.is_taken() {
        // What: the elements this preparation staged in process which the pass left alone.
        // Why:  their entry names the bytes this process read, and only `git add` can write that blob and record the
        //  file's stat data, so a path the pass did not correct is staged by the start that staged it before.
        //  A path the pass corrected was overwritten by the pass's own two starts, and naming it to `git add` would
        //  read and hash it a second time for nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = staged.taken.filter((at) => !changedPaths.includes(staged.spelled[at]));
        // ```
        let mut left: Vec<usize> = Vec::with_capacity(staged.taken.len());
        for at in &staged.taken {
            let Some(path) = staged.spelled.get(*at) else {
                continue;
            };
            if changed_paths
                .iter()
                .any(|corrected| return corrected == path)
            {
                continue;
            }
            left.push(*at);
        }
        let rest: Vec<OsString> = elements_at(&index_selection, left.as_slice());
        let remainder: IndexSelection<'_> = IndexSelection {
            pathspecs: rest.as_slice(),
            ..index_selection
        };
        if let Err(stop) = add_selected_paths(
            context,
            cwd,
            setup.capture.layout.repository_root.as_path(),
            &setup.indexes,
            &remainder,
        ) {
            return staging_ending(stop).map(Prepared::Ended);
        }
    }
    part.next("worktreeRecords");
    let repository_root: &Path = setup.capture.layout.repository_root.as_path();
    let install = private.content.install_changes();
    // What: the object format the records' blob names are computed under, read from the name the capture took.
    // Why:  a record's original blob is computed here in process, and a name in the other format matches no
    //       entry, so every correction of such a repository would silently stay out of the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = objectFormatFromName(setup.capture.layout.object_format);
    // ```
    let format: ObjectFormat = ObjectFormat::from_name(setup.capture.layout.object_format.as_str());
    let records: Vec<AddedPath> = selected_worktree_records(
        context,
        cwd,
        repository_root,
        setup.indexes.commit_index.as_path(),
        format,
        install.as_slice(),
    )?;
    // Corrections that removed every change leave nothing to commit: the copies are reconciled and the person is told.
    let eligible: bool = !install.is_empty()
        && !region.allow_empty
        && !setup.amends
        && !setup.selection.concludes_sequencer;
    part.next("treeCheck");
    if eligible && !setup.unborn {
        let intended: String = write_private_tree(
            context,
            cwd,
            setup.indexes.commit_index.as_path(),
            setup.indexes.object_directory.as_path(),
        )?;
        let base_tree: String = base_tree_of(context, cwd, setup.base.as_str())?;
        if base_tree == intended {
            return normalized(
                invocation,
                &setup.capture,
                setup.base.as_str(),
                &candidate_paths,
                records.as_slice(),
                &(pass.events, changed_passes, changed_paths),
            );
        }
    }
    part.next("changes");
    let mut events: Vec<PolicyEvent> = events_with_changed_summary(
        pass.events.clone(),
        changed_passes,
        changed_paths.as_slice(),
    );
    events.extend(word_merge_events);
    let changes: Option<Vec<Change>> =
        if setup.config_native || setup.unborn || setup.detached || state_present {
            None
        } else {
            // The change list the service builds the commit from asks at its own start, as the paths listing before it does.
            the_private_index_or_refuse(setup.indexes.commit_index.as_path())?;
            changes_of(context, cwd, &setup.indexes, setup.base.as_str())?
        };
    let forced: bool =
        setup.config_native || setup.unborn || setup.detached || state_present || changes.is_none();
    // A commit of named paths leaves the merge or cherry-pick whose state it does not conclude in progress.
    let conclusion_kind: Conclusion = setup.capture.layout.conclusion;
    let leaves_open: Option<Conclusion> =
        if setup.named && matches!(conclusion_kind, Conclusion::Merge | Conclusion::CherryPick) {
            Some(conclusion_kind)
        } else {
            None
        };
    let mut ready: Box<Ready> = shape.by_git(
        setup.capture,
        events,
        changes,
        records,
        pass.arguments.clone(),
        setup.scratch,
    );
    ready.needs_native = forced;
    // A path in conflict that the commit takes is committed with the bytes the worktree holds, markers included.
    for path in setup.unmerged_before {
        if candidate_paths.contains(&path) {
            ready.committed_conflicted.push(path);
        }
    }
    ready.committed_conflicted.extend(unmerged_files);
    ready.leaves_open = leaves_open;
    return Ok(Prepared::Ready(ready));
}

/// Controls for the staging start of unmerged files.
#[cfg(test)]
#[path = "service_prepare_tests.rs"]
mod tests;
