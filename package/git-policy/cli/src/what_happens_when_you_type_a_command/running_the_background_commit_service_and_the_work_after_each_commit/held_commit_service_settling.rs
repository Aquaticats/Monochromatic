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
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION;
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::list_intents;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::one;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::{
    Handled,
    RecoveryReport,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_queue_received_on_the_runtime::Received;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_lock_watch::{
    Arrival,
    HeldWatch,
    wait_next,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_watch_and_push::{
    Fingerprint,
    fingerprint_of,
    promote_push_of,
    watch_directories,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Held,
    list,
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
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};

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

/// The longest pause between looks at a held commit's lock where no watch can be set.
/// Why this number:
///  a file system that refuses inotify makes the service look by itself;
///  doubling to 2 s keeps a release seen within two seconds while a long-lived held commit costs
///  one look every two seconds and no more.
///  It was not measured on a file system that refuses inotify,
///  as none served this round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LOCK_POLL_LARGEST = 2000;
/// ```
pub(crate) const HELD_LOCK_POLL_LARGEST: Duration = Duration::from_secs(2);

/// What one look at the held commits found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldWait = { hasHeld: boolean; watch?: HeldWatch; fallbackPause: number };
/// ```
pub(crate) struct HeldWait {
    /// Whether a held record still stands after the look.
    pub(crate) has_held: bool,
    /// The watch to sleep on,
    /// nothing when no record stands or no watch could be set.
    pub(crate) watch: Option<HeldWatch>,
    /// The pause to wait before looking again where no watch could be set.
    pub(crate) fallback_pause: Duration,
}

/// The service's memory of the held commits it looked at.
pub(crate) struct HeldService {
    /// The branch value and locks each record was last tried at.
    last: HashMap<(PathBuf, u64), Fingerprint>,
    /// The pause between two looks where no watch can be set.
    fallback: Duration,
    /// The records whose last outcome was waiting for locks,
    /// tried again at every look because a lock a living Git holds can be freed without the file changing.
    waiting: HashSet<(PathBuf, u64)>,
    /// The batch numbers a start recovery just tried and left held,
    /// skipped on the first look so they are not tried and said twice.
    skip: HashSet<u64>,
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
            waiting: HashSet::new(),
            fallback: HELD_LOCK_POLL_FIRST,
            skip,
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
    pub(crate) fn grow(&mut self) {
        self.fallback = self.fallback.saturating_mul(2).min(HELD_LOCK_POLL_LARGEST);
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
        let records: Vec<Held> = self.records_of(context, instance, own_git_dir);
        let watch: Option<HeldWatch> = if records.is_empty() {
            None
        } else {
            HeldWatch::on(watch_directories(records.as_slice()).as_slice())
        };
        let mut woke: Vec<PathBuf> = Vec::new();
        let mut present: HashSet<(PathBuf, u64)> = HashSet::new();
        for held in &records {
            let key: (PathBuf, u64) = (held.git_dir.clone(), held.seq);
            present.insert(key.clone());
            let fingerprint: Fingerprint = fingerprint_of(context, held);
            let same: bool = self.last.get(&key) == Some(&fingerprint);
            if self.skip.contains(&held.seq) {
                self.last.insert(key.clone(), fingerprint);
                self.waiting.insert(key);
                continue;
            }
            if same && !self.waiting.contains(&key) {
                continue;
            }
            let settled: Settled = one(&context.git, held, Clearing::Proved);
            if !same {
                log(settled_words(held.seq, held, &settled).as_str());
            }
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
                    if promote_push_of(held, commit.as_str()) {
                        woke.push(held.git_dir.clone());
                    }
                }
                Settled::WaitsForLocks(_) => {
                    let now: Fingerprint = fingerprint_of(context, held);
                    self.last.insert(key.clone(), now);
                    self.waiting.insert(key);
                }
                Settled::Conflicts {
                    ..
                }
                | Settled::Cannot {
                    ..
                } => {
                    let now: Fingerprint = fingerprint_of(context, held);
                    self.last.insert(key.clone(), now);
                    self.waiting.remove(&key);
                }
            }
        }
        self.last.retain(|key, _| present.contains(key));
        self.waiting.retain(|key| present.contains(key));
        self.skip.clear();
        let has_held: bool = records.iter().any(|held| {
            return path_of(held.git_dir.as_path(), held.seq).exists();
        });
        if !has_held {
            self.fallback = HELD_LOCK_POLL_FIRST;
            if *counted {
                busy.fetch_sub(1, Ordering::SeqCst);
                *counted = false;
            }
            return HeldWait {
                has_held: false,
                watch: None,
                fallback_pause: self.fallback,
            };
        }
        if !*counted {
            busy.fetch_add(1, Ordering::SeqCst);
            *counted = true;
        }
        for directory in woke {
            let _sent = work.send((directory, None));
        }
        return HeldWait {
            has_held: true,
            watch,
            fallback_pause: self.fallback,
        };
    }

    /// What:
    ///  The held records of the worktree this service serves.
    /// Why:
    ///  A service named for a worktree reads its own Git directory;
    ///  a development run without one reads the worktrees its open journal batches name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.recordsOf(context, instance, ownGitDir)
    /// ```
    fn records_of(
        &self,
        context: &LandContext,
        instance: Option<&str>,
        own_git_dir: Option<&Path>,
    ) -> Vec<Held> {
        if let Some(git_dir) = own_git_dir {
            return list(git_dir).0;
        }
        let mut directories: Vec<PathBuf> = Vec::new();
        for (_, intent) in list_intents(context.journal.as_path(), OPEN_EXTENSION) {
            let Some(intent) = intent else {
                continue;
            };
            if let Some(named) = instance
                && crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
                    intent.git_dir.as_path(),
                ) != named
            {
                continue;
            }
            if !directories.contains(&intent.git_dir) {
                directories.push(intent.git_dir.clone());
            }
        }
        let mut records: Vec<Held> = Vec::new();
        for directory in directories {
            records.extend(list(directory.as_path()).0);
        }
        records.sort_by_key(|held| held.seq);
        return records;
    }
}

