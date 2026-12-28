//! What:
//!  One reconcile run of a rejected push:
//!  the loop that fetches the remote tip,
//!  merges it into the local tip,
//!  publishes the merge and moves the branch,
//!  written once and answered step by step.
//! Why:
//!  Every read and every merge of the run is awaited work,
//!  and the one push that is not is handed to the caller,
//!  so the run is a value that answers either its end or the merge it needs pushed
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let run = Reconciling.start(git, plan, rejected);
//! const next = await run.step();
//! ```

/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::announce;
/// Where the merge is published,
/// and the read that names it.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::Destination;
/// What bounds the attempts,
/// the tag the run's diagnostics carry,
/// the fetch of the remote tip,
/// the relation of two commits,
/// the journal's name for a merge,
/// the words of a stop,
/// and the reading of a refusal as stale.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    MAX_RECONCILE_ATTEMPTS,
    TAG,
    fetch_remote_tip_awaiting,
    is_ancestor_awaiting,
    journal_identifier,
    unpublished,
    was_rejected_as_stale,
};
/// The branch move a published merge makes.
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_branch_advance::{
    Advanced,
    advance_pushed_branch_awaiting,
};
/// The merge a handed-up push publishes and the words it carries.
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_waiting_for_the_merge_push::WaitingForTheMergePush;
/// The merge commit of two tips,
/// and what it merged.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::the_merge_commit_of_a_reconcile::{
    CommittedMerge,
    commit_merge_awaiting,
};
/// What one run integrates,
/// how it ended,
/// and the words it prints.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::{
    Integrated,
    Reconcile,
    ReconcileStep,
    Wording,
    local_merge_is_already_in_remote,
    with_closing_keyword_warnings,
    wording_of,
};
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The coordinator's Git,
/// the attempt a push ended in,
/// and its error type.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
/// The phrase a conflicted merge is reported with.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_failure::CONFLICT_PHRASE;

/// What:
///  One reconcile run,
///  from its first attempt to the merge push it waits for.
/// Why:
///   A step carries its state by value,
///   so the run keeps every fact its next step reads:
///   the Git context,
///   the plan,
///   the attempt that was rejected,
///   the attempt now in flight,
///   the text of the last push,
///   the remote tip a refusal was kept against,
///   and the merge a handed-up push is publishing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reconciling {
///   constructor(git, plan, rejected) {}
///   async step(): Promise<ReconcileStep> {}
///   async answer(pushed: PushAttempt): Promise<ReconcileStep> {}
/// }
/// ```
pub(crate) struct Reconciling {
    /// The coordinator's Git,
    /// which every query and every merge below starts.
    pub(crate) git: PushGit,
    /// What the run integrates and how it words itself.
    pub(crate) plan: Reconcile,
    /// The awaited settle a fast-forward of the branch hands to the merge folder,
    /// which the caller that runs this push supplies.
    pub(crate) settle_failed_merge_on_a_task:
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
    /// The push that was rejected,
    /// which stands as it was when the run does not reconcile.
    rejected: PushAttempt,
    /// The attempt now in flight,
    /// counting from one.
    attempt: u32,
    /// The text of the last push,
    /// which the words of a stop repeat.
    previous: String,
    /// The remote tip a merge was refused against,
    /// with the refusal it got:
    /// a remote that still shows that tip did not move,
    /// so the refusal was a rule and not a race.
    refused_against: Option<(String, PushAttempt)>,
    /// The merge a handed-up push publishes,
    /// once the run reached it.
    waiting: Option<WaitingForTheMergePush>,
}

impl Reconciling {
    /// What:
    ///  A run about to make its first attempt at `plan`,
    ///  from the push `rejected` that lost the race.
    /// Why:
    ///   The words of a stop repeat the rejected push's own text,
    ///  so that text is kept before anything integrates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(git, plan, rejected): Reconciling
    /// ```
    pub(crate) fn start(
        git: PushGit,
        plan: Reconcile,
        rejected: PushAttempt,
        settle_failed_merge_on_a_task: crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
    ) -> Reconciling {
        // What: `previous` begins as the rejected push's own text.
        // Why:  A stop before any merge was pushed repeats what the person's push said.
        let previous: String = rejected.output.clone();
        return Reconciling {
            git,
            plan,
            settle_failed_merge_on_a_task,
            rejected,
            attempt: 1,
            previous,
            refused_against: None,
            waiting: None,
        };
    }

