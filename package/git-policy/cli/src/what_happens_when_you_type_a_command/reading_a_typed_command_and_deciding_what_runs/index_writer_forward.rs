//! What:
//!  Running a forwarded index writer as a child of the wrapper:
//!  wait for the commit service's own hold on the index,
//! complete an isolated merge when one applies,
//! run real Git
//!  (again when the service took the index first),
//! and report its status.
//! Why:
//!  A writer competes for the index only through Git's own `index.lock`,
//! as it does without the wrapper;
//! the one holder
//!  that is waited for is the commit service,
//! whose hold ends by itself.
//! The wrapper stays alive around Git so that a
//!  run the service beat to the lock can be started again and so that a merge the staged index would make Git refuse can
//!  be completed.
//! A command that needs neither replaces the process with Git.
//!  The two records it hands around,
//!  what a coordinated forward carries and how it ended,
//!  stand in `running_the_real_git_program/what_a_finished_command_hands_back_and_what_a_forward_carries/a_finished_command.rs`,
//!  which this file and the files that read what a command left all use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await waitForServiceHold({ realIndex, command });
//! await runGitWithWorktreeCopy({ args, gitPath, environment });
//! ```

use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::abort_recheck::recheck_before_the_command;
/// The second measurement of an abort or a skip,
/// owed immediately before Git starts.
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// The resolved forwarded command.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand;
/// The once-per-process Git version check.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_version::check_git_version;
/// The index a command writes.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::landing_location::{
    LandingLocation,
    resolve_landing_location,
};
/// Starting a command again when the commit service took the index first.
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_hold_retry::{
    may_run_again,
    run_again_while_service_holds,
};
/// The wait for the commit service's own hold on the index.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::waiting_for_the_services_hold::wait_for_service_hold_here;
/// The removal of a lock nothing holds,
/// before the command waits for it or Git refuses it.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_dead_lock_before_a_command_begins::remove_a_dead_lock_in_the_way;
/// The wait for any program's hold on the index lock,
/// before a merge that native Git runs.
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_here;
/// The classification of index writers.
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::does_a_command_write_the_index::is_index_writer;
/// What a coordinated forward carries,
/// and how it ended.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::{
    CoordinatedForward,
    CoordinatedRun,
};
/// A merge the staged index would make native Git refuse,
/// completed without disturbing the staged work.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{IsolatedMerge, IsolatedMergeInput};
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation::run_isolated_merge;
/// The word-level second pass for the conflicts a merge,
/// rebase,
/// cherry-pick or revert created.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_watch::{Watch, watch_before};
/// A pull that merges,
/// split into its fetch and its merge so the merge is completed in isolation.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::pull_isolation::{
    PullStep,
    pull_step,
};
/// The failure event rendered for standard error.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::{
    EngineFailureCode,
    render_engine_failure,
};
/// Running real Git for the location query.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Running real Git,
/// settling the linked-worktree copy around it when one applies.
/// The repository shape the invocation selects.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::run_forwarded_git;
/// `OsString` is owned operating-system text of raw bytes.
use std::ffi::OsString;
/// Writing the merge's own output.
use std::io::Write;
/// The callback that stages the merge's corrections in the private index.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward_stage_corrections::stage_corrections_in_the_private_index;

/// The notice naming what a command overwrote outside the worktree.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_outside_overwritten::outside_watch_notice;

/// What:
///  The location of the real index a command writes,
/// or nothing when the command writes none that the commit service holds.
/// Why:
///   Only a command that writes the worktree's own index competes with the service's landing;
/// a command outside a repository,
/// or one writing another index file,
/// has nothing to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!isIndexWriter(command) || location.indexPath !== location.realIndexPath) return undefined;
/// ```
fn written_real_index(
    context: &GitContext,
    command: &ResolvedCommand,
) -> Result<Option<LandingLocation>, String> {
    if !is_index_writer(command) {
        return Ok(None);
    }
    let global: &[OsString] = &command.arguments[..command.subcommand_index];
    let Some(location) = resolve_landing_location(context, global)? else {
        return Ok(None);
    };
    if location.index_path != location.real_index_path {
        return Ok(None);
    }
    return Ok(Some(location));
}

