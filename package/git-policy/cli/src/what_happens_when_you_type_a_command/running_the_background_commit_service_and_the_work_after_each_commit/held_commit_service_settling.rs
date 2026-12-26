//! What:
//!  The service's settling of the held commits of its worktree:
//!  when it looks,
//!  which records it tries again,
//!  the lock watch it sleeps on,
//!  the push each landed commit owes,
//!  and the growing pause of a file system without a watch.
//! Why:
//!  The owner's rule is "Commits should never fail":
//!  a commit held behind a reference lock lands by itself once the lock is gone,
//!  not only when a stranger's command finds it.
//!  The settlement is the one `held_commit_settle.rs` holds,
//!  with the clearing a service may do (`Clearing::Proved`),
//!  so no second way to land exists.
//!  A conflict or a state the settlement cannot move stays held and is said once:
//!  it is tried again only when the branch or a lock of the commit changed.
//!  Nothing is looked at or watched while no held record stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const state = HeldService.atStart(reports);
//! const wait = state.look(context, instance, ownGitDir, work, busy, counted);
//! // ... wait on the queue or on wait.watch ...
//! ```

use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::{
    Settled,
    settled_words,
};
use crate::the_background_commit_helper::landing_commits::service_journal::Recovery;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::one;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::{
    Clearing,
    HolderIdentity,
    WaitingState,
    holder_alive,
    live_git_holder,
    waiting_state_now,
};
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::{
    Handled,
    RecoveryReport,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_lock_watch::HeldWatch;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_watch_and_push::{
    Fingerprint,
    HeldWait,
    WaitingSeen,
    records_of,
    fingerprint_of,
    locks_match,
    promote_push_of,
    watch_directories,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Held,
    path_of,
};
use std::collections::{
    HashMap,
    HashSet,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;

/// The first pause between looks at a held commit's lock where no watch can be set.
/// Why this number:
///  it is the inner lock wait's own fallback pace (`POLL_PAUSE`,
///  `watching_the_lock_folder.rs`),
///  whose 50 ms follows the measured holds of Git's own short commands in this repository,
///  15 to 100 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LOCK_POLL_FIRST = 50;
/// ```
pub(crate) const HELD_LOCK_POLL_FIRST: Duration = Duration::from_millis(50);

/// The longest pause between looks at a waiting held commit while a watch works.
/// Why this number:
///  the watch sees every lock removal at once,
///  so the pause is only for a Git that ended without touching its lock;
///  thirty seconds keeps such an end noticed while a long-lived held commit costs one look every
///  thirty seconds and no more.
/// Measured on 2026-12-26 in a guest with about 2,000 sleeping
///  processes:
/// one look at the same lock with the same holder starts no program and writes and
///  syncs nothing;
/// cost is one ref read,
/// stat calls on the lock and pid files and one /proc/pid
///  read of the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LOCK_POLL_LARGEST_WITH_WATCH = 30000;
/// ```
pub(crate) const HELD_LOCK_POLL_LARGEST_WITH_WATCH: Duration = Duration::from_secs(30);

/// The longest pause between looks at a waiting held commit where no watch works.
/// Why this number:
///  without a watch the pause is also how a lock removal is noticed;
///  two seconds keeps that quick while a long-lived held commit costs one look every two seconds
///  and no more.
/// Measured on 2026-12-26 in a guest with about 2,000 sleeping processes:
/// one
///  look at the same lock with the same holder starts no program and writes and syncs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH = 2000;
/// ```
pub(crate) const HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH: Duration = Duration::from_secs(2);

/// The service's memory of the held commits it looked at.
pub(crate) struct HeldService {
    /// The branch value and locks each record was last tried at.
    last: HashMap<(PathBuf, u64), Fingerprint>,
    /// What a waiting record looked like at its last try and the live holder it waits for,
    /// so the same lock with the same holder starts no settlement.
    waiting_seen: HashMap<(PathBuf, u64), WaitingSeen>,
    /// The pause between two looks while a lock is waited for.
    pub(crate) fallback: Duration,
    /// The records whose last outcome was waiting for locks,
    /// tried again at every look because a lock a living Git holds can be freed without the file changing.
    waiting: HashSet<(PathBuf, u64)>,
    /// The batch numbers a start recovery just tried and left held,
    /// skipped on the first look so they are not tried and said twice.
    skip: HashSet<u64>,
    /// Whether this look follows a pause,
    /// the only look that tries a waiting record again unchanged.
    pause: bool,
}

impl HeldService {
    /// What:
    ///  A service whose start recovery reported these batches held.
    /// Why:
    ///  That recovery already tried each of them and wrote the one line about it,
    ///  so the first look records their state without trying and saying them twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// HeldService.atStart(reports) // held = new Set(reports.filter(isHeld).map(r => r.seq))
    /// ```
    pub(crate) fn at_start(reports: &[RecoveryReport]) -> Self {
        let mut skip: HashSet<u64> = HashSet::new();
        for report in reports {
            if report.decision == Recovery::Hold && report.handled == Handled::Held {
                skip.insert(report.seq);
            }
        }
        return Self {
            last: HashMap::new(),
            waiting_seen: HashMap::new(),
            waiting: HashSet::new(),
            fallback: HELD_LOCK_POLL_FIRST,
            skip,
            pause: false,
        };
    }

    /// What:
    ///  Grows the pause after a look where no watch could be set.
    /// Why:
    ///  Doubling thins the looks out and the upper bound keeps a release noticed within a fixed time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.grow() // fallback = min(fallback * 2, LARGEST)
    /// ```
    pub(crate) fn grow(
        &mut self,
        watched: bool,
    ) {
        let largest: Duration = if watched {
            HELD_LOCK_POLL_LARGEST_WITH_WATCH
        } else {
            HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH
        };
        self.fallback = self.fallback.saturating_mul(2).min(largest);
    }

    /// What:
    ///  Marks the next look as one that follows a pause.
    /// Why:
    ///  Only a pause tries a waiting record whose branch and locks are unchanged,
    ///  for a Git that ended without touching its lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.pause_due()
    /// ```
    pub(crate) fn pause_due(&mut self) {
        self.pause = true;
    }

    /// What:
    ///  Looks at the held records of the service's worktree,
    ///  settles the ones whose branch or locks changed,
    ///  promotes the pushes of the ones that landed,
    ///  and answers the watch to sleep on.
    /// Why:
    ///  The settlement is the existing one with `Clearing::Proved`.
    ///  Several records are settled in batch order,
    ///  so the second is carried onto the branch the first moved.
    ///  A record whose state did not change since its last try is left alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.look(context, instance, ownGitDir, work, busy, counted)
    /// ```
    pub(crate) fn look(
        &mut self,
        context: &LandContext,
        instance: Option<&str>,
        own_git_dir: Option<&Path>,
        work: &UnboundedSender<Wake>,
        busy: &Arc<AtomicUsize>,
        counted: &mut bool,
    ) -> HeldWait {
        let records: Vec<Held> = records_of(context, instance, own_git_dir);
        let pause: bool = std::mem::take(&mut self.pause);
        let watch: Option<HeldWatch> = if records.is_empty() {
            None
        } else {
            HeldWatch::on(watch_directories(records.as_slice()).as_slice())
        };
        let mut woke: Vec<PathBuf> = Vec::new();
        let mut present: HashSet<(PathBuf, u64)> = HashSet::new();
        let mut live_scans: HashMap<PathBuf, Option<HolderIdentity>> = HashMap::new();
        // The branches whose earlier commit waits in this look.
        let mut waits_ahead: HashSet<(PathBuf, Vec<u8>)> = HashSet::new();
        for held in &records {
            // A control lets a lock go here, between two records of one look.
            service_fault::reach("held-one-more-record-is-looked-at");
            let key: (PathBuf, u64) = (held.git_dir.clone(), held.seq);
            present.insert(key.clone());
            let branch: (PathBuf, Vec<u8>) =
                (held.git_dir.clone(), held.reference.bytes().to_vec());
            if waits_ahead.contains(&branch) && waits_ahead.is_empty() {
                // Landing this one now would put it before a commit that was made earlier.
                self.waiting.insert(key);
                continue;
            }
            let cheap: WaitingState = waiting_state_now(held);
            let seen: Option<WaitingSeen> = self.waiting_seen.get(&key).cloned();
            let same_locks: bool = locks_match(seen.as_ref(), &cheap);
            let fingerprint: Fingerprint = fingerprint_of(context, held);
            if self.skip.contains(&held.seq) {
                self.last.insert(key.clone(), fingerprint);
                self.waiting.insert(key.clone());
                self.waiting_seen.insert(
                    key,
                    WaitingSeen {
                        state: cheap,
                        live_holder: None,
                    },
                );
                waits_ahead.insert(branch);
                continue;
            }
            let was_waiting: bool = self.waiting.contains(&key);
            let same: bool = self.last.get(&key) == Some(&fingerprint);
            if !was_waiting && same {
                continue;
            }
            let branch_before_the_try: Option<String> = fingerprint.branch.clone();
            let standing: bool = !cheap.locks.is_empty();
            if standing {
                let holder: Option<HolderIdentity> = cheap.pid_holder.clone().or_else(|| {
                    return seen
                        .as_ref()
                        .and_then(|found| return found.live_holder.clone());
                });
                let known: Option<HolderIdentity> = match holder {
                    Some(found) => Some(found),
                    None if seen.is_none() || !same_locks => live_scans
                        .entry(held.index.clone())
                        .or_insert_with(|| return live_git_holder(held))
                        .clone(),
                    None => None,
                };
                self.waiting_seen.insert(
                    key.clone(),
                    WaitingSeen {
                        state: cheap.clone(),
                        live_holder: known.clone(),
                    },
                );
                self.waiting.insert(key.clone());
                self.last.insert(key.clone(), fingerprint);
                // Only a pause tries a standing lock,
                //  and only while no living Git is known to hold it:
                //  a holder that ended before the first look was never seen,
                //  and nothing else would ever try that lock again.
                if !pause || known.as_ref().is_some_and(holder_alive) {
                    waits_ahead.insert(branch);
                    continue;
                }
            }
            let settled: Settled = one(&context.git, held, Clearing::Proved);
            if !same {
                log(settled_words(held.seq, held, &settled).as_str());
            }
            // A control moves the branch here, between the try and the note of what was tried.
            service_fault::reach("held-after-a-settlement-answered");
            match &settled {
                Settled::Landed {
                    commit,
                }
                | Settled::LandedTheIndexWaits {
                    commit,
                }
                | Settled::AlreadyThere {
                    commit,
                } => {
                    if same {
                        log(settled_words(held.seq, held, &settled).as_str());
                    }
                    self.last.remove(&key);
                    self.waiting.remove(&key);
                    self.waiting_seen.remove(&key);
                    if promote_push_of(held, commit.as_str()) {
                        woke.push(held.git_dir.clone());
                    }
                }
                Settled::WaitsForLocks(_) => {
                    waits_ahead.insert(branch);
                    let now: WaitingState = waiting_state_now(held);
                    let live_holder: Option<HolderIdentity> = if now.pid_holder.is_none() {
                        live_scans
                            .entry(held.index.clone())
                            .or_insert_with(|| return live_git_holder(held))
                            .clone()
                    } else {
                        None
                    };
                    self.waiting_seen.insert(
                        key.clone(),
                        WaitingSeen {
                            state: now,
                            live_holder,
                        },
                    );
                    let now_fingerprint: Fingerprint = fingerprint_of(context, held);
                    self.last.insert(key.clone(), now_fingerprint);
                    self.waiting.insert(key);
                }
                Settled::Conflicts {
                    ..
                }
                | Settled::Cannot {
                    ..
                } => {
                    // The branch as it was before the try:
                    //  one that moved meanwhile was not tried yet.
                    //  The locks as they stand now,
                    //  because the try itself clears a dead one.
                    let tried: Fingerprint = Fingerprint {
                        branch: branch_before_the_try,
                        locks: fingerprint_of(context, held).locks,
                    };
                    self.last.insert(key.clone(), tried);
                    self.waiting.remove(&key);
                    self.waiting_seen.remove(&key);
                }
            }
        }
        for directory in woke {
            let _sent = work.send((directory, None));
        }
        self.last.retain(|key, _| return present.contains(key));
        self.waiting_seen
            .retain(|key, _| return present.contains(key));
        self.waiting.retain(|key| return present.contains(key));
        self.skip.clear();
        let has_held: bool = records.iter().any(|held| {
            return path_of(held.git_dir.as_path(), held.seq).exists();
        });
        let has_waiting: bool = self.waiting.iter().any(|key| return present.contains(key));
        if !has_waiting {
            self.fallback = HELD_LOCK_POLL_FIRST;
        }
        if !has_held {
            if *counted {
                busy.fetch_sub(1, Ordering::SeqCst);
                *counted = false;
            }
            return HeldWait {
                has_held: false,
                has_waiting: false,
                watch: None,
                fallback_pause: self.fallback,
            };
        }
        if has_waiting && !*counted {
            busy.fetch_add(1, Ordering::SeqCst);
            *counted = true;
        }
        if !has_waiting && *counted {
            busy.fetch_sub(1, Ordering::SeqCst);
            *counted = false;
        }
        return HeldWait {
            has_held: true,
            has_waiting,
            watch,
            fallback_pause: self.fallback,
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_settling_tests.rs"]
mod tests;

/// Shared fixtures for the controls of the settling stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_settling_support_tests.rs"]
mod support_tests;

/// Controls for the pause and busy count stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_pause_tests.rs"]
mod pause_tests;

/// Controls for a look while a reference lock stands stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_reference_lock_look_tests.rs"]
mod reference_lock_look_tests;

/// Controls for a long wait stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_long_wait_tests.rs"]
mod long_wait_tests;

/// Controls for several records sharing a live-Git scan stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_many_records_tests.rs"]
mod many_records_tests;

/// Controls for two settlements of one record at once stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_two_settlements_tests.rs"]
mod two_settlements_tests;
