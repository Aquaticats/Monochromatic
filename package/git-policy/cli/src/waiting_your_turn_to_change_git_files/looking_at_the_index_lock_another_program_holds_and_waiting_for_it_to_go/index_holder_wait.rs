//! What:
//!  The wait of a command that is about to change the checkout for any program's hold on Git's `index.lock`:
//! the commit service's,
//! a foreign `git`'s,
//! or a lock nothing proves held.
//! Event-driven,
//! with a notice that names what is waited for
//!  and the holder,
//! and over as soon as the lock is gone.
//! A holder proven alive and an owner that cannot be proven alive are
//!  both waited for until `MERGE_LOCK_CEILING` (one minute,
//! `wait_ceilings.rs`),
//! which is where the wait names the blocker and ends and the merge is saved on a side ref for a later command to
//!  finish (`SPEC.md`,
//! "Merges and commits never fail");
//!  the line for the second says what is known and how to remove the lock if no program uses the repository.
//! A PID file naming a process that is gone ends the wait at once with a diagnostic.
//! Why:
//!  Native Git never waits for `index.lock`:
//! a merge that finds it held dies (`Unable to create ... index.lock` or,
//! from the stash that every merge commit takes first,
//! `could not write index` and `stash failed`).
//! Other sessions commit into a shared checkout all the time,
//! so a held lock is ordinary and passes by itself.
//! This wait is the sibling of the wait for the commit service's own hold (`service_index_wait.rs`),
//! which returns at once for a foreign holder because a plain forwarded writer keeps the behavior of native Git;
//! a merge is held to the owner's rule that merges never fail
//!  (`SPEC.md`,
//! "Merges and commits never fail").
//! The wait blocks on an inotify watch set before the first look,
//! so a release between the look and the wait is not missed;
//! where no watch can be set it looks again after a short pause.
//!  It never removes a lock.
//!  A merge that has nothing of itself in the checkout does not wait at all:
//! one look at the lock decides whether a gone process left it,
//! and the command goes on either way (`look_at_the_index_lock_once`).
//!  A merge about to apply waits for no holder at all:
//! one look names the dead owner whose lock it clears and the holder it leaves to the next command
//!  (`look_at_the_index_before_a_merge`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await waitForIndexRelease({ realIndex, command: 'merge', cadence, stderr });
//! ```

/// How long a wait without a watch sleeps between looks.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::POLL_PAUSE;
/// The place of the lock and the watch on its directory.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::Watch;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
/// The sentences a wait reports the evidence in,
/// and the two ends a line names.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::index_lock_evidence_words::{
    DEAD_OWNER_LOCK_LEFT,
    THE_ENDING_SAYS_IT,
    WaitEnd,
    blocker_words,
    ceiling_line,
    dead_owner_diagnostic,
    proven_holder_line,
    proven_holder_progress_line,
    unproven_wait_line,
};
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::CLEARS_A_DEAD_OWNERS_LOCK;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::Proof;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::gather_here;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::look_at;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::write_then_flush;
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::{
    Cadence,
    Ticker,
};
/// The longest a wait lasts.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
/// Writing the notices.
use std::io::Write;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// Time spans and the monotonic clock.
use std::time::{
    Duration,
    Instant,
};

