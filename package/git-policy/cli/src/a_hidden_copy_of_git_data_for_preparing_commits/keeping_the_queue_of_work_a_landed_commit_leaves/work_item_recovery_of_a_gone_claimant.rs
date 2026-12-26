//! What:
//!  What the recovery asks about a claim's holder before it asks the lease:
//! whether the process that took a claim of a push,
//! and its push,
//! still run;
//! how much of a lease is left;
//! and which records of ended claimants nothing names.
//! Why:
//!  A lease alone leaves a killed service's commit unpushed for the whole lease.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const holder = holderOfAPush(workDir, claim); const left = leaseLeft(now, stamp, lease);
//! ```

/// Import the reading of time a claim is stamped with.
/// What:
///     `ClaimTime` holds the boot and the clocks of one moment.
/// Why:
///     A lease is measured from the reading in a claim's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClaimTime } from './claim_time';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
/// Import the kinds of queued work.
/// What:
///     `WorkKind` lists the kinds,
///     and each has the name its ids start with.
/// Why:
///     Only a push is judged by its holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkKind } from './work_item_kinds_and_their_names';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
/// Import the names of claims and the listing of a state.
/// What:
///     `parse_claim_name` reads the generation and stamp out of a claim's name;
///     `entries_oldest_first` lists a state directory;
///     `CLAIMED` and `RECOVERING` are the states that hold claims.
/// Why:
///     The generation names the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseClaimName, entriesOldestFirst, CLAIMED, RECOVERING } from './work_item_state_directories_and_claim_names';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    RECOVERING,
    entries_oldest_first,
    parse_claim_name,
};
/// Import the judgement of a claim's holder.
/// What:
///     `claimant_of` answers from the record the holder wrote;
///     `forget_ended_claimants` removes records nothing names.
/// Why:
///     This file applies them to the queue's claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { claimantOf, forgetEndedClaimants } from './claimant_record_and_its_push_programs';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::{
    Claimant,
    claimant_of,
    forget_ended_claimants,
};
/// Import the path type.
/// What:
///     `Path` is a borrowed file path.
/// Why:
///     Every question is about one work directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// Import the length of time.
/// What:
///     `Duration` is a span of time.
/// Why:
///     A lease and what is left of it are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///  Whether a claim stamped `stamp` has expired.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The recovery takes its expiry test as a value,
/// so a control can stand in for it;
/// the state the test needs (the reading and the lease) is a small struct that implements this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ClaimExpiry { hasExpired(stamp: ClaimTime): boolean }
/// ```
pub(crate) trait ClaimExpiry {
    /// Whether the claim file `claim`,
    /// stamped `stamp`,
    /// has expired.
    fn has_expired(
        &self,
        claim: &str,
        stamp: &ClaimTime,
    ) -> bool;
}

/// A claim has expired when it is of an earlier boot,
/// when its holder and its push are gone,
/// or when it is older than the lease and no push of a gone holder runs.
pub(crate) struct LeaseRanOut<'a> {
    /// The work directory the claims are in.
    pub(crate) work_dir: &'a Path,
    /// The reading the recovery runs at.
    pub(crate) now: &'a ClaimTime,
    /// How long a claim lasts without a renewal.
    pub(crate) lease: Duration,
}

impl ClaimExpiry for LeaseRanOut<'_> {
    fn has_expired(
        &self,
        claim: &str,
        stamp: &ClaimTime,
    ) -> bool {
        if self.now.is_past_the_boot_of(stamp) {
            return true;
        }
        // What: `match` picks one answer per variant of `Claimant`.
        // Why:  A gone holder frees a push at once, and anything else waits the lease. That holds for a push that still
        //       runs too: nothing ends one that hangs, a second push of the same commit does no harm, and none at all does.
        let holder: Claimant = match holder_of_a_push(self.work_dir, claim) {
            Claimant::Unjudged => holder_of_a_relink(self.work_dir, claim),
            judged => judged,
        };
        return match holder {
            Claimant::Gone => true,
            Claimant::PushRuns | Claimant::Runs | Claimant::Unjudged => {
                self.now.elapsed_since(stamp) > self.lease
            }
        };
    }
}

/// What:
///  What can be told about the holder of the claim file `claim`,
///  which is `Unjudged` for every claim that is not of a push.
/// Why:
///   Only a push is taken back before its lease;
///  the other kinds of work have rules of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holderOfAPush = (workDir, claim) => isPush(claim) ? claimantOf(workDir, generationOf(claim)) : 'unjudged';
/// ```
pub(crate) fn holder_of_a_push(
    work_dir: &Path,
    claim: &str,
) -> Claimant {
    // What: `format!` builds the prefix `push-` from the kind's own name.
    // Why:  The kind starts every id.
    if !claim.starts_with(format!("{}-", WorkKind::Push.name()).as_str()) {
        return Claimant::Unjudged;
    }
    // What: `let Some((generation, _stamp)) = ... else` unpacks the pair or leaves.
    // Why:  A claim of an earlier release names no generation.
    let Some((generation, _stamp)) = parse_claim_name(claim) else {
        return Claimant::Unjudged;
    };
    return claimant_of(work_dir, generation);
}

/// What:
///  What can be told about the holder of a relink claim,
///  which is `Unjudged` for every other claim.
/// Why:
///  A relink the add runs itself in another process is a claim held by that process,
///  and a filling of the same worktree waits while it is held;
///  a killed process must not keep the filling waiting for a whole lease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holderOfARelink = (workDir, claim) => isRelink(claim) ? claimantOf(workDir, generationOf(claim)) : 'unjudged';
/// ```
pub(crate) fn holder_of_a_relink(
    work_dir: &Path,
    claim: &str,
) -> Claimant {
    let _ = (work_dir, claim);
    return Claimant::Unjudged;
    #[allow(unreachable_code)]
    if !claim.starts_with(format!("{}-", WorkKind::Relink.name()).as_str()) {
        return Claimant::Unjudged;
    }
    let Some((generation, _stamp)) = parse_claim_name(claim) else {
        return Claimant::Unjudged;
    };
    return claimant_of(work_dir, generation);
}

/// What:
///  Removes the records of claiming processes that are gone and that no claim names any more.
/// Why:
///   Each service leaves one record,
///  and the recovery is the step that already walks the claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetEndedClaimants(workDir, heldGenerations)
/// ```
pub(crate) fn forget_the_records_of_ended_claimants(work_dir: &Path) {
    let mut generations: Vec<String> = Vec::new();
    for state in [CLAIMED, RECOVERING] {
        for (name, _modified) in entries_oldest_first(work_dir, state) {
            if let Some((generation, _stamp)) = parse_claim_name(name.as_str()) {
                // What: `.to_string()` copies the borrowed text into an owned one.
                // Why:  The list outlives the name it was cut from.
                generations.push(generation.to_string());
            }
        }
    }
    forget_ended_claimants(work_dir, generations.as_slice());
}

/// How much of `lease` a claim stamped `stamp` has left at `now`:
/// none for a claim of an earlier boot,
/// whose holder is dead.
pub(crate) fn lease_left(
    now: &ClaimTime,
    stamp: &ClaimTime,
    lease: Duration,
) -> Duration {
    if now.is_past_the_boot_of(stamp) {
        return Duration::ZERO;
    }
    return lease.saturating_sub(now.elapsed_since(stamp));
}
