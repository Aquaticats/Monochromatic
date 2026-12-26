//! What:
//!  The serving loop's held commit state,
//!  what it looks at,
//!  and how long it waits between looks.
//! Why:
//!  One value carries the service,
//!  its count of busy and its wait between looks,
//!  so the loop starts it once and looks again with one call after each batch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tasks = HeldTasks.start(context, instance, ownGitDir, work, busy, reports);
//! tasks.receive(receiver, wait); tasks.look();
//! ```

use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::RecoveryReport;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_queue_received_on_the_runtime::Received;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_lock_watch::{
    Arrival,
    wait_next,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_settling::HeldService;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_watch_and_push::HELD_LOCK_POLL_FIRST;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_watch_and_push::HeldWait;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};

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
                has_waiting: false,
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
            Arrival::TimedOut if self.wait.has_held && self.wait.has_waiting => {
                // The lock file may stand while the Git that holds it ends, and that changes no file to watch:
                //  the growing pause bounds how long a held commit waits for a look at its state again,
                //  watch or no watch.
                self.service.grow(self.wait.watch.is_some());
                self.service.pause_due();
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
    if held.has_held && held.has_waiting {
        return wait.min(held.fallback_pause);
    }
    return wait;
}

impl HeldService {
    /// What:
    ///  Marks the next look as one that follows a pause.
    /// Why:
    ///  Only a pause tries a waiting record whose branch and locks are unchanged,
    ///  for a Git that ended without touching its lock.
    ///
    /// In TS you'd write (pseudocode):
    ///
    pub(crate) fn pause_due(&mut self) {
        self.pause = true;
    }
}