/// The notice:
/// what the step waiting has and has not written,
/// what it waits for,
/// why it is safe to wait,
/// then the holder,
/// and how long the wait lasts before the ending the wait's own caller states happens.
///  The opening is the caller's:
///  a merge that has not applied has changed nothing yet,
///  and a step of a settle says only what it wrote itself,
///  because a clear before it may have written the branch's content over the person's bytes.
fn notice(
    opening: &str,
    real_index: &Path,
    waited: Duration,
    ceiling: Duration,
    proof: &Proof,
    first: bool,
    ending: &str,
) -> String {
    let end: WaitEnd<'_> = WaitEnd {
        within: ceiling,
        ending,
    };
    let tail: String = match proof {
        Proof::Alive(evidence, pid, by_descriptor, holder_command) => {
            let line: String = if first {
                proven_holder_line(
                    *pid,
                    *by_descriptor,
                    holder_command.as_deref(),
                    evidence.lock_path.as_path(),
                    end,
                )
            } else {
                proven_holder_progress_line(
                    *pid,
                    *by_descriptor,
                    holder_command.as_deref(),
                    evidence.lock_path.as_path(),
                    waited.as_secs(),
                    end,
                )
            };
            line
        }
        Proof::Nothing(found) => {
            unproven_wait_line(lock_path_of(real_index).as_path(), found.as_ref(), end)
        }
        Proof::Dead(_) => unproven_wait_line(lock_path_of(real_index).as_path(), None, end),
    };
    return format!(
        "monochromatic-git-policy-cli: {opening} and waits for the index lock of this repository; {}",
        tail.strip_prefix("monochromatic-git-policy-cli: ")
            .unwrap_or(tail.as_str())
    );
}

/// What:
///  Wait while any program holds `index.lock` of `real_index`,
/// telling `out` what is waited for.
/// Why:
///   Returns after one metadata read when nothing holds the lock.
/// The first line comes at once for a holder that is already
///  known when the wait begins and then every notice interval,
/// so a queued command can be told from a hung one.
/// A holder proven alive and an owner nothing proves alive are waited for until `MERGE_LOCK_CEILING`,
/// not forever,
/// because the person's own `git commit` with its editor open holds the lock with no proof;
/// a dead owner ends the wait at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForIndexRelease(realIndex, 'merge', cadence, stderr)
/// ```
pub fn wait_for_index_release(
    real_index: &Path,
    command: &str,
    cadence: Cadence,
    out: &mut dyn Write,
) -> IndexWait {
    return wait_for_index_release_within(real_index, command, merge_lock_ceiling(), cadence, out);
}

/// The switch a control sets to shorten the wait for a held index lock,
/// in whole milliseconds.
/// Why:
///  A control of a lock that never goes has to reach the ceiling,
///  and waiting the shipping minute for every such control would add a minute to every test run;
///  production reads `MERGE_LOCK_CEILING`.
#[cfg(feature = "test-only-switches")]
const MERGE_LOCK_CEILING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_MERGE_LOCK_CEILING_MS";

/// The ceiling a wait for a held index lock runs on:
/// the value a control states,
/// or `MERGE_LOCK_CEILING`.
/// Why:
///  A control of a lock that never goes reaches the ceiling in a moment instead of a minute,
///  and production reads the constant whose measurement and reason are `longest_waits.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ceiling = () => shortened(MERGE_LOCK_CEILING_VARIABLE) ?? MERGE_LOCK_CEILING;
/// ```
pub(crate) fn merge_lock_ceiling() -> Duration {
    // A release build reads no switch and keeps the shipping ceiling.
    #[cfg(feature = "test-only-switches")]
    if let Some(text) = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(MERGE_LOCK_CEILING_VARIABLE)
        && let Ok(milliseconds) = text.parse::<u64>()
        && milliseconds > 0
    {
        return Duration::from_millis(milliseconds);
    }
    return MERGE_LOCK_CEILING;
}

/// `wait_for_index_release` that gives up after `ceiling`.
pub fn wait_for_index_release_within(
    real_index: &Path,
    command: &str,
    ceiling: Duration,
    cadence: Cadence,
    out: &mut dyn Write,
) -> IndexWait {
    return wait_with_watches(real_index, command, ceiling, cadence, out, &Watch::on);
}

/// The sentence a recovery's wait for a held index ends on.
/// Why:
///   The wait cannot know which ending the next command reaches:
/// that depends on the branch and the checkout,
/// which the settle reads after the wait,
///  and the command that waited says it itself:
///  a merge with nothing of itself in the checkout is saved and finished,
///  and one whose branch moved is put back and run again.
///  A wait that promised a finish was false whenever the branch had moved
/// (the review of `ce51914d2a`,
/// its second finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unfinished = 'the interrupted merge stays unfinished';
/// ```
const RECOVERY_UNFINISHED: &str = "the interrupted merge stays unfinished";

