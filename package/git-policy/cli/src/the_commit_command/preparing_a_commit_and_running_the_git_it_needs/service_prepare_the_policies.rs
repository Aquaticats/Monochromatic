//! What:
//!  The policies a preparation runs over the commit's own index:
//!  the checks and their facts,
//!  the convergence when the selection leaves them free to change files,
//!  and the finding a refusal of the person's own selection ends as.
//! Why:
//!   A selection the person made leaves the policies read-only,
//!  so the commit is exactly what was chosen,
//!  while a commit of the whole index lets them correct the files and say how many passes that took;
//!  neither path writes the live index,
//!  and both hand back what the copies of the worktree records are made from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [private, pass, changedPasses, changedPaths] = thePolicies(invocation, checks, request, setup, candidatePaths);
//! ```

use super::service_prepare_what_it_reads::Preparation;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_convergence::{
    CommitConvergence,
    CommitConvergenceInput,
    converge_commit_policies,
};
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_facts::PrivateIndexFacts;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_named_worktree_entries::StagedNamedFiles;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::{
    CommitInvocation,
    TransactionStop,
    base_object,
    private_checks,
    settled_passes,
    staged_at_base,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::private_index_stage::PrivateStage;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::StageRequest;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::one_complete_policy_pass::{
    PassResult,
    run_policy_pass,
};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;

/// What:
///  Runs the policies over the commit's own index,
///  and answers with the checks the worktree records are read through,
///  what the pass came to,
///  how many correction passes changed files,
///  and the paths those passes changed.
/// Why:
///   The caller needs the checks' sanitized content for the worktree records,
///  and needs to know the moment a policy refused the commit,
///  which `pass_exit_code` says and the caller turns into an ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePolicies(invocation, checks, request, setup, candidatePaths): [ShippedChecks, PassResult, number, Uint8Array[]]
/// ```
pub(crate) fn the_policies<'a, F: RepositoryFacts>(
    invocation: &CommitInvocation<'_>,
    checks: &'a mut ShippedChecks<F>,
    request: &StageRequest,
    setup: &Preparation,
    candidate_paths: &[Vec<u8>],
    staged: &mut StagedNamedFiles,
) -> Result<
    (
        ShippedChecks<PrivateIndexFacts<&'a mut F>>,
        PassResult,
        u64,
        Vec<Vec<u8>>,
    ),
    TransactionStop,
> {
    let context: &GitContext = invocation.context;
    let cwd: &Path = invocation.cwd;
    // What: the named files the preparation read in process are the candidates' own bytes, so no policy starts Git for
    //  one of them.
    // Why:  the entry written in process names an object no start has written yet, and the bytes this command holds are
    //  the bytes the entry names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const private = privateChecks({..., candidates: stagedAtBase(base, candidatePaths), known: staged.bytes });
    // ```
    let mut private: ShippedChecks<PrivateIndexFacts<&mut F>> = private_checks(
        checks,
        setup.indexes.commit_index.as_path(),
        setup.indexes.object_directory.as_path(),
        setup.capture.layout.real_index_path.as_path(),
        staged_at_base(base_object(&setup.capture)?, candidate_paths),
        staged.bytes.clone(),
    );
    // A selection the person made leaves the policies read-only: they report, and the commit is exactly what was chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [pass, changedPasses, changedPaths] = setup.selection.readOnly ? [runPolicyPass(request, private), 0, []] : converge(...);
    // ```
    let (pass, changed_passes, changed_paths): (PassResult, u64, Vec<Vec<u8>>) =
        if setup.selection.read_only {
            private.can_apply_patches = false;
            (run_policy_pass(request, &mut private), 0, Vec::new())
        } else {
            let outcome: CommitConvergence = converge_commit_policies(CommitConvergenceInput {
                request,
                checks: &mut private,
                stage: PrivateStage {
                    context,
                    cwd,
                    index: setup.indexes.commit_index.as_path(),
                    object_directory: Some(setup.indexes.object_directory.as_path()),
                },
                // What: the commit's own pack, so a corrected pass's bytes join it.
                // Why:  the pack already holds the worktree's bytes, and adding them here is what removes a pass's
                //  `git hash-object` start.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pack: staged.pack ?? undefined
                // ```
                pack: staged.pack.as_mut(),
            });
            let passes: u64 = settled_passes(&outcome.convergence);
            (outcome.pass, passes, outcome.changed_paths)
        };
    // What: `(private, pass, changed_passes, changed_paths)` hands the caller the checks, the pass and what the passes changed.
    // Why: the worktree records are read out of the checks' content, and the exit code decides whether the commit goes on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [private, pass, changedPasses, changedPaths];
    // ```
    return Ok((private, pass, changed_passes, changed_paths));
}