/// What:
///  The serving loop's held commit state and the places it looks and wakes.
/// Why:
///  One value carries the service,
///  its count of busy and its wait between looks,
///  so the loop starts it once and looks again with one call after each batch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tasks = HeldTasks.start(context, instance, ownGitDir, work, busy, reports);
/// tasks.receive(receiver, wait); tasks.look();
/// ```
pub(crate) struct HeldTasks<'a> {
    /// The landing context the settlement runs in.
    context: &'a LandContext,
    /// The instance this service answers to.
    instance: Option<&'a str>,
    /// The worktree's own Git directory.
    own_git_dir: Option<&'a Path>,
    /// The after-commit work channel.
    work: &'a UnboundedSender<Wake>,
    /// How many things keep the service from its idle exit.
    busy: &'a Arc<AtomicUsize>,
    /// The service's memory of the held commits it looked at.
    service: HeldService,
    /// Whether this value counted itself busy.
    counted: bool,
    /// What the last look found.
    wait: HeldWait,
}

impl<'a> HeldTasks<'a> {
    /// What:
    ///  Starts the held commit state and looks once.
    /// Why:
    ///  A held record an earlier service left is settled at this service's start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// HeldTasks.start(context, instance, ownGitDir, work, busy, reports)
    /// ```
    pub(crate) fn start(
        context: &'a LandContext,
        instance: Option<&'a str>,
        own_git_dir: Option<&'a Path>,
        work: &'a UnboundedSender<Wake>,
        busy: &'a Arc<AtomicUsize>,
        reports: &[RecoveryReport],
    ) -> Self {
        let mut tasks: Self = Self {
            context,
            instance,
            own_git_dir,
            work,
            busy,
            service: HeldService::at_start(reports),
            counted: false,
            wait: HeldWait {
                has_held: false,
                watch: None,
                fallback_pause: HELD_LOCK_POLL_FIRST,
            },
        };
        tasks.look();
        return tasks;
    }

    /// What:
    ///  Looks at the held commits again and updates the wait.
    /// Why:
    ///  The loop calls this after each batch and after an activity item.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tasks.look()
    /// ```
    pub(crate) fn look(&mut self) {
        self.wait = self.service.look(
            self.context,
            self.instance,
            self.own_git_dir,
            self.work,
            self.busy,
            &mut self.counted,
        );
    }

    /// What:
    ///  Waits for the next queued item or the change of a held commit's lock or branch,
    ///  entered from the serving loop's thread.
    /// Why:
    ///  A change and a fallback look come back as an activity item,
    ///  so the loop takes the same path it takes for any queued job and then looks at the held commits again;
    ///  a timeout with nothing held ends as the service's idle bound always did.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tasks.receive(receiver, wait)
    /// ```
    pub(crate) fn receive(
        &mut self,
        receiver: &mut UnboundedReceiver<Job>,
        wait: Duration,
    ) -> Received<Job> {
        let bound: Duration = effective_wait(wait, &self.wait);
        return match wait_next(receiver, Some(bound), self.wait.watch.as_ref()) {
            Arrival::Job(job) => Received::Item(job),
            Arrival::Changed => Received::Item(Job::Activity),
            Arrival::TimedOut if self.wait.has_held => {
                // The lock file may stand while the Git that holds it ends, and that changes no file to watch:
                //  the growing pause bounds how long a held commit waits for a look at its state again,
                //  watch or no watch.
                self.service.grow();
                self.wait.fallback_pause = self.service.fallback;
                Received::Item(Job::Activity)
            }
            Arrival::TimedOut => Received::Timeout,
            Arrival::Closed => Received::Closed,
        };
    }
}

/// What:
///  The wait bound with the growing pause of a file system without a watch.
/// Why:
///  With a watch the bound is the service's own;
///  without one the fallback pause is the smaller bound that makes it look again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// effectiveWait(wait, held) // watch ? wait : min(wait, fallback)
/// ```
fn effective_wait(
    wait: Duration,
    held: &HeldWait,
) -> Duration {
    if held.has_held {
        return wait.min(held.fallback_pause);
    }
    return wait;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_settling_tests.rs"]
mod tests;

/// Controls for two settlements of one record at once stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_service_two_settlements_tests.rs"]
mod two_settlements_tests;
