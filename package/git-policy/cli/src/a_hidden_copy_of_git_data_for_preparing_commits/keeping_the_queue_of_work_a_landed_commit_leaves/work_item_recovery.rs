//! What:
//!  The recovery half of the work-item record:
//! the claims whose lease ran out go back to `pending` (or to `failed`),
//! and a killed recovery's leftovers are removed.
//! Why:
//!  A consumer killed at any instruction is noticed by its lease,
//! never by a process id;
//! the code is apart from `work_item.rs`
//!  so each file stays within the size limit,
//! and `work_item.rs` re-exports what callers use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const stale of claimed.filter(expired)) requeue(stale)
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::is_valid_id;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::{
    GivenUpNotice,
    NoNotice,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    FAILED,
    PENDING,
    RECOVERING,
    claim_file_name,
    id_of_entry,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    entries_oldest_first,
    new_generation,
    parse_claim_name,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
/// Import the judgement of a claim's holder.
/// What:
///     `claimant_of` says whether the process that took a claim,
/// and its push,
/// still run;
///     `announce_claimant` writes this process down;
///     `forget_ended_claimants` removes the records nothing names.
/// Why:
///     A push held by a process that is gone is taken back without waiting for its lease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { claimantOf, announceClaimant, forgetEndedClaimants } from './claimant_record_and_its_push_programs';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::{
    Claimant,
    announce_claimant,
    claimant_of,
    forget_ended_claimants,
};
/// Import the kinds of queued work.
/// What:
///     `WorkKind` lists the kinds,
/// and each has the name its ids start with.
/// Why:
///     Only a push is judged by its holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkKind } from './work_item_kinds_and_their_names';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use std::path::{
    Path,
    PathBuf,
};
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
pub const STRAY_TEMPORARY_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// The end of the name of a recovery's temporary file.
pub const TEMPORARY_SUFFIX: &str = ".retry";

/// What:
///  Return claims whose lease ran out to `pending` with one more try,
/// or to `failed` at `max_tries`.
///  Returns how many were moved.
/// Why:
///   This is how a consumer killed at any instruction is noticed when nothing says its successor started:
/// by its lease,
///  never by a process id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const stale of claimed.filter((c) => now.elapsedSince(c.stamp) > lease)) requeue(stale)
/// ```
pub fn requeue_expired(
    work_dir: &Path,
    now: &ClaimTime,
    lease: Duration,
    max_tries: u32,
) -> usize {
    return requeue_expired_reporting(work_dir, now, lease, max_tries).moved;
}

