//! What:
//!  What one reconcile run integrates,
//! where it publishes the merge,
//! how it words every line it prints,
//! and how it ended.
//! Why:
//!  The loop that does the work is awaited (`auto_push_reconcile_awaiting.rs`),
//! and the entry a command outside the runtime calls bridges to that one loop
//! (`auto_push_reconcile.rs`);
//! both read the plan and the words from here,
//! so neither can describe a merge the other does not make,
//! and the two files that use them need not depend on each other.
//!  The branch the merge is into is named the way Git's own message names it:
//! the branch whose tip is the merge's first parent,
//! and the tracked ref's short name for a detached HEAD,
//! which has no branch to name.
//! A branch whose upstream has another name (`branch.feature.merge = refs/heads/main`) is merged into by the same rule,
//! so naming the tracked ref would name a branch nobody merged into.
//!  The merge is published to the ref the rejected push updated,
//! which the branch's name does not always spell.
//! That ref is not always the branch's upstream
//! (an explicit `feature:main` push sends a branch that tracks `origin/feature`),
//! so the line says where the merge went and nothing about what the branch tracks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Reconcile = { destination: Destination; local: string; branchRef?: string; label: string; explicit: boolean };
//! ```

/// Where the plain push goes,
/// as `auto_push_destination` decides it.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::Destination;
/// The push's own status and text,
/// which a reconcile run answers with,
/// and the failures a run can stop on.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    argv,
    is_ancestor_awaiting,
};

/// What:
///  What one reconcile run integrates,
/// where,
/// and how it words and limits itself.
///  `Option<String>` is "the branch,
/// or nothing for a detached HEAD".
/// Why:
///   Auto-push and an explicit push share the loop;
/// they differ in the line prefix they print,
/// in whether the branch follows the published merge,
/// and in how much of a failure they keep quiet about.
///   An explicit push already printed Git's own refusal,
/// so a remote that cannot be fetched,
/// a remote that did not diverge,
/// and a failure that is not a stale update are left exactly as the push reported them.
///  Every name it holds is a `String` rather than a `&str`,
///  so a step of the loop can carry the plan by value past the frame that built it
///  (`doc/planning/cli-git-crate-split-round-5-run-this-next.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reconcile = { destination: Destination; local: string; branchRef?: string; label: string; explicit: boolean };
/// ```
#[derive(Clone, Debug)]
pub struct Reconcile {
    /// The remote and the ref the rejected push updated.
    pub destination: Destination,
    /// The commit the rejected push sent.
    pub local: String,
    /// The branch that follows the published merge when it can,
    /// or nothing for a detached HEAD.
    pub branch_ref: Option<String>,
    /// The word after `monochromatic-git-policy-cli:` in every line the run adds.
    pub label: String,
    /// Whether the rejected push was typed by a person and has already shown its own output.
    pub explicit: bool,
}

/// How a reconcile run ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Integrated = { kind: 'not-divergent'; attempt } | { kind: 'finished'; attempt };
/// ```
pub enum Integrated {
    /// The remote did not diverge,
    /// the run could not tell,
    /// or the run could not run its merge push at all;
    /// the rejected attempt stands as it was.
    NotDivergent(PushAttempt),
    /// The run published the merge,
    /// or says why it did not.
    Finished(PushAttempt),
}

/// What:
///  The words a reconcile run prints and the message of its merge commit,
/// from the plan alone.
/// Why:
///   The loop publishes one merge and words it once,
/// so the prefixes,
/// the names and the commit message are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { linePrefix, failedPrefix, short, mergedInto, message } = wordingOf(plan);
/// ```
pub(crate) struct Wording {
    /// What every line the run adds begins with.
    pub(crate) line_prefix: String,
    /// What a line saying nothing was published begins with.
    pub(crate) failed_prefix: String,
    /// The merge's destination ref without `refs/heads/`.
    pub(crate) short: String,
    /// The branch the merge is into.
    pub(crate) merged_into: String,
    /// The message of the merge commit.
    pub(crate) message: String,
}

/// What:
///  The words of one run.
/// Why:
///   The run reads them here,
/// so a merge cannot be worded two ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordingOf(plan: Reconcile): Wording;
/// ```
pub(crate) fn wording_of(plan: &Reconcile) -> Wording {
    let label: &str = plan.label.as_str();
    let line_prefix: String =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::run_line_prefix(label);
    let failed_prefix: String = format!("{line_prefix}not published: ");
    let short: String = plan
        .destination
        .merge_ref
        .strip_prefix("refs/heads/")
        .unwrap_or(&plan.destination.merge_ref)
        .to_owned();
    let merged_into: String = match plan.branch_ref.as_deref() {
        Some(reference) => reference
            .strip_prefix("refs/heads/")
            .unwrap_or(reference)
            .to_owned(),
        None => short.clone(),
    };
    let published: String = if merged_into == short {
        String::new()
    } else {
        format!(
            "\nPublished to {remote}/{short}.",
            remote = plan.destination.remote
        )
    };
    // What: what the merge's body says happened to the branch, from the kind of push alone.
    // Why:   a typed push has no commit of the person's that landed,
    // so "advanced after the commit landed" would be false of a merge that stands on the remote for good.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const because = plan.explicit
    //   ? `because ${remote}/${short} had commits ${mergedInto} did not have`
    //   : `because ${remote}/${short} advanced after the commit landed`;
    // ```
    let because: String = if plan.explicit {
        format!(
            "because {remote}/{short} had commits {merged_into} did not have",
            remote = plan.destination.remote
        )
    } else {
        format!(
            "because {remote}/{short} advanced after the commit landed",
            remote = plan.destination.remote
        )
    };
    let message: String = format!(
        "Merge {remote}/{short} into {merged_into}\n\nCreated by monochromatic-git-policy-cli {label} {because}.{published}",
        remote = plan.destination.remote
    );
    return Wording {
        line_prefix,
        failed_prefix,
        short,
        merged_into,
        message,
    };
}

