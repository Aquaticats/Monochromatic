//! What:
//!  The reconcile of a rejected push:
//! the one loop that fetches the remote tip,
//! merges it into the local tip,
//! publishes the merge and
//!  moves the branch,
//!  written once and awaited by whichever caller it has.
//! Why:
//!  Every read and every merge of the run is awaited work,
//! and the one push that is not is handed up to the caller,
//! so the run is a value that answers with either its end or the merge it needs pushed.
//!  A command that is not a task of the runtime reaches this one body through
//! `auto_push_reconcile.rs`,
//! which enters the runtime for each step and runs the push between two of them;
//! no decision of the reconcile is written twice,
//! so the two callers cannot publish or say different things
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const integrated = await integrateAndPushOnTheRuntime({ git, plan, rejected, pushMerge });
//! ```

use crate::auto_push_destination::{
    Destination,
    read_destination_awaiting,
};
use crate::auto_push_reconcile_basics_and_limits::{
    MAX_RECONCILE_ATTEMPTS,
    TAG,
    argv,
    fetch_remote_tip_awaiting,
    is_ancestor_awaiting,
    journal_identifier,
    unpublished,
    was_rejected_as_stale,
};
use crate::auto_push_reconcile_branch_advance::advance_local_branch_awaiting;
use crate::auto_push_reconcile_merge_commit::{
    CommittedMerge,
    commit_merge_awaiting,
};
use crate::auto_push_reconcile_plan::{
    Integrated,
    Reconcile,
    Wording,
    attempt_of,
    auto_push_plan,
    wording_of,
};
use crate::auto_push_single_flight::{
    PushAttempt,
    PushGit,
    SingleFlightError,
};
use crate::diagnostic_log::debug;
use crate::lfs_bounded_push::run_push_awaiting;
/// The files a word-level merge resolved,
/// which the words of a published merge list.
use crate::merge_second_pass::Merged;
use crate::merge_second_pass_tree::announce;
use crate::push_retry_failure::CONFLICT_PHRASE;
use std::ffi::OsString;
use std::future::Future;
use std::pin::Pin;

/// What:
///  What publishes one merge commit to a destination,
/// awaited by a caller that is itself a task of the runtime.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The loop takes its push as a value so controls can stand in for it;
/// a push that starts Git from a task must hand back a future,
/// because a synchronous start is refused from inside the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MergePusherAwaiting { pushMerge(destination: Destination, mergeOid: string): Promise<PushAttempt> }
/// ```
pub trait MergePusherAwaiting: Send {
    /// Push the merge commit `merge_oid` to `destination`.
    fn push_merge_awaiting<'a>(
        &'a mut self,
        destination: &'a Destination,
        merge_oid: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<PushAttempt, SingleFlightError>> + Send + 'a>>;
}

/// What:
///  The automatic push of a merge,
/// awaited by a caller that is itself a task of the runtime:
/// plain `git push` of the merge commit to the destination,
/// through the push coordinator.
/// Why:
///   The reconcile has only the Git context to carry,
/// and the push it makes is the awaited one,
/// with the same arguments and the same Git LFS step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PushMergeThroughGitAwaiting implements MergePusherAwaiting { async pushMerge(target, mergeOid) { return await runPushAwaiting(git, ['push', target.remote, `${mergeOid}:${target.mergeRef}`]); } }
/// ```
pub struct PushMergeThroughGitAwaiting<'a> {
    /// The coordinator's Git.
    pub git: &'a PushGit,
}

impl MergePusherAwaiting for PushMergeThroughGitAwaiting<'_> {
    fn push_merge_awaiting<'a>(
        &'a mut self,
        target: &'a Destination,
        merge_oid: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<PushAttempt, SingleFlightError>> + Send + 'a>> {
        let arguments: Vec<OsString> = argv(&[
            "push",
            &target.remote,
            &format!("{merge_oid}:{}", target.merge_ref),
        ]);
        return Box::pin(async move {
            return run_push_awaiting(self.git, &arguments).await;
        });
    }
}

/// What a reconcile run answers with:
/// its end,
/// or the merge push it must have run before it can go on.
/// Why:
///   The push of an integrated race is a command the top level runs,
///   never one this loop runs itself,
///   so the loop stops where that push goes and is entered again with its answer
///   (`doc/planning/cli-git-source-layout-target-tree.md`,
///   "Run this next").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReconcileStep = { done: Integrated } | { pushMerge: { destination: Destination; mergeOid: string } };
/// ```
pub(crate) enum ReconcileStep {
    /// The run is over:
    /// the merge was published,
    /// or the run says why it was not.
    Done(Result<Integrated, SingleFlightError>),
    /// Publish this merge to this destination,
    /// then answer the run with the attempt that push ended in.
    PushMerge {
        /// Where the merge goes.
        destination: Destination,
        /// The merge commit the push publishes.
        merge_oid: String,
    },
}