/// What:
///  What a recovery pass did:
/// how many claims it moved,
/// and the items it gave up on.
/// Why:
///   An item that reaches `failed` through recovery was never settled by a handler,
/// so nothing recorded a notice for it;
/// the caller needs the items to tell the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recovered = { moved: number; givenUp: WorkItem[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Recovered {
    /// How many claims this pass moved to `pending` or `failed`.
    pub moved: usize,
    /// The decoded items it moved to `failed` because they reached the try limit.
    pub given_up: Vec<WorkItem>,
}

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
struct LeaseRanOut<'a> {
    /// The work directory the claims are in.
    work_dir: &'a Path,
    /// The reading the recovery runs at.
    now: &'a ClaimTime,
    /// How long a claim lasts without a renewal.
    lease: Duration,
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
        // Why:  A gone holder frees a push at once, a push that still runs keeps it, and anything else waits the lease.
        return match holder_of_a_push(self.work_dir, claim) {
            Claimant::Gone => true,
            Claimant::PushRuns => false,
            Claimant::Runs | Claimant::Unjudged => self.now.elapsed_since(stamp) > self.lease,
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
fn holder_of_a_push(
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

/// `requeue_expired` that also gives the items it moved to `failed` for want of tries.
pub fn requeue_expired_reporting(
    work_dir: &Path,
    now: &ClaimTime,
    lease: Duration,
    max_tries: u32,
) -> Recovered {
    return requeue_with(
        work_dir,
        now,
        max_tries,
        &LeaseRanOut {
            work_dir,
            now,
            lease,
        },
    );
}

/// What:
///  `requeue_expired_reporting` with a step told about each item that is given up before the item moves to `failed`.
/// Why:
///   The notice that names an abandoned push is the person's only remaining word about it,
/// and a record in `failed` is scanned by nothing:
/// a kill between the move and the notice would leave the branch abandoned in silence.
/// The item is told about while it is in `recovering` under this instance's own name,
/// where no other instance can touch it,
/// and a kill after the notice leaves it to be recovered once more,
/// which replaces the notice instead of losing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// requeueExpiredTelling(workDir, now, lease, maxTries, (item) => recordPushSkip(item))
/// ```
pub(crate) fn requeue_expired_reporting_telling(
    work_dir: &Path,
    now: &ClaimTime,
    lease: Duration,
    max_tries: u32,
    tell: &dyn GivenUpNotice,
) -> Recovered {
    return requeue_with_telling(
        work_dir,
        now,
        max_tries,
        &LeaseRanOut {
            work_dir,
            now,
            lease,
        },
        tell,
    );
}

/// What:
///  Return every claim of an id starting `prefix` to `pending` at a service start,
///  or to `failed` when its tries run out.
/// Why:
///   The main worktree's service is the one instance that drains the common directory's queue,
///  and a service killed while it held a landed sweep leaves the record claimed;
///  the next service of that worktree should begin the sweep again rather than wait a whole lease.
///  Only the named kind is taken back here,
///  so another live instance's claim of other work is untouched.
pub(crate) fn requeue_claims_matching_at_start(
    work_dir: &Path,
    now: &ClaimTime,
    max_tries: u32,
    prefix: &str,
) -> usize {
    let mut moved: usize = 0;
    for state in [CLAIMED, RECOVERING] {
        for (name, _modified) in entries_oldest_first(work_dir, state) {
            if name.ends_with(TEMPORARY_SUFFIX) {
                continue;
            }
            if !id_of_entry(name.as_str()).starts_with(prefix) {
                continue;
            }
            if recover(work_dir, state, name.as_str(), now, max_tries, &NoNotice).is_some() {
                moved += 1;
            }
        }
    }
    return moved;
}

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
pub fn next_claim_expiry(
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
            //  short pause a look takes for no time left, rather than at the end of the lease.
            let left: Duration = match holder_of_a_push(work_dir, name.as_str()) {
                Claimant::Gone | Claimant::PushRuns => Duration::ZERO,
                Claimant::Runs | Claimant::Unjudged => {
                    lease_left(now, &stamp_of_entry(name.as_str(), modified), lease)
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

/// How much of `lease` a claim stamped `stamp` has left at `now`:
/// none for a claim of an earlier boot,
/// whose holder is dead.
fn lease_left(
    now: &ClaimTime,
    stamp: &ClaimTime,
    lease: Duration,
) -> Duration {
    if now.is_past_the_boot_of(stamp) {
        return Duration::ZERO;
    }
    return lease.saturating_sub(now.elapsed_since(stamp));
}

/// The reading in a claim's file name,
/// or for a claim by an earlier release the wall-clock time of its last stamp.
fn stamp_of_entry(
    name: &str,
    modified: SystemTime,
) -> ClaimTime {
    return match parse_claim_name(name) {
        Some((_token, stamp)) => stamp,
        None => ClaimTime::from_wall(modified),
    };
}

/// What:
///  Take each claim whose reading `expired` accepts,
/// by renaming the exact file name that was looked at into `recovering` under a generation of its own,
/// then return it to `pending` with one more try,
/// or to `failed` at `max_tries`.
/// Returns how many were moved.
/// Why:
///   The look and the take are separate moments,
/// and in between another instance may have returned the same claim and claimed it again,
/// or its holder may have renewed it.
/// Both change the name,
/// so the take of the old name finds nothing and takes nothing:
/// the rename is the only check and it is atomic.
/// The file in `recovering` is this instance's alone,
/// so its record
///  is rewritten there whole (a temporary file renamed over it) and the item reaches `pending` by one rename;
/// a recovery killed anywhere leaves the item in exactly one place,
/// and an item left in `recovering` runs out its lease and is recovered like a claim,
/// which costs it one more try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const seen of claimed.filter(expired)) { if (await tryRename(seen.name, owned)) { await rewrite(owned); await rename(owned, pending) } }
/// ```
pub(crate) fn requeue_with(
    work_dir: &Path,
    now: &ClaimTime,
    max_tries: u32,
    expired: &dyn ClaimExpiry,
) -> Recovered {
    return requeue_with_telling(work_dir, now, max_tries, expired, &NoNotice);
}

// A control's own kill, set for the pass that runs on this thread: the pass writes the person's words and then stops,
//  which is the state a process killed at that instruction leaves. The window between the words and the move to `failed`
//  is the one a notice must survive, and no control can kill the process exactly there; a pass that returns instead of
//  moving leaves the same files, because nothing after that line runs. Only a control build has it.
#[cfg(test)]
thread_local! {
    /// Whether this thread's recovery stops after the words,
    /// which no release build can do.
    pub(crate) static KILLED_AFTER_THE_WORDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `requeue_with` with the step told about each item it gives up,
/// before the item moves to `failed`.
pub(crate) fn requeue_with_telling(
    work_dir: &Path,
    now: &ClaimTime,
    max_tries: u32,
    expired: &dyn ClaimExpiry,
    tell: &dyn GivenUpNotice,
) -> Recovered {
    let mut recovered: Recovered = Recovered::default();
    for state in [CLAIMED, RECOVERING] {
        for (name, modified) in entries_oldest_first(work_dir, state) {
            if name.ends_with(TEMPORARY_SUFFIX) {
                remove_stray_temporary(work_dir, state, name.as_str(), modified, now);
                continue;
            }
            if !expired.has_expired(name.as_str(), &stamp_of_entry(name.as_str(), modified)) {
                continue;
            }
            if let Some(given_up) = recover(work_dir, state, name.as_str(), now, max_tries, tell) {
                recovered.moved += 1;
                recovered.given_up.extend(given_up);
            }
        }
    }
    forget_the_records_of_ended_claimants(work_dir);
    return recovered;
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
fn forget_the_records_of_ended_claimants(work_dir: &Path) {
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

/// Removes a recovery's temporary file that a killed recovery left,
/// once it is old enough that nobody can still be using it.
fn remove_stray_temporary(
    work_dir: &Path,
    state: &str,
    name: &str,
    modified: SystemTime,
    now: &ClaimTime,
) {
    if now.elapsed_since(&ClaimTime::from_wall(modified)) > STRAY_TEMPORARY_AGE {
        let _removed = std::fs::remove_file(state_directory(work_dir, state).join(name));
    }
}

/// Returns the claim file `name` of `state` to `pending` or `failed`;
/// nothing when another instance moved it first,
/// otherwise the item when it was given up on (moved to `failed` for want of tries).
fn recover(
    work_dir: &Path,
    state: &str,
    name: &str,
    now: &ClaimTime,
    max_tries: u32,
    tell: &dyn GivenUpNotice,
) -> Option<Option<WorkItem>> {
    let id: &str = id_of_entry(name);
    // Each take is by a process that may hold the claim for a moment, so it is written down like a claim's taker.
    if id.starts_with(format!("{}-", WorkKind::Push.name()).as_str()) {
        announce_claimant(work_dir);
    }
    // A claim by an earlier release was not checked when it was queued;
    // an id whose names would not fit goes to `failed` by its
    //  own name,
    // since the longer name of this release's claim or of its temporary file could not be made.
    if !is_valid_id(id) {
        let moved: bool = create_private_directory_all(state_directory(work_dir, FAILED).as_path())
            .is_ok()
            && std::fs::rename(
                state_directory(work_dir, state).join(name),
                state_directory(work_dir, FAILED).join(id),
            )
            .is_ok();
        log(format!(
            "the claim {name:?} is not of a kind and a suffix of at most {} characters, so it was {}",
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::MAX_ID_SUFFIX_LENGTH,
            if moved { "moved to failed" } else { "left where it is because moving it failed" }
        )
        .as_str());
        return moved.then_some(None);
    }
    let Ok(token) = new_generation() else {
        return None;
    };
    let owned_name: String = claim_file_name(id, token.as_str(), now);
    let recovering: PathBuf = state_directory(work_dir, RECOVERING);
    if create_private_directory_all(recovering.as_path()).is_err() {
        return None;
    }
    let owned: PathBuf = recovering.join(owned_name.as_str());
    // The take: only one instance can rename this exact name, and a claim that was renewed or claimed again is not this name.
    if std::fs::rename(state_directory(work_dir, state).join(name), owned.as_path()).is_err() {
        return None;
    }
    // A record that cannot be read after it was taken is settled like one that cannot be decoded: leaving it in `recovering`
    //  would have every later pass take it, fail the same way, and keep the service waiting on it for good.
    //  A named pipe at its name answers as unreadable at once (`crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text`), where a plain read would
    //  wait for a writer that may never come.
    let failed_folder: PathBuf = state_directory(work_dir, FAILED);
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(owned.as_path()) else {
        // The folder is made first, as the queue's own writer makes it, so a queue whose `failed` folder was removed still
        //  settles the record instead of taking it again every pass.
        return (create_private_directory_all(failed_folder.as_path()).is_ok()
            && std::fs::rename(owned.as_path(), failed_folder.join(id)).is_ok())
        .then_some(None);
    };
    let (target, given_up): (&str, Option<WorkItem>) = match WorkItem::decode(text.as_str()) {
        Ok(mut item) if item.id() == id || item.id_before_the_branch() == id => {
            item.tries += 1;
            let rewritten: PathBuf = recovering.join(format!("{owned_name}{TEMPORARY_SUFFIX}"));
            let destination: &str = if item.tries >= max_tries {
                FAILED
            } else {
                PENDING
            };
            // What: the last try's answer when this attempt gives the record up, and nothing while it waits for another try.
            // Why:  only the failed record is read after its worktree and reason file are gone.
            // In TS: `const lastFailure = destination === FAILED ? tell.lastFailureForTheRecord(item) : undefined;`
            let last_failure: Option<String> = if destination == FAILED {
                tell.last_failure_for_the_record(&item)
            } else {
                None
            };
            if std::fs::write(
                rewritten.as_path(),
                item.encode_with_last_failure(last_failure.as_deref()),
            )
            .is_err()
                || std::fs::rename(rewritten.as_path(), owned.as_path()).is_err()
            {
                return None;
            }
            // The word about a push given up on comes before the move: nothing scans `failed`, so a kill in between would
            //  abandon the branch in silence. The item is this instance's alone in `recovering` here.
            //  A word that cannot be written does not settle it either: the item stays in `recovering`, where a later pass
            //  tries the notice again and replaces it rather than losing it.
            if destination == FAILED && !tell.tell(&item) {
                return None;
            }
            #[cfg(test)]
            if destination == FAILED && KILLED_AFTER_THE_WORDS.with(std::cell::Cell::get) {
                // The control's kill: the words are written and this pass stops here, which is what a killed process leaves.
                return None;
            }
            (destination, (destination == FAILED).then_some(item))
        }
        // The record never changes once it is pending,
        // so this is a record that was never readable,
        // or one of other work than
        //  its name says,
        // which a handler would run and settle under the wrong id.
        _ => (FAILED, None),
    };
    let moved: bool =
        std::fs::rename(owned.as_path(), state_directory(work_dir, target).join(id)).is_ok();
    // The record is where nothing reads it again, so whatever a notice kept for a later telling is owed no longer. A kill
    //  between the move and this line leaves one small file that nothing reads, which is what a kill at any instruction costs.
    if moved && let Some(given_up_item) = given_up.as_ref() {
        tell.settled(given_up_item);
    }
    return moved.then_some(given_up);
}

/// What:
///  `#[cfg(test)]` builds the next module only for tests;
///  `#[path]` names its file.
/// Why:
///   The early take of a gone claimant's push is tested beside the recovery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // work_item_recovery_of_a_gone_claimant.test.ts
/// ```
#[cfg(test)]
#[path = "work_item_recovery_of_a_gone_claimant_tests.rs"]
mod gone_claimant_tests;