    /// What:
    ///  Ask the run for what it does next:
    ///  one attempt as far as the merge push it needs.
    /// Why:
    ///   Everything an attempt does before that push is a read or a merge of objects,
    ///   and everything after it waits for the push's status,
    ///   which is the top level's to obtain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async step(): Promise<ReconcileStep>
    /// ```
    ///
    /// # Errors
    /// A query of Git failed in a way the run reports as its own failure.
    pub(crate) async fn step(&mut self) -> Result<ReconcileStep, SingleFlightError> {
        let destination: Destination = self.plan.destination.clone();
        let local: String = self.plan.local.clone();
        let wording: Wording = wording_of(&self.plan);
        let failed_prefix: &str = wording.failed_prefix.as_str();
        let short: &str = wording.short.as_str();
        let merged_into: &str = wording.merged_into.as_str();
        let remote_tip: String = match (fetch_remote_tip_awaiting(&self.git, &destination)).await? {
            Ok(tip) => tip,
            Err(failed) => {
                if self.plan.explicit && self.refused_against.is_none() {
                    debug(
                        TAG,
                        "the remote could not be fetched after an explicit push failed; its own report stands",
                    );
                    return Ok(ReconcileStep::Done(Ok(Integrated::NotDivergent(
                        self.rejected.clone(),
                    ))));
                }
                return Ok(ReconcileStep::Done(Ok(Integrated::Finished(unpublished(
                    failed_prefix,
                    &format!("{}\n{}", self.previous, failed.output),
                    failed.exit_code,
                    &format!(
                        "{}/{short} has commits this branch lacks, and fetching them failed; nothing was pushed and the worktree was not touched.",
                        destination.remote
                    ),
                )))));
            }
        };
        if let Some((tip, refusal)) = self.refused_against.take()
            && tip == remote_tip
        {
            debug(
                TAG,
                "the remote did not move after it refused the merge; the refusal is final",
            );
            return Ok(ReconcileStep::Done(Ok(Integrated::Finished(refusal))));
        }
        let local_merge_in_remote: bool = !self.plan.explicit
            && local_merge_is_already_in_remote(&self.git, local.as_str(), remote_tip.as_str())
                .await?;
        match (
            (is_ancestor_awaiting(&self.git, &remote_tip, &local)).await?,
            (is_ancestor_awaiting(&self.git, &local, &remote_tip)).await?,
        ) {
            (Some(true), _) => {
                debug(
                    TAG,
                    "the remote tip is behind the branch; the rejection was not a divergence",
                );
                return Ok(ReconcileStep::Done(Ok(Integrated::NotDivergent(
                    self.rejected.clone(),
                ))));
            }
            (_, Some(true)) if self.plan.explicit => {
                debug(
                    TAG,
                    "the remote already contains the pushed commit; the explicit push failed for another reason",
                );
                return Ok(ReconcileStep::Done(Ok(Integrated::NotDivergent(
                    self.rejected.clone(),
                ))));
            }
            (_, Some(true)) => {
                return Ok(ReconcileStep::Done(Ok(Integrated::Finished(PushAttempt {
                    exit_code: 0,
                    signal: None,
                    output: format!(
                        "{}{}/{short} already contains {local}; nothing to push.",
                        wording.line_prefix, destination.remote
                    ),
                }))));
            }
            (Some(false), Some(false)) if local_merge_in_remote => {
                return Ok(ReconcileStep::Done(Ok(Integrated::Finished(PushAttempt {
                    exit_code: 0,
                    signal: None,
                    output: format!(
                        "{}{}/{short} already contains the work of {local}; nothing to push.",
                        wording.line_prefix, destination.remote
                    ),
                }))));
            }
            (Some(false), Some(false)) => {}
            _ => {
                if self.plan.explicit {
                    return Ok(ReconcileStep::Done(Ok(Integrated::NotDivergent(
                        self.rejected.clone(),
                    ))));
                }
                return Ok(ReconcileStep::Done(Ok(Integrated::Finished(unpublished(
                    failed_prefix,
                    &self.previous,
                    self.rejected.exit_code,
                    "Git could not relate the branch to the remote tip; nothing was pushed and the worktree was not touched.",
                )))));
            }
        }
        let committed: CommittedMerge = match commit_merge_awaiting(
            &self.git,
            &local,
            &remote_tip,
            wording.message.as_str(),
        )
        .await?
        {
            Ok(found) => found,
            Err(paths) => {
                return Ok(ReconcileStep::Done(Ok(Integrated::Finished(unpublished(
                    failed_prefix,
                    &self.previous,
                    self.rejected.exit_code,
                    &format!(
                        "merging {}/{short} into {merged_into}{CONFLICT_PHRASE}{}. Nothing was pushed and no branch or worktree was moved; \
                         merge {}/{short} into {merged_into} in a worktree that has {merged_into} checked out, resolve the conflicts and push.",
                        destination.remote,
                        paths.join(", "),
                        destination.remote,
                        merged_into
                    ),
                )))));
            }
        };
        let merge_oid: String = committed.oid.clone();
        debug(
            TAG,
            &format!(
                "attempt {}: pushing the merge {merge_oid} of {local} and {remote_tip}",
                self.attempt
            ),
        );
        self.waiting = Some(WaitingForTheMergePush {
            remote_tip,
            merge_oid: merge_oid.clone(),
            merged: committed.merged,
            warnings: committed.warnings,
        });
        return Ok(ReconcileStep::PushMerge {
            destination,
            merge_oid,
        });
    }

