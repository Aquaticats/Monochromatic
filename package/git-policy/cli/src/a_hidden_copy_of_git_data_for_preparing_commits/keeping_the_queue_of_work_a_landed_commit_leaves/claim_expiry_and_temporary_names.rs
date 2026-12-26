//! What:
//!  The wait until a held claim may be looked at again,
//!  and the names and age of a recovery's temporary files.
//! Why:
//!  A claim whose holder is gone is looked at sooner than its lease,
//!  and a temporary file of a recovery is not a claim.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! nextClaimExpiry(workDir, now, lease); const strayAge = 24 * 60 * 60;
//! ```

use super::work_item_recovery_of_a_gone_claimant::{
    holder_of_a_push,
    holder_of_a_relink,
    lease_left,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::Claimant;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    RECOVERING,
    entries_oldest_first,
    parse_claim_name,
};
use std::path::Path;
use std::time::{
    Duration,
    SystemTime,
};

/// The most a stray temporary file of a recovery may age before a recovery removes it.
/// Measured:
/// the longest wrapper command in the commit timing log (1,051 commits,
/// 2026-11-02T09:01:37Z to 2026-11-03T15:10:12Z) took 750.6 s and the longest worktree add in the
///  add timing log (48 adds,
/// 2026-11-03T08:55Z to 15:06Z) 539.7 s,
/// so a day is about a hundred times the longest.
/// Kept as the coordinator's pick under the owner's delegation,
/// open to the owner's veto (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Sizes and ages of the service's own housekeeping").
pub(crate) const STRAY_TEMPORARY_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// The end of the name of a recovery's temporary file.
pub(crate) const TEMPORARY_SUFFIX: &str = ".retry";

/// What:
///  How long until the first claim that is still held runs out its lease,
/// or nothing when no claim is held.
/// Why:
///   An instance that finds claims it may not take yet has nothing to wake it when they run out,
/// so the service asks when to look again;
/// without this,
/// work whose holder died would wait for the next commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.min(...claimed.map((c) => lease - now.elapsedSince(c.stamp)))
/// ```
pub(crate) fn next_claim_expiry(
    work_dir: &Path,
    now: &ClaimTime,
    lease: Duration,
) -> Option<Duration> {
    // The least of what every held claim has left; the temporary files of a recovery are not claims.
    let mut least: Option<Duration> = None;
    for state in [CLAIMED, RECOVERING] {
        for (name, modified) in entries_oldest_first(work_dir, state) {
            if name.ends_with(TEMPORARY_SUFFIX) {
                continue;
            }
            // What: `match` picks by what can be told about the holder.
            // Why:  A gone holder's push, and the push a gone holder's program still sends, are looked at again after the
            //  short pause a look takes for no time left, rather than at the end of the lease; a relink claim is looked at
            //  again after the short pause too, so a holder that ended is noticed without waiting a whole lease.
            let held: Claimant = match holder_of_a_push(work_dir, name.as_str()) {
                Claimant::Unjudged => holder_of_a_relink(work_dir, name.as_str()),
                judged => judged,
            };
            let left: Duration =
                if name.starts_with(format!("{}-", WorkKind::Relink.name()).as_str()) {
                    Duration::ZERO
                } else {
                    match held {
                        Claimant::Gone | Claimant::PushRuns => Duration::ZERO,
                        Claimant::Runs | Claimant::Unjudged => {
                            lease_left(now, &stamp_of_entry(name.as_str(), modified), lease)
                        }
                    }
                };
            least = Some(match least {
                Some(known) => known.min(left),
                None => left,
            });
        }
    }
    return least;
}

/// The reading in a claim's file name,
/// or for a claim by an earlier release the wall-clock time of its last stamp.
pub(crate) fn stamp_of_entry(
    name: &str,
    modified: SystemTime,
) -> ClaimTime {
    return match parse_claim_name(name) {
        Some((_token, stamp)) => stamp,
        None => ClaimTime::from_wall(modified),
    };
}
