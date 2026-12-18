//! What:
//!  Claim a retry of a waiting clone's request when its last attempt is old enough.
//!  The exclusive link decides which command may offer the attempt to the commit server.
//! Why:
//!  The caller can continue without waiting for the kernel check or the property write.
//!  The interval doubles to the project's ceiling and stays there until the request is answered.
//!  See `doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gaps = theGaps();
//! if (!isDue(attempt, written, now, gaps)) return;
//! const claim = claimTheNextAttempt(folder, entry); // one link winner
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_names::{
    EntryName,
    one_past_the_highest,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_folder::UnansweredRequests;
use super::unanswered_requests_one_entry_read::open_requests;
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  The two gaps one entry's attempts are spaced by,
///  and the delay after which a waiting command nudges for itself.
/// Why:
///  The observed prompt waits size the first gap and a waiting command's own delay.
///  The longest gap bounds the rate of root sweeps for a request nothing can answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Gaps = { first: Duration; longest: Duration; waitDelay: Duration };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TheGaps {
    /// The gap after the first entry,
    /// `G0`.
    pub(crate) first: Duration,
    /// The gap no later attempt waits longer than,
    /// `Gmax`.
    pub(crate) longest: Duration,
    /// The delay after which a waiting command nudges for itself,
    /// `D`.
    pub(crate) wait_delay: Duration,
}

/// What:
///  Use the measured schedule unless a test build supplies a complete override.
/// Why:
///  At the guest's 50 ms polling interval the first boundary after the observed 219 ms wait is 250 ms.
///  The project chose 30 seconds with 28 mounted clones and an unwritable receipt.
///  See `doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md`
///  and `package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gaps = measurementOverride() ?? { first: prompt, waitDelay: prompt, longest: ceiling };
/// ```
pub(crate) fn the_gaps() -> TheGaps {
    const PROMPT_WAIT: Duration = Duration::from_millis(250);
    #[cfg(feature = "test-only-switches")]
    if let Some(gaps) = measurement_gaps(
        crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text,
    ) {
        return gaps;
    }
    return TheGaps {
        first: PROMPT_WAIT,
        longest: Duration::from_secs(30),
        wait_delay: PROMPT_WAIT,
    };
}

/// The measured delays are inputs to a disposable fixture.
/// No test delay is a release setting.
#[cfg(feature = "test-only-switches")]
const FIRST_GAP: &str = "CLI_GIT_TEST_ONLY_ZFS_RETRY_FIRST_MS";
#[cfg(feature = "test-only-switches")]
const LONGEST_GAP: &str = "CLI_GIT_TEST_ONLY_ZFS_RETRY_LONGEST_MS";
#[cfg(feature = "test-only-switches")]
const WAIT_DELAY: &str = "CLI_GIT_TEST_ONLY_ZFS_RETRY_WAIT_MS";

/// What:
/// Require all the measurement inputs and preserve the ordering of the backoff.
/// Why:
/// The measurement compares a due entry with an entry inside its gap.
/// An omitted or zero delay would make the two arms indistinguishable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (first > longest || !first || !longest || !waitDelay) return undefined;
/// ```
#[cfg(feature = "test-only-switches")]
fn measurement_gaps(read: impl Fn(&str) -> Option<String>) -> Option<TheGaps> {
    let duration = |name: &str| -> Option<Duration> {
        let millis = read(name)?.parse::<std::num::NonZeroU64>().ok()?;
        return Some(Duration::from_millis(millis.get()));
    };
    let first = duration(FIRST_GAP)?;
    let longest = duration(LONGEST_GAP)?;
    if first > longest {
        return None;
    }
    return Some(TheGaps {
        first,
        longest,
        wait_delay: duration(WAIT_DELAY)?,
    });
}

/// What:
///  How long after one attempt the next is due:
///  `G0 * 2^(n - 1)`,
///  capped at `Gmax`.
/// Why:
///   The first nudge comes `G0` after the entry was written,
///  the second twice as far,
///  and from the attempt that reaches `Gmax` on one nudge per `Gmax` for as long as the request is unanswered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gap = (n, gaps) => min(gaps.first * 2 ** (n - 1), gaps.longest);
/// ```
pub(crate) fn the_gap_before(
    attempt: u32,
    gaps: &TheGaps,
) -> Duration {
    // What: the doubling stops at the longest gap, so the shift cannot overflow either.
    // Why:  an attempt number is bounded by the names present, and a gap that had doubled past `Gmax`
    //       would be capped anyway.
    let doublings: u32 = attempt.saturating_sub(1).min(31);
    return gaps
        .first
        .saturating_mul(1u32 << doublings)
        .min(gaps.longest);
}

