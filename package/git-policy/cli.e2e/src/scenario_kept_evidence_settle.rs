//! What:
//!  The bounded wait for the service's pruning pass to settle kept references.
//! Why:
//!  The final kept references,
//!  pruning records and reachable commits must be read after a branch reachable
//!  kept reference has had time to be pruned,
//!  without waiting forever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // settledKeptReferences from './scenario-kept-reference-fixture.ts'
//! ```

/// Import the duration type for the settle timing record.
/// What:
///     `Duration` is a non-negative span of time and is a sibling of `std::time::Instant`
///     and the millisecond integers the constants carry.
/// Why:
///     Poll step and deadline are durations passed to the async wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = 10; // milliseconds
/// ```
use std::time::Duration;

/// Import tokio's monotonic clock and sleep operation.
/// What:
///     `Instant` measures elapsed time and `sleep` waits asynchronously for a duration.
/// Why:
///     The settle loop waits between reads and compares against a deadline without blocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + KEPT_REFERENCE_SETTLE_MS;
/// for await (const _tick of ticks(KEPT_REFERENCE_SETTLE_STEP_MS)) { ... }
/// ```
use tokio::time::{
    Instant,
    sleep,
};

/// Import the keep and prune timing constants.
/// What:
///     `KEPT_REFERENCE_SETTLE_STEP_MS` is the poll pause and `KEPT_REFERENCE_SETTLE_MS` is the longest wait.
/// Why:
///     Production timing uses the same two values the TypeScript fixture declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_REFERENCE_SETTLE_STEP_MS = 10;
/// const KEPT_REFERENCE_SETTLE_MS = 10_000;
/// ```
use crate::scenario_kept_evidence_constants::{
    KEPT_REFERENCE_NAMESPACE,
    KEPT_REFERENCE_SETTLE_MS,
    KEPT_REFERENCE_SETTLE_STEP_MS,
};

/// Import the real-Git runner boundary and repository record.
/// What:
///     `RunningRealGit` runs real Git commands and `ScenarioRepository` holds the live repo.
/// Why:
///     The settle wait is generic over the runner and reads one scenario repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settledKeptReferences(context: ScenarioContext)
/// ```
use crate::concurrent_git_read_target::RunningRealGit;
/// What:
///  `ScenarioRepository` is the live repository handle one scenario works in:
///  its worktree,
///  branch,
///  environments and editor paths.
///  Its sibling `RunningRealGit` above is the real-Git runner the wait uses to read into that repository.
/// Why:
///  the settle wait below is generic over the runner and reads one scenario repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settledKeptReferences(context: ScenarioContext)
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import the lower-level reads this wait composes.
/// What:
///     `branch_reachable_commits`,
///     `side_refs`,
///     `read_kept_reference`,
///     `read_pruned_kept_references` and `KEPT_REFERENCE_NAMESPACE`
///     supply repository facts used by each poll and final read.
/// Why:
///     The settle wait adds only polling and final assembly around the existing reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { branchReachableCommits, readKeptReference, readPrunedKeptReferences, sideRefs } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::scenario_kept_evidence_reads::{
    branch_reachable_commits,
    read_kept_reference,
    read_pruned_kept_references,
    side_refs,
};

/// Import the settled result record.
/// What:
///     `SettledKeptReferences` holds final kept reads,
///     pruning records and reachable commit IDs.
/// Why:
///     The wait returns one record the judge can consume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { kept, pruned, reachable };
/// ```
use crate::scenario_kept_evidence_types::SettledKeptReferences;

/// What:
///  The poll pause and deadline length used by the settle wait.
/// Why:
///  Tests can shorten the wait while production keeps the TypeScript values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettleTiming = { step: Duration; settle: Duration };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeptReferenceSettleTiming {
    /// Pause between kept-reference reads.
    pub step: Duration,
    /// Longest wait before returning the observed final state.
    pub settle: Duration,
}

/// Methods that build the production or caller-stated timing.
impl KeptReferenceSettleTiming {
    /// What:
    ///  Return the timing the TypeScript fixture uses.
    /// Why:
    ///  Real scenarios poll every ten milliseconds for at most ten seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { step: KEPT_REFERENCE_SETTLE_STEP_MS, settle: KEPT_REFERENCE_SETTLE_MS }
    /// ```
    pub fn production() -> Self {
        return Self {
            step: Duration::from_millis(KEPT_REFERENCE_SETTLE_STEP_MS),
            settle: Duration::from_millis(KEPT_REFERENCE_SETTLE_MS),
        };
    }

