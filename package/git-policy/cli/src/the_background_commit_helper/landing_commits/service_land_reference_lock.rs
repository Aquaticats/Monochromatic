//! What:
//!  What a landing does when its branch write is refused while the branch is still where the batch found it.
//! Why:
//!  Git refuses a reference update with "cannot lock ref" and "Unable to create ... File exists"
//!  when a lock file stands in the way,
//!  and the same command answers the same failure when the branch moved.
//!  The wrapper told both apart by asking the branch again:
//!  a branch that still names the commit the batch was built on did not move,
//!  so a lock is what refused the write.
//!  A landing that treated that as a moved branch retried it,
//!  and the person's next commit ended with "the branch changed 3 times while this commit was being prepared",
//!  which was false:
//!  nothing in the repository had changed
//!  (2026-11-09,
//!  a `git update-ref --stdin` of the service killed while it held `refs/heads/main.lock`).
//!  A live holder lets go within its step,
//!  so the wait is bounded by the age a lock is judged at (`stale_ref_lock_judge::MARGIN`),
//!  and the locks nothing proves gone are named,
//!  with the command that clears them,
//!  by the judgement every fetch and push already uses
//!  (`stale_ref_locks.rs`).
//!  Nothing is removed on a claim:
//!  the proof,
//!  the notice and the set-aside removal are that module's,
//!  and a lock a live process may hold is never removed
//!  (`SPEC.md`,
//!  "Reference locks left by a Git that was killed").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = await waitOutTheReferenceLocks(roots, deadline); // { gone: true } | { blocked: words }
//! ```