/// What:
///  The sentence that says what becomes of the command when a recovery's wait for a held index reaches its bound.
/// Why:
///  A recovery of an interrupted merge writes nothing when the index stays held,
///  and a later command settles the record instead,
/// unlike the merge that waits for the lock before its own apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const consequence = 'the interrupted merge stays unfinished';
/// ```
pub const RECOVERY_CONSEQUENCE: &str = RECOVERY_UNFINISHED;

/// The sentence the recovery's notices before that ceiling end on:
/// the same outcome,
/// said without the stop the ceiling line alone announces.
const RECOVERY_NOTICE_ENDING: &str = RECOVERY_UNFINISHED;

/// What:
///  Wait while any program holds `index.lock` of `real_index`,
/// before a recovery writes the index to finish an interrupted merge.
/// Why:
///  `git update-index` takes the lock and dies when another program holds it,
/// so without this wait one held lock made every command in the worktree exit 2,
/// again and again
///  (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 2).
/// The bound and the notices are the merge's,
/// and only the outcome differs:
///  recovery writes nothing when the wait ends,
/// and leaves the record for the next command.
///  A lock a gone process left is cleared by recovery on the same proof the merge's own path acts on,
/// so the line ends on the same promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForIndexReleaseWhileFinishingAMerge(realIndex, stderr)
/// ```
pub fn wait_for_index_release_while_finishing_a_merge<W: Write + ?Sized>(
    real_index: &Path,
    out: &mut W,
) -> IndexWait {
    return wait_with_watches_and_consequence(
        real_index,
        // The clear may already have written the branch's content over the person's bytes, so this notice says what the
        //  step itself wrote and never that the merge changed nothing.
        "the merge being settled has written nothing more",
        RECOVERY_CONSEQUENCE,
        // The ending says the lock is cleared when nothing else holds it, and every caller of this wait does clear one, so
        //  the dead owner's line must not first say the merge stays unfinished.
        THE_ENDING_SAYS_IT,
        RECOVERY_NOTICE_ENDING,
        CLEARS_A_DEAD_OWNERS_LOCK,
        recovery_ceiling(),
        Cadence::from_environment(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
        ),
        out,
        &Watch::on,
    );
}

/// What:
///  The ceiling the recovery's wait for the index lock ends at.
/// Why:
///  A control about a holder that keeps the lock has to reach the ceiling,
/// and waiting the shipping minute for every such control would add a minute to every test run;
/// production reads `MERGE_LOCK_CEILING`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recoveryCeiling = () => SHORTENED?.get() ?? MERGE_LOCK_CEILING;
/// ```
fn recovery_ceiling() -> Duration {
    #[cfg(test)]
    if let Some(shortened) = RECOVERY_LOCK_CEILING_FOR_THIS_THREAD.with(std::cell::Cell::get) {
        return shortened;
    }
    return merge_lock_ceiling();
}

#[cfg(test)]
thread_local! {
    /// A shortened ceiling for the recovery's wait for the index lock,
    /// so a control reaches it in a moment.
    pub(crate) static RECOVERY_LOCK_CEILING_FOR_THIS_THREAD: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
}

/// `wait_for_index_release` with the function that sets a watch on the lock's directory,
/// so a control can hand it none.
fn wait_with_watches(
    real_index: &Path,
    command: &str,
    ceiling: Duration,
    cadence: Cadence,
    out: &mut dyn Write,
    set_watch: &dyn Fn(&Path) -> Option<Watch>,
) -> IndexWait {
    let consequence: String = format!("git {command} stops waiting and reports what Git says");
    let notice_ending: String = format!("git {command} meets Git's own refusal");
    let opening: String = format!("git {command} has changed nothing yet");
    return wait_with_watches_and_consequence(
        real_index,
        opening.as_str(),
        consequence.as_str(),
        consequence.as_str(),
        notice_ending.as_str(),
        DEAD_OWNER_LOCK_LEFT,
        ceiling,
        cadence,
        out,
        set_watch,
    );
}