/// What:
///  The plan of one automatic push's reconcile,
///  built from the destination its branch was read to have.
/// Why:
///   Both faces enter the loop with the auto-push's label and with `explicit` false,
///  and the commit they merge is the one the rejected push was allowed to send;
///  building it here is what keeps those decisions from being written on each face,
///  where a change to one would leave the other behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const autoPushPlan = (destination, local, branchRef): Reconcile => ({ destination, local, branchRef, label: 'auto-push', explicit: false });
/// ```
pub fn auto_push_plan(
    destination: Destination,
    local: &str,
    branch_ref: &str,
) -> Reconcile {
    // What:     `Reconcile { .. }` builds the plan record; `local.to_owned()` copies the caller's borrowed text into the owned
    //           `String` the plan keeps, and `Some(branch_ref.to_owned())` keeps the branch the merge is into.
    // Why:      A step of the loop outlives the frame that built the plan, so the plan owns every name it reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { destination, local: local.slice(), branchRef: branchRef, label: 'auto-push', explicit: false };
    // ```
    return Reconcile {
        destination,
        local: local.to_owned(),
        branch_ref: Some(branch_ref.to_owned()),
        label: String::from("auto-push"),
        explicit: false,
    };
}

/// What:
///  A push's words with one warning line ahead of them for each closing word found in its merge message.
/// Why:
///  The warning reaches where the person reads the push's output,
///  and the reconcile run stays inside its code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withClosingKeywordWarnings = (warnings: string[], output: string): string =>
///   warnings.map((sentence) => `monochromatic-git-policy-cli: warning: ${sentence}\n`).join('') + output;
/// ```
pub(crate) fn with_closing_keyword_warnings(
    warnings: &[String],
    output: &str,
) -> String {
    if warnings.is_empty() {
        return output.to_owned();
    }
    let mut text: String = String::new();
    for sentence in warnings {
        text.push_str(format!("monochromatic-git-policy-cli: warning: {sentence}\n").as_str());
    }
    text.push_str(output);
    return text;
}

/// What:
///  The attempt a reconcile run answers the rejected push with.
/// Why:
///   Both faces finish the same way:
///  a run that did not diverge and one that finished both leave one attempt,
///  and a run a command stopped hands its own failure on;
///  reading that here means a face cannot turn one of those outcomes into another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attemptOf = (integrated) => integrated.kind === 'error' ? integrated : integrated.attempt;
/// ```
pub fn attempt_of(
    integrated: Result<Integrated, SingleFlightError>
) -> Result<PushAttempt, SingleFlightError> {
    // What:     `match` opens the run's answer: `Ok(..)` holds an `Integrated`, and `Err(stopped)` the failure that ended it.
    // Why:      The two kinds of `Integrated` each carry the attempt the push is answered with, and nothing else may be reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (integrated.kind === 'error') return integrated;
    // return integrated.attempt;
    // ```
    return match integrated {
        // What:     The alternation binds either kind of finished run to one name, `attempt`.
        // Why:      Both kinds answer with the attempt they carry, and no caller tells them apart afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return integrated.attempt;
        // ```
        Ok(Integrated::NotDivergent(attempt) | Integrated::Finished(attempt)) => Ok(attempt),
        // What:     `Err(stopped)` is the failure a Git step of the run reported, handed on unchanged.
        // Why:      The words of a stopped run are its own, and a face must not replace them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return integrated;
        // ```
        Err(stopped) => Err(stopped),
    };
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

/// What:
///  Whether the local tip is a merge whose parents are both in the remote tip and whose tree equals it.
/// Why:
///  Two commands can make the same merge under two commit ids;
///  merging those ids would add a second merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function localMergeIsAlreadyInRemote(git, local, remoteTip): Promise<boolean>;
/// ```
pub(crate) async fn local_merge_is_already_in_remote(
    git: &PushGit,
    local: &str,
    remote_tip: &str,
) -> Result<bool, SingleFlightError> {
    let second = run_query_awaiting(
        git,
        &argv(&["rev-parse", "--verify", "--quiet", &format!("{local}^2")]),
    )
    .await?;
    let first = run_query_awaiting(
        git,
        &argv(&["rev-parse", "--verify", "--quiet", &format!("{local}^1")]),
    )
    .await?;
    if second.code != Some(0) || first.code != Some(0) {
        return Ok(false);
    }
    let second_tip: String = String::from_utf8_lossy(second.stdout.as_slice())
        .trim()
        .to_owned();
    let first_tip: String = String::from_utf8_lossy(first.stdout.as_slice())
        .trim()
        .to_owned();
    let trees = run_query_awaiting(
        git,
        &argv(&[
            "rev-parse",
            &format!("{local}^{{tree}}"),
            &format!("{remote_tip}^{{tree}}"),
        ]),
    )
    .await?;
    let mut tree_lines: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(trees.stdout.as_slice()).lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            tree_lines.push(trimmed.to_owned());
        }
    }
    return Ok(trees.code == Some(0)
        && tree_lines.len() == 2
        && tree_lines[0] == tree_lines[1]
        && is_ancestor_awaiting(git, &first_tip, remote_tip).await? == Some(true)
        && is_ancestor_awaiting(git, &second_tip, remote_tip).await? == Some(true));
}