    /// What:
    ///  Return a caller-stated poll pause and deadline.
    /// Why:
    ///  Controls exercise the wait and deadline paths without a ten-second wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new KeptReferenceSettleTiming(step, settle)
    /// ```
    pub fn new(
        step: Duration,
        settle: Duration,
    ) -> Self {
        return Self {
            step,
            settle,
        };
    }
}

/// What:
///  Wait for the pruning pass to settle kept references and read the final state.
/// Why:
///  Scenarios call this entry point with the production timing and the live runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settledKeptReferences(context)
/// ```
pub async fn settled_kept_references<R: RunningRealGit + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
) -> Result<SettledKeptReferences, String> {
    // What: Run the wait with the production timing.
    // Why: Real scenarios use the TypeScript poll step and deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await settledKeptReferencesWithTiming(runner, repository, productionTiming);
    // ```
    return settled_kept_references_with_timing(
        runner,
        repository,
        KeptReferenceSettleTiming::production(),
    )
    .await;
}

/// What:
///  Wait with caller-stated timing for the pruning pass to settle kept references.
/// Why:
///  Tests shorten the poll and deadline while checking the same state transitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settledKeptReferencesWithTiming(runner, repository, timing)
/// ```
pub async fn settled_kept_references_with_timing<R: RunningRealGit + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
    timing: KeptReferenceSettleTiming,
) -> Result<SettledKeptReferences, String> {
    // What: Read the initial reachable commit IDs.
    // Why: Each poll checks whether a kept reference still names a reachable commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reachable = await branchReachableCommits(context);
    // ```
    let reachable_initial = branch_reachable_commits(runner, repository).await?;
    // What: Set the monotonic deadline from the stated settle duration.
    // Why: Waiting stops once the ceiling has passed even if a reference remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + KEPT_REFERENCE_SETTLE_MS;
    // ```
    let deadline: Instant = Instant::now() + timing.settle;
    // What: Poll until no kept reference names a reachable commit or the deadline passes.
    // Why: The returned final state reflects the maintained pruning pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { await tick; const refs = await sideRefs(...); ... }
    // ```
    loop {
        // What: Pause for the poll step before the next read.
        // Why: Node's setInterval iterator yields its first tick after the step too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(timing.step);
        // ```
        sleep(timing.step).await;
        // What: List currently kept references.
        // Why: Each poll checks whether any names a reachable commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refs = await sideRefs({ context, namespace: KEPT_REFERENCE_NAMESPACE });
        // ```
        let refs = side_refs(runner, repository, KEPT_REFERENCE_NAMESPACE).await?;
        // What: Check whether any kept reference names a commit the initial reachable set holds.
        // Why: A reached kept reference may still be waiting for the pruning pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reached = refs.some(pair => reachable.has(pair[1]));
        // ```
        let reached: bool = refs
            .iter()
            .any(|(_name, object)| return reachable_initial.contains(object));
        // What: Continue while a reached reference remains and the deadline has not passed.
        // Why: The loop otherwise proceeds to the final consistent reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiting = reached && Date.now() < deadline;
        // if (!waiting) { ... return ...; }
        // ```
        let waiting: bool = reached && Instant::now() < deadline;
        if !waiting {
            // What: Start an empty list of kept reference reads.
            // Why: Each listed reference is read to its subject or unreadable reason.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kept = [];
            // ```
            let mut kept = Vec::new();
            // What: Read every kept reference still standing.
            // Why: The judge needs each reference's readable subject or unreadable reason.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [name, object] of refs) kept.push(await readKeptReference({ context, name, object }));
            // ```
            for (name, object) in &refs {
                let read = read_kept_reference(
                    runner,
                    repository,
                    name.as_str(),
                    object.as_str(),
                )
                .await?;
                kept.push(read);
            }
            // What: Read the pruned kept reference log.
            // Why: Final pruning records account for references removed once a branch reached them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pruned = await readPrunedKeptReferences(context);
            // ```
            let pruned = read_pruned_kept_references(repository)?;
            // What: Read branch,
            //  remote and tag reachability again after the final references.
            // Why: The judgement checks pruning records against this final reachable set.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reachable = await branchReachableCommits(context);
            // ```
            let reachable_final = branch_reachable_commits(runner, repository).await?;
            // What: Return the final kept reads,
            //  pruning records and reachable commits.
            // Why: One record carries all three facts the judge and fixtures compare.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kept, pruned, reachable };
            // ```
            return Ok(SettledKeptReferences {
                kept,
                pruned,
                reachable: reachable_final,
            });
        }
    }
}