    /// What:
    ///  Carry the run on from the attempt its merge push ended in.
    /// Why:
    ///   A published merge fast-forwards the branch and is reported,
    ///   a stale refusal makes another attempt,
    ///   and every other answer ends the run with what the push said.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async answer(pushed: PushAttempt): Promise<ReconcileStep>
    /// ```
    ///
    /// # Errors
    /// A query of Git failed in a way the run reports as its own failure.
    pub(crate) async fn answer(
        &mut self,
        mut pushed: PushAttempt,
    ) -> Result<ReconcileStep, SingleFlightError> {
        let Some(waiting) = self.waiting.take() else {
            return Err(SingleFlightError::Start(std::io::Error::other(
                "the reconcile was answered with a merge push it never asked for, so what became of the merge is not known; \
                 nothing was force-pushed and the branch was not moved",
            )));
        };
        let wording: Wording = wording_of(&self.plan);
        let destination: Destination = self.plan.destination.clone();
        let local: &str = self.plan.local.as_str();
        let label: &str = self.plan.label.as_str();
        let line_prefix: &str = wording.line_prefix.as_str();
        let short: &str = wording.short.as_str();
        // One warning line for each closing word found in the merge message, shown with the push's words.
        pushed.output = with_closing_keyword_warnings(&waiting.warnings, pushed.output.as_str());
        if pushed.exit_code == 0 {
            let branch: &str = match self.plan.branch_ref.as_deref() {
                Some(reference) => reference.strip_prefix("refs/heads/").unwrap_or(reference),
                None => "HEAD",
            };
            let advanced: Advanced = match self.plan.branch_ref.as_deref() {
                Some(branch_ref) => {
                    (advance_pushed_branch_awaiting(
                        &self.git,
                        branch_ref,
                        local,
                        &waiting.merge_oid,
                        self.settle_failed_merge_on_a_task,
                    ))
                    .await?
                }
                None => Advanced::Not {
                    reason: String::from("HEAD is detached"),
                },
            };
            let followed: String = match advanced {
                Advanced::Here {
                    kept: false,
                } => format!("{branch} and the worktree were fast-forwarded to it."),
                Advanced::Here {
                    kept: true,
                } => format!(
                    "{branch} and the worktree were fast-forwarded to it; your uncommitted changes were left as they are."
                ),
                Advanced::Elsewhere {
                    worktree,
                    kept: false,
                } => format!(
                    "{branch} and the worktree at {} were fast-forwarded to it.",
                    worktree.display()
                ),
                Advanced::Elsewhere {
                    worktree,
                    kept: true,
                } => format!(
                    "{branch} and the worktree at {} were fast-forwarded to it; that worktree's uncommitted changes were left as they are.",
                    worktree.display()
                ),
                Advanced::Nowhere => format!("{branch} was fast-forwarded to it."),
                Advanced::Not {
                    reason,
                } => {
                    debug(TAG, &format!("{branch} was not fast-forwarded: {reason}"));
                    // What: the way forward names the branch the merged ref must be brought to, and where a command that moves it runs.
                    // Why:  `git merge --ff-only` moves the branch `HEAD` names, so a recipe that named only the remote ref
                    //       would merge into whichever branch this worktree happens to hold instead of the one that was pushed.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // `... update ${branch} with \`git merge --ff-only -- ${remote}/${short}\` from a checkout of ${branch}.`
                    // ```
                    format!(
                        "{branch} itself and the worktree are unchanged ({reason}); update {branch} with `git merge --ff-only -- {quoted_remote}/{quoted_short}` \
                         from a checkout of {branch}.",
                        quoted_remote = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(
                            destination.remote.as_bytes()
                        ),
                        quoted_short = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(short.as_bytes())
                    )
                }
            };
            let mut merged_parts: String = String::new();
            for line in announce(
                line_prefix,
                (journal_identifier(self.plan.explicit), label),
                waiting.merged.as_slice(),
            ) {
                merged_parts.push_str(format!("{line}\n").as_str());
            }
            return Ok(ReconcileStep::Done(Ok(Integrated::Finished(PushAttempt {
                exit_code: 0,
                signal: None,
                output: format!(
                    "{}\n{merged_parts}{line_prefix}{}/{short} had new commits, so the merge {} of {branch} and {}/{short} \
                     was published. {followed}",
                    pushed.output, destination.remote, waiting.merge_oid, destination.remote
                )
                .trim_start_matches('\n')
                .to_owned(),
            }))));
        }
        if !self.plan.explicit && !was_rejected_as_stale(&pushed.output) {
            return Ok(ReconcileStep::Done(Ok(Integrated::Finished(pushed))));
        }
        self.previous = pushed.output.clone();
        self.refused_against = Some((waiting.remote_tip, pushed));
        self.attempt += 1;
        if self.attempt > MAX_RECONCILE_ATTEMPTS {
            return Ok(ReconcileStep::Done(Ok(Integrated::Finished(unpublished(
                wording.failed_prefix.as_str(),
                &self.previous,
                self.rejected.exit_code,
                &format!(
                    "{}/{short} advanced again during each of {MAX_RECONCILE_ATTEMPTS} attempts, so nothing was pushed and the worktree was not touched. \
                     Push again when the remote is quiet.",
                    destination.remote
                ),
            )))));
        }
        return self.step().await;
    }
}