/// Whether one entry's attempt has waited its gap.
pub(crate) fn is_due(
    attempt: u32,
    written: SystemTime,
    now: SystemTime,
    gaps: &TheGaps,
) -> bool {
    let waited: Duration = now.duration_since(written).unwrap_or(Duration::ZERO);
    return waited >= the_gap_before(attempt, gaps);
}

/// What:
///  Take the clone's next attempt for this command,
///  or answer nothing because another command of the burst took it.
/// Why:
///   The link of one name decides the one owner,
///  so exactly one command of a burst writes and spawns,
///  and the attempt's number is one past the highest name present,
///  empty or readable,
///  which keeps a claim possible under a crash's empty file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = claimTheNextAttempt(folder, observed, entry); // undefined when another command won
/// ```
pub(crate) fn claim_when_due(
    folder: &UnansweredRequests,
    observed: EntryName,
    entry: &RequestEntry,
    now: SystemTime,
    gaps: &TheGaps,
) -> Option<EntryName> {
    return claim_if(folder, observed, entry, Some((gaps, now)));
}

/// The wait has its own measured delay.
/// Its one opportunity is tied to the exact request it published.
pub(super) fn claim_for_wait(
    folder: &UnansweredRequests,
    observed: EntryName,
    entry: &RequestEntry,
) -> Option<EntryName> {
    return claim_if(folder, observed, entry, None);
}

/// Reuse the same immutable observation and exclusive link for both contenders.
fn claim_if(
    folder: &UnansweredRequests,
    observed: EntryName,
    entry: &RequestEntry,
    due_at: Option<(&TheGaps, SystemTime)>,
) -> Option<EntryName> {
    let held = open_requests(folder.path(), folder.account()).ok()?;
    let present = UnansweredRequests::attempts_in(&held, entry.guid).ok()?;
    // A second reader may reach this point after the winner linked its claim.
    // Recheck the exact observation against the same names used to choose the next attempt.
    // A writer arriving after the listing must still win the same exclusive link.
    let (latest, current, facts) = folder.latest_for_change(&held, entry.guid, &present)?;
    if latest != observed || &current != entry {
        return None;
    }
    let modified = facts.modified().ok()?;
    if let Some((gaps, now)) = due_at {
        if !is_due(observed.attempt, modified, now, gaps) {
            return None;
        }
    }
    let claim: EntryName = EntryName {
        guid: entry.guid,
        attempt: one_past_the_highest(present.as_slice()),
    };
    let claimed: RequestEntry = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..entry.clone()
    };
    return match folder.write_whole(&held, claim, &claimed) {
        Ok(true) => Some(claim),
        Ok(false) | Err(_) => None,
    };
}

/// What:
///  Ask for one nudge of an entry the receipt does not answer,
///  when its attempt has waited its gap.
/// Why:
///  The command offers one message after winning the next claim.
///  Only the commit server opens the device,
///  and a command that lost the link writes nothing more and prints nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gaps = theGaps();
/// if (!isDue(...)) return; claimTheNextAttempt(folder, entry);
/// ```
pub(crate) fn ask_for_a_nudge(
    folder: &UnansweredRequests,
    name: EntryName,
    entry: &RequestEntry,
    offer: &mut dyn FnMut(String, String),
) -> Option<EntryName> {
    let gaps: TheGaps = the_gaps();
    return claim_and_offer(folder, name, entry, SystemTime::now(), &gaps, offer);
}

/// What:
/// Publish the winning attempt before offering exactly that record to the commit server.
/// Why:
/// A lost message,
/// a server restart or a refusal must leave the same durable fallback as a killed helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const winner = claimWhenDue(entry, now, gaps);
/// if (winner) offer(winner.name, winner.claim);
/// ```
pub(crate) fn claim_and_offer(
    folder: &UnansweredRequests,
    name: EntryName,
    entry: &RequestEntry,
    now: SystemTime,
    gaps: &TheGaps,
    offer: &mut dyn FnMut(String, String),
) -> Option<EntryName> {
    let winner = claim_when_due(folder, name, entry, now, gaps)?;
    offer_the_claim(winner, entry, offer);
    return Some(winner);
}

/// The message carries the exact contents of the claim the link made visible.
pub(super) fn offer_the_claim(
    winner: EntryName,
    entry: &RequestEntry,
    offer: &mut dyn FnMut(String, String),
) {
    let claim = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..entry.clone()
    };
    offer(winner.file_name(), claim.text());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unanswered_requests_nudge_tests.rs"]
mod tests;

/// The measurement executable alone accepts explicitly chosen test delays.
#[cfg(all(test, feature = "test-only-switches"))]
#[path = "unanswered_requests_measurement_inputs_tests.rs"]
mod measurement_inputs;