/// What:
///  What a coordinated forward left for the work after the command:
///  its own ending,
///  or the status it ran with and what the second pass and the sweep read.
/// Why:
///   A command that ran may have stopped on a conflict,
///  and what follows that run is a step of the top level,
///  so this run answers with what that step reads
///   and not with an answer already decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeTheSecondPass = { ended: CoordinatedRun } | { ran: { status: number; watch?: Watch; mergeWindow?: [GitContext, LandedWindow] } };
/// ```
pub(crate) enum BeforeTheSecondPass {
    /// The run ended here,
    /// and this is its whole answer.
    Ended(CoordinatedRun),
    /// The command ran with this status,
    /// and what it left is the second pass's to read.
    Ran {
        /// The status Git exited with.
        status: i32,
        /// The unmerged paths the index held before the command.
        watch: Option<Watch>,
        /// The branch as a merge found it,
        /// for the sweep once the operation has ended.
        merge_window: Option<(
            GitContext,
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::LandedWindow,
        )>,
    },
}

/// What:
///  Run the forward when it stays alive around Git,
/// and say when it does not.
/// Why:
///   `forwardToRealGit`:
/// a writer waits for the service's hold,
/// runs Git as a child,
/// and returns Git's status;
/// a merge
///  that native Git would refuse only for the staged index is completed first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function forwardToRealGit({ args, gitPath, identity }): Promise<void>;
/// ```
pub(crate) fn run_coordinated_forward(
    typed: &CoordinatedForward,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> BeforeTheSecondPass {
    // The context runs the location query with the same overlay as the command.
    let context: GitContext = GitContext {
        real_git: typed.real_git.clone(),
        overlay: typed.overlay.clone(),
        global_prefix: Vec::new(),
        // The location query sends no input, so no scratch directory is needed.
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let location: LandingLocation = match written_real_index(&context, &typed.command) {
        Ok(Some(found)) => found,
        Ok(None) => {
            // A copy keeps the wrapper alive around Git; otherwise the caller may replace the process,
            //  unless what stood outside the worktree must be named after the run.
            let Some(facts) = typed.copy.as_ref() else {
                if typed.outside_watch.is_none() {
                    return BeforeTheSecondPass::Ended(CoordinatedRun::NotCoordinated);
                }
                let run: ForwardedRun = run_forwarded_git(
                    typed.real_git.as_path(),
                    typed.arguments.as_slice(),
                    typed.overlay.as_slice(),
                    None,
                    forced_arm,
                );
                write_outside_watch_notice(typed.outside_watch.as_ref().map(Vec::as_slice));
                return BeforeTheSecondPass::Ended(from_forwarded(run));
            };
            let run: ForwardedRun = run_forwarded_git(
                typed.real_git.as_path(),
                typed.arguments.as_slice(),
                typed.overlay.as_slice(),
                Some(facts),
                forced_arm,
            );
            write_outside_watch_notice(typed.outside_watch.as_deref());
            return BeforeTheSecondPass::Ended(from_forwarded(run));
        }
        Err(reason) => {
            return BeforeTheSecondPass::Ended(failed_with(
                EngineFailureCode::ContentUnavailable,
                reason.as_str(),
            ));
        }
    };
    // The version check runs once per process, before the first work that depends on Git's behavior.
    if let Err(reason) = check_git_version(&context) {
        return BeforeTheSecondPass::Ended(failed_with(
            EngineFailureCode::ContentUnavailable,
            reason.as_str(),
        ));
    }
    // A pull that merges runs its fetch here and goes on as the `git merge FETCH_HEAD` it ends with; any other pull is native Git's.
    let merge_of_pull: CoordinatedForward;
    // A merge that cannot create a commit (a fast-forward, or nothing to merge) is native Git's without the isolated attempt.
    let mut isolate: bool = true;
    let forward: &CoordinatedForward = if typed.command.word() == b"pull" {
        match pull_step(typed, location.real_index_path.as_path()) {
            PullStep::Native => typed,
            PullStep::Ended(run) => return BeforeTheSecondPass::Ended(run),
            PullStep::Merge {
                forward: merge,
                makes_commit,
            } => {
                merge_of_pull = *merge;
                isolate = makes_commit;
                &merge_of_pull
            }
        }
    } else {
        typed
    };
    let name: String = String::from_utf8_lossy(forward.command.word()).into_owned();
    // What: The branch as the merge found it, read before Git moves it.
    // Why:  The worktrees whose branches the merge lands are those new to the landed branch, and only this reading says
    //       which commits the landed branch did not hold before (`worktree_landed_after_a_merge.rs`).
    let merge_window: Option<(
        GitContext,
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::LandedWindow,
    )> = if forward.command.word() == b"merge" {
        let sweep_context: GitContext = GitContext {
            real_git: forward.real_git.clone(),
            overlay: forward.overlay.clone(),
            global_prefix: Vec::new(),
            common_dir: None,
            step_record: CurrentStepRecord::nothing(),
        };
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::window(sweep_context, &forward.identity)
    } else {
        None
    };
    // The commit service holds the index while it lands a commit, which ends by itself: the command waits for it, naming
    //  it, before Git starts. A lock that is not the service's is a foreign program's and keeps the behavior of native Git.
    wait_for_service_hold_here(location.real_index_path.as_path(), name.as_str());
    // What: An empty lock that nothing holds is removed here, on the proof a landing commit asks.
    // Why:  A merge would save itself behind it and Git would refuse every other writer, until somebody committed.
    remove_a_dead_lock_in_the_way(location.real_index_path.as_path(), &mut std::io::stderr());
    // A merge that native Git would refuse only because the index holds staged changes is completed in isolation.
    if forward.command.word() == b"merge" && !isolate {
        // Native Git never waits for the index lock; the fast-forward it is handed waits for the holder first.
        wait_for_index_release_here(location.real_index_path.as_path(), name.as_str());
    } else if forward.command.word() == b"merge" {
        let mut merge_input: IsolatedMergeInput<'_> = IsolatedMergeInput {
            real_git: forward.real_git.as_path(),
            overlay: forward.overlay.as_slice(),
            identity: &forward.identity,
            command: &forward.command,
            environment: forward.environment.as_slice(),
            write_corrections: &stage_corrections_in_the_private_index,
            held_ahead: None,
        };
        let held_ahead = crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::a_held_commit_ahead_of_the_merge::held_commit_waiting_for_this_branch(&merge_input);
        merge_input.held_ahead = held_ahead.as_ref();
        let before_the_merge: Option<Watch> = watch_before(forward);
        match run_isolated_merge(&merge_input) {
            // The conflict stands in the worktree as after Git's own stop, so what follows such a stop follows this one.
            IsolatedMerge::Stopped {
                code,
                stdout,
                stderr,
                second_pass,
            } => {
                let _ = std::io::stdout().write_all(stdout.as_bytes());
                let _ = std::io::stderr().write_all(stderr.as_bytes());
                return BeforeTheSecondPass::Ran {
                    status: code,
                    watch: if second_pass { before_the_merge } else { None },
                    merge_window,
                };
            }
            IsolatedMerge::Forward {
                notice,
            } => {
                if let Some(text) = notice {
                    let _ = std::io::stderr().write_all(text.as_bytes());
                }
                // Native Git never waits for the index lock and dies on a held one (`stash failed` for a merge commit):
                //  the merge it is handed waits for the holder first, bounded and naming it.
                wait_for_index_release_here(location.real_index_path.as_path(), name.as_str());
            }
            IsolatedMerge::Finished {
                code,
                stdout,
                stderr,
            } => {
                let _ = std::io::stdout().write_all(stdout.as_bytes());
                let _ = std::io::stderr().write_all(stderr.as_bytes());
                swept_after_a_merge(merge_window.as_ref(), &forward.identity, code);
                return BeforeTheSecondPass::Ended(CoordinatedRun::Ran(code));
            }
        }
    }
    // The paths that are unmerged before the command runs are not the second merge pass's to touch afterwards.
    let second_pass_watch: Option<Watch> = watch_before(forward);
    // The second measurement of an abort or a skip, immediately before the command the person typed:
    //  work that appeared after the policy pass stops the command.
    if let Some(refusal) = recheck_before_the_command() {
        return BeforeTheSecondPass::Ended(CoordinatedRun::Failed {
            stderr: refusal,
            code: crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::REJECTED_EXIT_CODE,
        });
    }
    // A command that takes the index lock before it changes anything is run again when the commit service took the index first.
    let outcome: ForwardedRun = if forward.copy.is_none()
        && may_run_again(forward.command.word(), forward.command.region())
    {
        run_again_while_service_holds(
            forward.real_git.as_path(),
            forward.arguments.as_slice(),
            forward.overlay.as_slice(),
            forward.environment.as_slice(),
            location.real_index_path.as_path(),
            name.as_str(),
            &mut std::io::stderr(),
        )
    } else {
        run_forwarded_git(
            forward.real_git.as_path(),
            forward.arguments.as_slice(),
            forward.overlay.as_slice(),
            forward.copy.as_ref(),
            forced_arm,
        )
    };
    write_outside_watch_notice(forward.outside_watch.as_deref());
    let finished: CoordinatedRun = from_forwarded(outcome);
    // What: a command that ran is what the step reads further; every other ending is the caller's whole answer.
    // Why:  A merge, rebase, cherry-pick or revert that Git stopped on a conflict gets the word-level second pass,
    //  which a step of its own reads, and the sweep after a landed merge belongs after the operation was ended too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (finished.kind !== 'ran') return { ended: finished };
    // return { ran: { status: finished.code, watch: secondPassWatch, mergeWindow } };
    // ```
    return match finished {
        CoordinatedRun::Ran(status) => BeforeTheSecondPass::Ran {
            status,
            watch: second_pass_watch,
            merge_window,
        },
        other => BeforeTheSecondPass::Ended(other),
    };
}

/// What:
///  Write the notice naming the files and links a command overwrote outside the worktree,
///  after Git has run.
/// Why:
///  The pre-run look recorded what stood there;
///  comparing the records now names only what Git replaced and says nothing when it failed before writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeOutsideWatchNotice(forward.outsideWatch);
/// ```
fn write_outside_watch_notice(
    standing: Option<&[crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry]>
) {
    if let Some(files) = standing
        && let Some(notice) = outside_watch_notice(files)
    {
        let _written = std::io::stderr().write_all(notice.as_bytes());
    }
}

/// What:
///  Sweep the worktrees whose branches the merge landed,
///  and bring this worktree's packages up to a lock the merge moved,
///  when this command was one.
/// Why:
///  A merge that landed a branch is the event that ends those worktrees' use,
///  and a merge that moved `pnpm-lock.yaml` makes this worktree's installed packages stale;
///  neither must turn a made merge into a failed command,
///  so every answer of the two is only printed or queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweptAfterAMerge(window, identity, code); // nothing when this command was no merge
/// ```
pub(super) fn swept_after_a_merge(
    merge_window: Option<&(
        GitContext,
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::LandedWindow,
    )>,
    identity: &WorktreeIdentity,
    code: i32,
) {
    let Some((context, window)) = merge_window else {
        return;
    };
    #[cfg(target_os = "linux")]
    crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::worktree_packages_follow_the_lock_a_merge_brought::packages_follow_the_lock_a_merge_brought(
        context, identity, window, code,
    );
    let _swept = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::after_a_merge(
        context, identity, window, code,
    );
}

/// What:
///  The coordinated run that a forwarded run stands for.
/// Why:
///   Both report the same two endings,
/// so the status and the failure text pass through unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the same exit status or the same failure text
/// ```
fn from_forwarded(run: ForwardedRun) -> CoordinatedRun {
    // `match` on the ending: a status, or a failure with its own text.
    match run {
        ForwardedRun::Ran(code) => return CoordinatedRun::Ran(code),
        // What: A Git that a signal ended stays a death by that signal.
        // Why:  This run kept a process around Git, so it cannot simply be Git's own process; the caller ends itself
        //       by the same signal once the run has returned (`end_as_git_ended`). Reporting 128 + the signal here made a
        //       caller see a normal exit with that status, where native Git's caller sees `WIFSIGNALED`
        //       (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`, finding 4 of the round-1 review).
        ForwardedRun::Killed(signal) => return CoordinatedRun::Killed(signal),
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            return CoordinatedRun::Failed {
                stderr,
                code,
            };
        }
    }
}

/// What:
///  The engine failure a command that could not start reports.
/// Why:
///   A location or version that could not be read stops the command with the engine failure's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renderPolicyEvents([createEngineFailureEvent({ code, message })])
/// ```
fn failed_with(
    code: EngineFailureCode,
    message: &str,
) -> CoordinatedRun {
    return CoordinatedRun::Failed {
        stderr: render_engine_failure(0, code, message),
        code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
    };
}

/// Coordinated forwarding controls stay out of the release executable.
#[cfg(test)]
#[path = "index_writer_forward_tests.rs"]
mod tests;