/// The merge a handed-up push publishes,
/// kept from the frame that made it until that push answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitingForTheMergePush = { remoteTip: string; mergeOid: string; merged: Merged[] };
/// ```
struct WaitingForTheMergePush {
    /// The remote tip the merge was made against,
    /// which a refusal of the push is kept against.
    remote_tip: String,
    /// The merge commit the pushed command publishes.
    merge_oid: String,
    /// The files the word pass merged,
    /// which the words of a published merge list.
    merged: Vec<Merged>,
}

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
    git: PushGit,
    /// What the run integrates and how it words itself.
    plan: Reconcile,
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
    ) -> Reconciling {
        // What: `previous` begins as the rejected push's own text.
        // Why:  A stop before any merge was pushed repeats what the person's push said.
        let previous: String = rejected.output.clone();
        return Reconciling {
            git,
            plan,
            rejected,
            attempt: 1,
            previous,
            refused_against: None,
            waiting: None,
        };
    }

    /// What:
    ///  The Git context this run starts every query and every merge with.
    /// Why:
    ///  The command that publishes a merge repeats this run's Git and environment,
    ///  so the part that builds that command reads them here rather than keeping a second copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// git(): PushGit
    /// ```
    pub(crate) fn git(&self) -> &PushGit {
        return &self.git;
    }

    /// What:
    ///  What this run integrates and how it words itself.
    /// Why:
    ///  The words of a stopped integration name the destination and the kept commit,
    ///  which only the plan holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(): Reconcile
    /// ```
    pub(crate) fn plan(&self) -> &Reconcile {
        return &self.plan;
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
                        "merging {}/{short} into {merged_into}{CONFLICT_PHRASE}{}. Nothing was pushed and the worktree was not touched; \
                         merge {}/{short} in a separate worktree, resolve the conflicts and push.",
                        destination.remote,
                        paths.join(", "),
                        destination.remote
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
        pushed: PushAttempt,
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
        if pushed.exit_code == 0 {
            let branch: &str = match self.plan.branch_ref.as_deref() {
                Some(reference) => reference.strip_prefix("refs/heads/").unwrap_or(reference),
                None => "HEAD",
            };
            let advanced: Result<bool, String> = match self.plan.branch_ref.as_deref() {
                Some(branch_ref) => {
                    (advance_local_branch_awaiting(
                        &self.git,
                        branch_ref,
                        local,
                        &waiting.merge_oid,
                    ))
                    .await?
                }
                None => Err(String::from("HEAD is detached")),
            };
            let followed: String = match advanced {
                Ok(false) => format!("{branch} and the worktree were fast-forwarded to it."),
                Ok(true) => format!(
                    "{branch} and the worktree were fast-forwarded to it; your uncommitted changes were left as they are."
                ),
                Err(reason) => {
                    debug(TAG, &format!("{branch} was not fast-forwarded: {reason}"));
                    format!(
                        "{branch} itself and the worktree are unchanged ({reason}); update {branch} with `git merge --ff-only {}/{short}` \
                         when the worktree allows.",
                        destination.remote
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

/// What:
///  Enter the process's runtime for one step of a reconcile run,
///  and leave it again before the caller runs the merge push.
/// Why:
///   Every read and every merge of the run is awaited work,
///  and the push of the merge starts Git synchronously,
///  which the runtime refuses;
///  so the run is awaited here and the push runs on the caller's own thread between two steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runOnTheRuntime(step());
/// ```
///
/// # Errors
/// The runtime could not be entered, which leaves the push's own report standing.
pub(crate) fn enter_the_runtime<T>(
    step: impl Future<Output = Result<T, SingleFlightError>>
) -> Result<T, SingleFlightError> {
    // What: `Err(refusal)` is a runtime this thread cannot enter, kept as the run's own start failure.
    // Why:  A caller that is already inside the runtime has no second entry, and the words say so where the run reports it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await runOnTheRuntime(step); } catch (refusal) { throw new SingleFlightStart(refusal); }
    // ```
    return match crate::lazy_runtime::run_on_runtime(step) {
        Ok(answer) => answer,
        Err(refusal) => Err(SingleFlightError::Start(std::io::Error::other(
            refusal.to_string(),
        ))),
    };
}

/// What:
///  The awaited reconcile of a push a moved remote branch rejected,
///  merging the commit the push was allowed to send and never a commit that landed after it.
/// Why:
///   The push of the landing round is a task,
/// and every step below this one is a start of Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function reconcileDivergentPushOnTheRuntime({ git, branchRef, local, rejected }): Promise<PushAttempt>;
/// ```
pub async fn reconcile_divergent_push_awaiting(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    rejected: PushAttempt,
) -> Result<PushAttempt, SingleFlightError> {
    if !was_rejected_as_stale(&rejected.output) {
        return Ok(rejected);
    }
    let Some(destination) = (read_destination_awaiting(git, branch_ref)).await? else {
        debug(
            TAG,
            "the push destination cannot be resolved to a remote branch; no reconcile",
        );
        return Ok(rejected);
    };
    let plan: Reconcile = auto_push_plan(destination, local, branch_ref);
    // The run takes its push as a value so controls can stand in for it; this one carries the Git context.
    let mut push_merge: PushMergeThroughGitAwaiting<'_> = PushMergeThroughGitAwaiting {
        git,
    };
    let mut reconciling: Reconciling = Reconciling::start(git.clone(), plan, rejected);
    // What: `next` is what the run does next: end, or ask for its merge to be pushed.
    // Why:  The driver owns the push and the run owns every decision, so neither is written twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let next = await reconciling.step();
    // while (!next.done) { next = await reconciling.answer(await pushMerge(next.pushMerge)); }
    // ```
    let mut next: ReconcileStep = reconciling.step().await?;
    loop {
        match next {
            ReconcileStep::Done(integrated) => return attempt_of(integrated),
            ReconcileStep::PushMerge {
                destination,
                merge_oid,
            } => {
                let pushed: PushAttempt =
                    (push_merge.push_merge_awaiting(&destination, merge_oid.as_str())).await?;
                next = reconciling.answer(pushed).await?;
            }
        }
    }
}