/// `wait_with_watches` with the sentence the ceiling line ends on given,
/// so a recovery of an interrupted merge can say what it does instead of reporting what Git says.
fn wait_with_watches_and_consequence<W: Write + ?Sized>(
    real_index: &Path,
    opening: &str,
    consequence: &str,
    dead_consequence: &str,
    notice_ending: &str,
    dead_ending: &str,
    ceiling: Duration,
    cadence: Cadence,
    out: &mut W,
    set_watch: &dyn Fn(&Path) -> Option<Watch>,
) -> IndexWait {
    let lock = lock_path_of(real_index);
    // The watch comes before the first look: a release between the look and the wait is then seen as an event.
    let mut watch: Option<Watch> = lock.parent().and_then(set_watch);
    let lock_name: std::ffi::OsString = lock
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_default();
    let began: Instant = Instant::now();
    let mut ticker: Ticker = Ticker::announced_at_start(cadence);
    let mut held: bool = false;
    let mut announced: bool = false;
    let mut proof: Proof = Proof::Nothing(None);
    loop {
        if std::fs::symlink_metadata(&lock).is_err() {
            return if held {
                IndexWait::Released(began.elapsed())
            } else {
                IndexWait::NotHeld
            };
        }
        held = true;
        let elapsed: Duration = began.elapsed();
        // The evidence is read when the first line is due and when a repeat is due, so a scan of the open descriptors is not made
        //  for every wake of the watch.
        let due: bool = !announced || ticker.due(elapsed);
        if due || elapsed >= ceiling {
            proof = look_at(real_index, &gather_here);
        }
        if let Proof::Dead(pid) = &proof {
            let _noted = write_then_flush(
                out,
                dead_owner_diagnostic(lock.as_path(), *pid, dead_consequence, dead_ending)
                    .as_bytes(),
            );
            return IndexWait::OwnerGone(elapsed);
        }
        if due {
            // A closed terminal is not a reason to stop the command the person asked for.
            let _noted = write_then_flush(
                out,
                notice(
                    opening,
                    real_index,
                    elapsed,
                    ceiling,
                    &proof,
                    !announced,
                    notice_ending,
                )
                .as_bytes(),
            );
            announced = true;
        }
        // The owner, 2026-11-03: "nothing should ever wait forever or indefinitely". At the ceiling the wait names the blocker and ends;
        //  the command that waited then decides, and a merge saves itself instead of failing (`MERGE_CONSEQUENCE`).
        if elapsed >= ceiling {
            let blocker: String = match &proof {
                Proof::Alive(evidence, ..) => blocker_words(evidence),
                Proof::Nothing(Some(evidence)) => blocker_words(evidence),
                Proof::Nothing(None) | Proof::Dead(_) => {
                    String::from("an owner whose evidence could not be read")
                }
            };
            let line: String = ceiling_line(
                lock.as_path(),
                blocker.as_str(),
                elapsed.as_secs(),
                consequence,
            );
            let _noted = write_then_flush(out, line.as_bytes());
            return IndexWait::GaveUp(elapsed);
        }
        let pause: Duration = ticker
            .next_in(elapsed)
            .min(ceiling.saturating_sub(elapsed))
            .max(Duration::from_millis(1));
        match watch.as_ref() {
            Some(active) => {
                if !active.wait(pause, lock_name.as_os_str()) {
                    // The watch ended with its directory: the ended watch is dropped first, because a new one may need the
                    //  descriptor and the quota it holds, then the lock is looked at again with a new watch set.
                    drop(watch.take());
                    watch = lock.parent().and_then(set_watch);
                }
            }
            None => std::thread::sleep(pause.min(POLL_PAUSE)),
        }
    }
}

/// `wait_for_index_release` with the notice cadence this process runs under,
/// on standard error.
pub fn wait_for_index_release_here(
    real_index: &Path,
    command: &str,
) -> IndexWait {
    return wait_for_index_release(
        real_index,
        command,
        Cadence::from_environment(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
        ),
        &mut std::io::stderr(),
    );
}

/// The wait is controlled in the test module.
#[cfg(test)]
#[path = "index_holder_wait_tests.rs"]
mod tests;