/// What a pass over the locks found,
/// and how one of them was judged.
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::Outcome;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::Verdict;
/// The reference locks of the repository,
/// judged and cleared by the one module that owns the proofs.
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
/// The shell quoting the notice gives the command that clears a lock.
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote;
/// The files that are candidates at all,
/// so a wait knows whether anything stands,
/// and which of them a caller names when it knows what can refuse its own write.
use crate::running_the_real_git_program::clearing_leftover_reference_locks::finding_reference_lock_files::{
    Candidate,
    ref_lock_candidates,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::clearing_all_stale_reference_locks::{
    clear_stale_ref_locks,
    clear_stale_ref_locks_of,
};
use std::path::PathBuf;
/// How often the wait looks again while a lock stands.
use std::time::Duration;
use std::time::Instant;

/// How often the wait looks at the locks again.
/// Why:
///   A live holder lets go within its step (a reference step of the service's journal took 3,438 ms at most),
/// so a wait that looks this often finds a released lock at once,
/// and the price is one walk of the Git directory and one judgement per look:
/// 50 looks a second,
/// each reading a few directory entries and the process table.
pub(crate) const REFERENCE_LOCK_POLL: Duration = Duration::from_millis(20);

/// Pauses one look between two looks at the reference locks.
/// Why here:
///  The scan that keeps a blocking pause off the runtime allows this file's pause and no other's.
///
pub(crate) fn pause_between_reference_lock_looks() {
    std::thread::sleep(REFERENCE_LOCK_POLL);
}

/// What waiting out the reference locks came to.
pub(crate) enum Waiting {
    /// Nothing stands in the way any more:
    /// the write may be tried again.
    Gone,
    /// Locks stand that nothing proves gone,
    /// and `words` names them with the command that clears each,
    /// while `locks` is the same set as paths.
    Blocked {
        /// The sentence a person reads.
        words: String,
        /// The locks that stand.
        locks: Vec<PathBuf>,
    },
}

/// What:
///  Waits until the reference locks of the repository are gone or provably stale,
///  and names the ones that are neither.
/// Why:
///   The first judgement clears what a proof reaches (the staging file of the packed references),
///  and a lock a live process holds is waited for,
///  because it lets go on its own within its step.
///  A lock younger than the margin is not judged yet,
///  so a wait that finds only those looks again rather than calling them unproven.
///  At `deadline` the judgement is made once more and whatever is left is named:
///  nothing here removes a lock it cannot prove,
///  and nothing waits past the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (true) {
///   const standing = candidates(roots);
///   if (standing.length === 0) return { gone: true };
///   const outcome = clearStaleRefLocks(roots, judge);
///   if (outcome.cleared.length > 0) return { gone: true };
///   if (outcome.left.length > 0 || outcome.displaced.length > 0) return { blocked: personWords(outcome) };
///   if (now() >= deadline) return { blocked: personWords(clearStaleRefLocks(roots, judge)) };
///   sleep(POLL);
/// }
/// ```
pub(crate) fn wait_out_the_reference_locks(
    roots: &[PathBuf],
    judge: &Judge,
    deadline: Instant,
) -> Waiting {
    loop {
        let standing: Vec<PathBuf> = ref_lock_candidates(roots)
            .into_iter()
            .map(the_lock_of)
            .collect();
        if standing.is_empty() {
            return Waiting::Gone;
        }
        let outcome: Outcome = clear_stale_ref_locks(roots, judge);
        if !outcome.cleared.is_empty() {
            return Waiting::Gone;
        }
        if !outcome.left.is_empty() || !outcome.displaced.is_empty() {
            return Waiting::Blocked {
                words: words_of(&outcome, standing.as_slice()),
                locks: standing,
            };
        }
        // Every lock standing is younger than the margin, so a live holder may still be at work: look again.
        if Instant::now() >= deadline {
            let last: Outcome = clear_stale_ref_locks(roots, judge);
            if !last.cleared.is_empty() {
                return Waiting::Gone;
            }
            let left: Vec<PathBuf> = ref_lock_candidates(roots)
                .into_iter()
                .map(the_lock_of)
                .collect();
            return Waiting::Blocked {
                words: words_of(&last, left.as_slice()),
                locks: left,
            };
        }
        std::thread::sleep(REFERENCE_LOCK_POLL);
    }
}

/// What:
///  Waits until the reference locks that can refuse one write are gone or provably stale,
///  and names the ones that are neither.
/// Why:
///   A caller that knows which locks can refuse its write asks about those and no others:
///  a lock on another reference refuses nothing it does,
///  and waiting for one holds the work behind a lock that is not in its way.
///  The judgement,
/// the poll and the words for what stands are the walk's own,
/// so a wait over one write and a wait over the whole repository answer the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (true) { const standing = candidates.filter(exists); if (!standing.length) return { gone: true }; const outcome = clearStaleRefLocksOf(candidates, judge); if (outcome.cleared.length) return { gone: true }; if (outcome.left.length || outcome.displaced.length) return { blocked: wordsOf(outcome) }; if (now() >= deadline) { ... } await sleep(POLL) }
/// ```
pub(crate) fn wait_out_the_reference_locks_of(
    candidates: &[Candidate],
    judge: &Judge,
    deadline: Instant,
) -> Waiting {
    loop {
        let standing: Vec<PathBuf> = the_locks_that_stand(candidates);
        if standing.is_empty() {
            return Waiting::Gone;
        }
        let outcome: Outcome = clear_stale_ref_locks_of(candidates, judge);
        if !outcome.cleared.is_empty() {
            return Waiting::Gone;
        }
        if !outcome.left.is_empty() || !outcome.displaced.is_empty() {
            return Waiting::Blocked {
                words: words_of(&outcome, standing.as_slice()),
                locks: standing,
            };
        }
        // Every lock standing is younger than the margin, so a live holder may still be at work: look again.
        if Instant::now() >= deadline {
            let last: Outcome = clear_stale_ref_locks_of(candidates, judge);
            if !last.cleared.is_empty() {
                return Waiting::Gone;
            }
            let left: Vec<PathBuf> = the_locks_that_stand(candidates);
            return Waiting::Blocked {
                words: words_of(&last, left.as_slice()),
                locks: left,
            };
        }
        std::thread::sleep(REFERENCE_LOCK_POLL);
    }
}

/// What:
///  The locks of `candidates` that are there now.
/// Why:
///  A lock a wait looked at may go between two looks,
///  and a line that named one which is gone would name a cause that is not true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLocksThatStand = (candidates) => candidates.map((c) => c.lock).filter(exists)
/// ```
fn the_locks_that_stand(candidates: &[Candidate]) -> Vec<PathBuf> {
    let mut standing: Vec<PathBuf> = Vec::new();
    for candidate in candidates {
        if candidate.lock.symlink_metadata().is_ok() {
            standing.push(candidate.lock.clone());
        }
    }
    return standing;
}

/// What:
///  The words for the locks that stand,
///  for the person reading the commit's failure.
/// Why:
///   A lock that is not proven stale is never removed,
/// so the person is told what was found and given a command that is safe to paste.
///  The judgement words the same facts for the journal;
///  these are the sentence a command ends with,
///  so they name every lock that stands,
///  what is known about its holder,
///  and the one command that clears them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = `A program is using ${locksNamed(held)}. Nothing proves that a Git process still holds ${locksNamed(unproven)}. If no Git process is running in this repository, remove them with \`rm -- ${quotedList(unproven)}\`.`;
/// ```
fn words_of(
    outcome: &Outcome,
    standing: &[PathBuf],
) -> String {
    let mut held: Vec<(PathBuf, String)> = Vec::new();
    let mut unproven: Vec<PathBuf> = Vec::new();
    for found in &outcome.left {
        match &found.verdict {
            // The process that has the lock open is the holder the person needs, and its words name it.
            Verdict::Held(who) => held.push((found.lock.clone(), who.clone())),
            Verdict::Unproven(_) => unproven.push(found.lock.clone()),
            Verdict::TooNew | Verdict::Stale(_) => {}
        }
    }
    if held.is_empty() && unproven.is_empty() {
        // No judgement was old enough to word anything, which a lock made during the wait leaves: name what stands.
        unproven.extend_from_slice(standing);
    }
    let mut sentences: Vec<String> = Vec::new();
    for (lock, who) in &held {
        sentences.push(format!(
            "A program is using {}: {who}.",
            locks_named(std::slice::from_ref(lock))
        ));
    }
    if !unproven.is_empty() {
        sentences.push(format!(
            "Nothing proves that a Git process still holds {}.",
            locks_named(unproven.as_slice())
        ));
        sentences.push(format!(
            "If no Git process is running in this repository, remove {} with `rm -- {}`.",
            if unproven.len() == 1 { "it" } else { "them" },
            quoted_list(unproven.as_slice())
        ));
    }
    return sentences.join(" ");
}

/// The lock a candidate names,
/// for the walks that collect them.
fn the_lock_of(
    candidate: crate::running_the_real_git_program::clearing_leftover_reference_locks::finding_reference_lock_files::Candidate
) -> PathBuf {
    return candidate.lock;
}

/// The locks as the person reads them:
/// one in full,
/// several as a list.
///
/// In TS you would write (pseudocode):
/// ```ts
/// const locksNamed = (locks) => locks.length === 1 ? `the lock \`${locks[0]}\`` : `these locks: ${locks.map((lock) => `\`${lock}\``).join(', ')}`;
/// ```
fn locks_named(locks: &[PathBuf]) -> String {
    let mut names: Vec<String> = Vec::new();
    for lock in locks {
        names.push(format!("`{}`", lock.display()));
    }
    return match names.as_slice() {
        [only] => format!("the lock {only}"),
        many => format!("these locks: {}", many.join(", ")),
    };
}

/// The locks as the words of one `rm --`,
/// each quoted so a shell reads exactly that path.
///
/// In TS you would write (pseudocode):
/// ```ts
/// const quotedList = (locks) => locks.map((lock) => shellQuote(lock)).join(' ');
/// ```
fn quoted_list(locks: &[PathBuf]) -> String {
    let mut words: Vec<String> = Vec::new();
    for lock in locks {
        words.push(shell_quote(lock.as_path()));
    }
    return words.join(" ");
}

/// The wait is controlled in the test module.
#[cfg(test)]
#[path = "service_land_reference_lock_tests.rs"]
mod tests;
