//! What:
//!  What the handler writes into a progress file:
//!  the first stage and the heartbeat that starts with it,
//!  one stage word per stage the act reaches,
//!  the last word when the act ends,
//!  and the staging sibling every publish renames over the file.
//! Why:
//!  A timer thread advances the counter once per heartbeat period so a long preflight,
//!  wait or unmount does not read as a dead handler,
//!  the act also advances it at each stage so the wrapper's give-up window
//!  compares whole periods of a counter a stage may move sooner,
//!  and every write is a staging sibling renamed over the file,
//!  so a reader sees one whole file
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The act's liveness",
//!  L21).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const writing = file.begin();                  // first stage + a moving counter
//! writing.stage(Stage.Signals);                  // one word per stage
//! writing.finish();                              // the heartbeat joined, then the last word
//! ```
//! The last word is published after the heartbeat is joined,
//! so no write it had already begun can land after that word,
//! and the counter the word carries is taken after the join,
//! so the count a reader sees never goes back (issue 6850).

use super::removal_progress_file::{
    FIRST_STAGE,
    ProgressFile,
    ProgressRefusal,
};
// What: the hold a control plants between one publish's staged write and its rename, which a test build only has.
// Why:  the meeting of it below names the value it takes, and a release build imports nothing here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type PublishHeld } from './removalProgressFile.js';   // a test build only
// ```
#[cfg(test)]
use super::removal_progress_file::APublishAControlHolds;
use super::the_progress_file_lines::progress_text;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::descriptor_calls::{
    create_at,
    remove_entry_at,
    rename_at,
    sync_directory,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::{
    PROGRESS_FILE_SUFFIX,
    Stage,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::RECEIPT_MODE;
use std::io::Write;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::time::Duration;

/// Distinguishes the staging names of two publishes one process makes,
/// so no publish ever shares another's sibling.
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///  Plant one hold on a slot a publish or the act's end reads,
///  stepping over a lock a panicking control poisoned.
/// Why:
///  A control's panic must not turn into a publish that waits forever,
///  and a poisoned lock still holds the value it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plantTheHold(slot: { value: PublishHeld | undefined }, hold: PublishHeld): void {
///   slot.value = hold;   // the slot a control poisoned is still the one slot
/// }
/// ```
#[cfg(test)]
fn plant_the_hold(
    slot: &std::sync::Mutex<Option<APublishAControlHolds>>,
    hold: APublishAControlHolds,
) {
    return match slot.lock() {
        Ok(mut planted) => *planted = Some(hold),
        Err(poisoned) => *poisoned.into_inner() = Some(hold),
    };
}

/// What:
///  Take the one hold a control planted on a slot,
///  or nothing when the slot holds none.
/// Why:
///  One publish or one act's end meets one hold,
///  and the moment after it reads a slot the meeting emptied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheHold(slot: { value: PublishHeld | undefined }): PublishHeld | undefined {
///   const taken = slot.value; slot.value = undefined; return taken;   // one meeting, then nothing
/// }
/// ```
#[cfg(test)]
fn take_the_hold(
    slot: &std::sync::Mutex<Option<APublishAControlHolds>>
) -> Option<APublishAControlHolds> {
    return match slot.lock() {
        Ok(mut planted) => planted.take(),
        Err(poisoned) => poisoned.into_inner().take(),
    };
}

/// What:
///  Say to the control that the held moment is here,
///  then wait for the one byte that lets it go,
///  at most for the hold's own span.
/// Why:
///  The control runs its other side only after it has seen this,
///  so the crossing is the control's to make,
///  and never a race it hopes to win,
///  and a control that has gone lets the held moment go on by itself,
///  because nothing here may wait forever.
/// Gotcha:
///  The span is read in whole milliseconds,
///  and a hold whose span is longer than an `int`,
///  waits the longest `poll` takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilTheControlLetsThisGo(hold: PublishHeld): void {
///   write(hold.said, oneByte); const ready = poll(hold.release, hold.span);
///   if (ready) read(hold.release, oneByte);
/// }
/// ```
#[cfg(test)]
fn wait_until_the_control_lets_this_go(hold: APublishAControlHolds) {
    // What: one byte written into the control's `said` pipe, which tells it this moment is here.
    // Why:  the control runs its other side only after it has seen this, so the crossing is the control's to make.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // write(hold.said, new Uint8Array([1]));
    // ```
    let one: [u8; 1] = [1];
    // SAFETY: `one` is one byte this call reads, and `hold.said` is a descriptor the control's pipe keeps open.
    let _said: isize = unsafe { libc::write(hold.said, one.as_ptr().cast(), one.len()) };
    // What: one entry `poll` watches for a byte the control writes into the `release` pipe.
    // Why:  the wait must end when the control lets go and must also end when it never does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = { fd: hold.release, events: POLLIN, revents: 0 };
    // ```
    let mut watched: libc::pollfd = libc::pollfd {
        fd: hold.release,
        events: libc::POLLIN,
        revents: 0,
    };
    // What: the hold's span as the whole milliseconds `poll` takes as its own bound.
    // Why:  a bound is what keeps a control that died before it let go from stopping the heartbeat for good.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const milliseconds = Math.min(Math.trunc(hold.span), INT_MAX);
    // ```
    let milliseconds: libc::c_int =
        libc::c_int::try_from(hold.span.as_millis()).unwrap_or(libc::c_int::MAX);
    // SAFETY: `watched` is one live entry naming a descriptor the control keeps open for the hold's whole life.
    let ready: libc::c_int = unsafe { libc::poll(&raw mut watched, 1, milliseconds) };
    if ready > 0 {
        // What: the one byte the control wrote, which this call reads out of the pipe so it is spent.
        // Why:  the pipe holds one meeting's byte, and a later hold on it must wait for its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = new Uint8Array(1); read(hold.release, byte);
        // ```
        let mut byte: [u8; 1] = [0];
        // SAFETY: `byte` is one byte this call writes, and `hold.release` is the descriptor `poll` just reported.
        let _let_go: isize =
            unsafe { libc::read(hold.release, byte.as_mut_ptr().cast(), byte.len()) };
    }
    return;
}

/// What:
///  `impl ProgressFile` holds the writer's own calls:
///  the staging name one publish takes,
///  the first publish with the heartbeat it starts,
///  the staged write renamed over the file,
///  and the seam a control plants between that write and its rename.
/// Why:
///  Every one of them belongs to a publish rather than to the file's shape,
///  which `removal_progress_file.rs` owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ProgressFile.prototype.publish = function () { /* stage, hold, rename */ };
/// ```
impl ProgressFile {
    /// The sibling one publish is staged under before its rename.
    /// Why:
    ///  The name carries this process's number and a counter of this process's own attempts,
    ///  so two publishes never share a staging name.
    pub(crate) fn staging_name(&self) -> String {
        let attempt: u64 = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
        return format!(
            "{}{PROGRESS_FILE_SUFFIX}.staging.{}.{attempt}",
            self.dataset.file_name(),
            std::process::id()
        );
    }

    /// What:
    ///  Publish the file's first stage and start its heartbeat.
    /// Why:
    ///  The wrapper's first read must find a counter,
    ///  and the act's own first stage must be there before it reads anything,
    ///  so one call writes both and hands back the value that keeps the counter moving,
    ///  which stops when it is dropped.
    ///
    /// # Errors
    /// The folder is not the designed root-owned `0755` one,
    /// or the staging write and its rename answered an error.
    pub fn begin(&self) -> Result<ProgressWriting, ProgressRefusal> {
        let counter: Arc<AtomicU64> = Arc::new(AtomicU64::new(1));
        let folder: std::fs::File = self.open_the_folder()?;
        self.publish(&folder, FIRST_STAGE, 1)?;
        let (stop, listening) = std::sync::mpsc::channel::<()>();
        let thread_folder: std::fs::File = match folder.try_clone() {
            Ok(thread_folder) => thread_folder,
            Err(error) => {
                return Err(ProgressRefusal {
                    calling: "folder",
                    errno: error.raw_os_error(),
                    said: String::from(
                        "the results folder's descriptor could not be shared with its heartbeat",
                    ),
                });
            }
        };
        let period: Duration = self.heartbeat;
        let shared: Arc<AtomicU64> = Arc::clone(&counter);
        let held: ProgressFile = self.clone();
        let heartbeat =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::spawn_named("forced-removal-progress", move || {
                // The thread ends when its channel is closed or when the act sends its stop, and each period it publishes
                // the next counter with the stage the act last set, which it reads from the shared word.
                while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
                    listening.recv_timeout(period)
                {
                    // What: the seam a control plants over this heartbeat's next number; a build without tests carries
                    //       no hold and meets nothing here.
                    // Why:  the crossing issue 6864 names is a heartbeat publish that takes its number after the act's
                    //       end took the last word's, and a control can only make that happen on purpose if it can stop
                    //       the heartbeat before the number rather than in the middle of the publish.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // meetTheHoldBeforeTheHeartbeatsNumber();   // a test build only; nothing in a release build
                    // ```
                    #[cfg(test)]
                    held.meet_the_hold_before_the_heartbeats_number();
                    let next: u64 = shared.fetch_add(1, Ordering::SeqCst) + 1;
                    let stage: Stage = Stage::of_order(
                        u8::try_from(held.stage_word.load(Ordering::SeqCst)).unwrap_or(0),
                    );
                    let _published: Result<(), ProgressRefusal> =
                        held.publish(&thread_folder, stage, next);
                }
            });
        let heartbeat_thread = match heartbeat {
            Ok(started) => started,
            Err(error) => {
                return Err(ProgressRefusal {
                    calling: "thread",
                    errno: error.raw_os_error(),
                    said: monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::refused_thread_sentence(
                        "advance the forced removal's progress file",
                        &error,
                    ),
                });
            }
        };
        return Ok(ProgressWriting {
            file: self.clone(),
            counter,
            stop,
            heartbeat: heartbeat_thread,
            stage_word: self.stage_word.clone(),
        });
    }

    /// What:
    ///  Hold this file's next publish until a control lets it go,
    ///  and have that publish say so first.
    /// Why:
    ///  A hold can be planted after the heartbeat's thread started,
    ///  and that thread must still meet it,
    ///  so the value lives in the copy of the file the thread holds,
    ///  and one publish meets the hold,
    ///  which is the heartbeat's,
    ///  because the act publishes nothing between its last stage and its end.
    /// Gotcha:
    ///  The hold closes neither descriptor,
    ///  because the control made both pipes and keeps them alive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// file.holdTheNextPublish({ said, release, span });
    /// ```
    #[cfg(test)]
    pub(super) fn hold_the_next_publish(
        &self,
        hold: APublishAControlHolds,
    ) {
        // What: the hold stored on the file whose next publish it stops.
        // Why:  one publish meets it, and the file is what the heartbeat's own copy reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plantTheHold(file.hold, planted);
        // ```
        plant_the_hold(self.hold.as_ref(), hold);
    }

    /// What:
    ///  Hold the heartbeat's next number until a control lets it go,
    ///  and have the heartbeat say so first.
    /// Why:
    ///  The crossing issue 6864 names is a heartbeat publish that takes its
    ///  number after the act's end took the last word's,
    ///  and a control can only make it on purpose if it can stop the heartbeat
    ///  before that number rather than in the middle of the publish.
    /// Gotcha:
    ///  The hold sits on the file value and not on the writing value,
    ///  because the heartbeat's thread holds a copy of the file,
    ///  so a hold planted after that thread started still reaches it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// file.holdTheHeartbeatsNextNumber({ said, release, span });
    /// ```
    #[cfg(test)]
    pub(super) fn hold_the_heartbeats_next_number(
        &self,
        hold: APublishAControlHolds,
    ) {
        // What: the hold stored on the file whose heartbeat it stops, in the slot the heartbeat's own copy reads.
        // Why:  the heartbeat takes its number in a thread that holds a copy of this file, so the slot travels with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plantTheHold(file.holdBeforeTheHeartbeatsNumber, planted);
        // ```
        plant_the_hold(self.hold_before_the_heartbeats_number.as_ref(), hold);
    }

    /// What:
    ///  Hold the act's end just before it joins the heartbeat.
    /// Why:
    ///  A control reads the file's counter while the end is stopped there,
    ///  then lets one heartbeat publish run,
    ///  and the number the last word carries afterwards answers a question,
    ///  whether it was taken above that publish or below it,
    ///  which is the question issue 6864 asks.
    /// Gotcha:
    ///  As the code stands the number is taken after the join,
    ///  so it sits above every number a heartbeat ever takes,
    ///  and the seam holds the line that keeps it there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// file.holdTheEndBeforeItJoins({ said, release, span });
    /// ```
    #[cfg(test)]
    pub(super) fn hold_the_end_before_it_joins(
        &self,
        hold: APublishAControlHolds,
    ) {
        // What: the hold stored on the file the act's end reads before its join.
        // Why:  the end publishes nothing between that moment and its last word, so one hold is met by one end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plantTheHold(file.holdBeforeTheEndsJoin, planted);
        // ```
        plant_the_hold(self.hold_before_the_ends_join.as_ref(), hold);
    }

    /// What:
    ///  Stop the heartbeat before it takes its next number,
    ///  after saying to the control that it is there.
    /// Why:
    ///  Issue 6864's crossing needs a number of the heartbeat's,
    ///  taken after the act's end took the last word's,
    ///  so this seam stands above the number,
    ///  where issue 6850's stands inside the publish below it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const held = takeTheHold(file.holdBeforeTheHeartbeatsNumber);
    /// if (held !== undefined) waitUntilTheControlLetsThisGo(held);
    /// ```
    #[cfg(test)]
    fn meet_the_hold_before_the_heartbeats_number(&self) {
        // What: the hold this heartbeat was given, taken out so one period meets it and the next one runs on.
        // Why:  a hold that stayed would stop every later publish, and the control waits for exactly one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = takeTheHold(file.holdBeforeTheHeartbeatsNumber);
        // ```
        let taken: Option<APublishAControlHolds> =
            take_the_hold(self.hold_before_the_heartbeats_number.as_ref());
        // What: nothing planted, so this period is one the control did not hold.
        // Why:  every period of a release build goes on at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (taken === undefined) return;
        // ```
        let Some(hold) = taken else {
            return;
        };
        wait_until_the_control_lets_this_go(hold);
    }

    /// What:
    ///  Stop the act's end before it joins the heartbeat,
    ///  after saying to the control that it is there.
    /// Why:
    ///  A control reads the file while the end waits here,
    ///  which shows the numbers a heartbeat publish is about to take,
    ///  and nothing else of the end runs until it is let go.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const held = takeTheHold(file.holdBeforeTheEndsJoin);
    /// if (held !== undefined) waitUntilTheControlLetsThisGo(held);
    /// ```
    #[cfg(test)]
    fn meet_the_hold_before_the_end_joins(&self) {
        // What: the hold this act's end was given, taken out so one end meets it and no publish ever does.
        // Why:  the end meets it once, and the value after it is one the control planted for another moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = takeTheHold(file.holdBeforeTheEndsJoin);
        // ```
        let taken: Option<APublishAControlHolds> =
            take_the_hold(self.hold_before_the_ends_join.as_ref());
        // What: nothing planted, so this end is one the control did not hold.
        // Why:  every end of a release build goes on at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (taken === undefined) return;
        // ```
        let Some(hold) = taken else {
            return;
        };
        wait_until_the_control_lets_this_go(hold);
    }

    /// What:
    ///  Stop this publish before its rename for a control's hold,
    ///  after saying to that control that it is under way.
    /// Why:
    ///  The crossing issue 6850 names is one publish landing after the last word,
    ///  which the heartbeat had already begun,
    ///  and a control can only make it on purpose,
    ///  if a publish can be stopped in this one place.
    /// Gotcha:
    ///  The last word is never held,
    ///  because the hold stands for a stage the act has already passed,
    ///  and holding the act's own end would deadlock the act.
    ///  The wait is bounded by the hold's span,
    ///  so a control that has gone lets the publish go on,
    ///  rather than stopping the heartbeat for good.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const held = takeHold(); if (held === undefined || stage === 'done') return;
    /// writeOneByte(held.said); waitForOneByte(held.release, held.span);
    /// ```
    #[cfg(test)]
    fn meet_the_hold_a_control_planted(
        &self,
        stage: Stage,
    ) {
        // What: nothing is done to the act's own last word, which no hold may stop.
        // Why:  holding the act's end would deadlock the act,
        //       so the hold is left planted for a later publish of an earlier stage,
        //       and the last word goes straight on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stage === Stage.Done) return;
        // ```
        if stage == Stage::Done {
            return;
        }
        // What: the hold this file was given, taken out so one publish meets it and the next one runs on.
        // Why:  a hold that stayed would stop every later publish of this file, and the control waits for exactly one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = takeTheHold(file.hold);
        // ```
        let taken: Option<APublishAControlHolds> = take_the_hold(self.hold.as_ref());
        // What: nothing planted, so this publish is one the control did not hold.
        // Why:  every publish of a release build, and every publish of a control that planted nothing, goes on at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (taken === undefined) return;
        // ```
        let Some(hold) = taken else {
            return;
        };
        wait_until_the_control_lets_this_go(hold);
    }

    /// What:
    ///  Write one staged progress file and rename it under its final name.
    /// Why:
    ///  The fallible sequence is one named method,
    ///  and its errors travel to the caller without a closure.
    ///
    /// # Errors
    /// Any staging create,
    /// mode,
    /// write,
    /// sync,
    /// rename or directory sync the folder answers.
    fn write_the_staged_progress(
        &self,
        folder: &std::fs::File,
        _stage: Stage,
        staging: &str,
        name: &str,
        text: &str,
    ) -> Result<(), ProgressRefusal> {
        let mut file: std::fs::File = Self::a_checked_stage(
            create_at(folder, staging, RECEIPT_MODE),
            format!("the progress file's staging sibling {staging}"),
        )?;
        // The reader requires the exact receipt mode. Set it on our open file before any progress is visible.
        match file.set_permissions(std::fs::Permissions::from_mode(RECEIPT_MODE)) {
            Ok(()) => {}
            Err(error) => {
                return Err(Self::a_staging_refusal(
                    format!("setting the mode of {staging} to {RECEIPT_MODE:04o} failed: {error}"),
                    error,
                ));
            }
        }
        Self::a_checked_stage(
            file.write_all(text.as_bytes()),
            format!("the write of {staging}"),
        )?;
        Self::a_checked_stage(file.sync_all(), format!("the sync of {staging}"))?;
        drop(file);
        // What: the seam a control plants over this file's next publish, which is where a write the act's end
        //       must not be overtaken by is held; a build without tests carries no hold and meets nothing here.
        // Why:  issue 6850 is one publish the heartbeat had already begun landing after the last word, and a control
        //       can only make that crossing on purpose if it can stop a publish between its staging write and its
        //       rename.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // meetTheHoldAControlPlanted(stage);   // a test build only; nothing in a release build
        // ```
        #[cfg(test)]
        self.meet_the_hold_a_control_planted(_stage);
        Self::a_checked_stage(
            rename_at(folder, staging, name),
            format!("the rename of {staging} over {name}"),
        )?;
        return Self::a_checked_stage(
            sync_directory(folder),
            format!("the sync of the folder after {name}"),
        );
    }

    /// What:
    ///  One staging refusal with its error number.
    /// Why:
    ///  Every staging step names the same calling step,
    ///  so only the error and its sentence differ.
    fn a_staging_refusal(
        said: String,
        error: std::io::Error,
    ) -> ProgressRefusal {
        return ProgressRefusal {
            calling: "staging",
            errno: error.raw_os_error(),
            said,
        };
    }

    /// What:
    ///  One checked staging step,
    ///  or its staging refusal naming the step.
    /// Why:
    ///  A step that answers no error of its own reports its refusal in one line.
    fn a_checked_stage<T>(
        result: std::io::Result<T>,
        said: String,
    ) -> Result<T, ProgressRefusal> {
        return match result {
            Ok(value) => Ok(value),
            Err(error) => Err(Self::a_staging_refusal(said, error)),
        };
    }

    /// What:
    ///  Write one whole file at the dataset's name,
    ///  through a staging sibling.
    /// Why:
    ///  A reader sees the whole earlier file or the whole new one,
    ///  and the sibling is removed on every way out so this process's next
    ///  publish is never blocked by its own failure.
    pub(crate) fn publish(
        &self,
        folder: &std::fs::File,
        stage: Stage,
        counter: u64,
    ) -> Result<(), ProgressRefusal> {
        let staging: String = self.staging_name();
        let staged: Result<(), ProgressRefusal> = self.write_the_staged_progress(
            folder,
            stage,
            staging.as_str(),
            self.entry_name().as_str(),
            progress_text(self.dataset, &self.nonce, stage, counter).as_str(),
        );
        if staged.is_err() {
            let _removed: Result<(), std::io::Error> = remove_entry_at(folder, staging.as_str());
        }
        return staged;
    }
}

/// What:
///  One progress file being advanced:
///  the counter the heartbeat raises and the stage word the act sets.
/// Why:
///  A stage that was set and then overwritten by the heartbeat must not lose its word,
///  so the thread reads the act's own stage word rather than a stale copy,
///  and dropping this value stops the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgressWriting { stage(next: Stage): void; counter(): number; finish(): void }
/// ```
pub struct ProgressWriting {
    file: ProgressFile,
    counter: Arc<AtomicU64>,
    stop: std::sync::mpsc::Sender<()>,
    heartbeat: std::thread::JoinHandle<()>,
    stage_word: Arc<AtomicU64>,
}

impl ProgressWriting {
    /// What:
    ///  Publish one stage word with the counter as it stands.
    /// Why:
    ///  The act's own progress is what the wrapper's report prints,
    ///  and each stage's write also advances the counter,
    ///  which is the design's own "the act also advances it at each stage".
    ///
    /// # Errors
    /// The folder or the staging write answered an error.
    pub fn stage(
        &self,
        stage: Stage,
    ) -> Result<(), ProgressRefusal> {
        let counter: u64 = self.counter.fetch_add(1, Ordering::SeqCst) + 1;
        self.stage_word
            .store(stage.order() as u64, Ordering::SeqCst);
        let folder: std::fs::File = self.file.open_the_folder()?;
        return self.file.publish(&folder, stage, counter);
    }

    /// The counter as it stands.
    pub fn counter(&self) -> u64 {
        return self.counter.load(Ordering::SeqCst);
    }

    /// What:
    ///  Publish the last stage,
    ///  with the heartbeat stopped and joined before it.
    /// Why:
    ///  A counter that kept moving after the act ended,
    ///  would tell the wrapper a handler that is gone still lives,
    ///  and a publish the heartbeat had already begun,
    ///  would otherwise land after this one,
    ///  so the file would say an earlier stage for a removal that finished
    ///  (issue 6850).
    ///  Joining the thread first is what makes the last word the last write,
    ///  and the counter is then taken after the join,
    ///  so it sits above every counter the heartbeat published,
    ///  and the count a reader sees never goes back either.
    /// Gotcha:
    ///  This waits for the one publish the heartbeat may have under way,
    ///  which costs one staged write of a 512-byte file,
    ///  with its syncs and its rename,
    ///  at the act's end alone,
    ///  and nothing at any other moment.
    ///
    /// # Errors
    /// The last write answered an error,
    /// which the act reports beside its own answer.
    pub fn finish(self) -> Result<(), ProgressRefusal> {
        let ProgressWriting {
            file,
            counter,
            stop,
            heartbeat,
            stage_word,
        } = self;
        // What: the channel's sender is dropped, which ends the heartbeat's wait, and the thread is joined here.
        // Why:  a publish that thread had already begun has landed by the time this returns, so no write of it can land
        //       after the last word below, and the act's own end is not read as a live handler.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stop.close(); await heartbeat.join();
        // ```
        drop(stop);
        // What: the seam a control plants over the act's end just before it joins the heartbeat, which is the one line
        //       issue 6864's window needs; a build without tests carries no hold and meets nothing here.
        // Why:  a control holds the end here and lets one heartbeat publish run, so the number the last word carries
        //       afterwards can be compared with a number the heartbeat took after the end had passed this line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // meetTheHoldBeforeTheEndJoins();   // a test build only; nothing in a release build
        // ```
        #[cfg(test)]
        file.meet_the_hold_before_the_end_joins();
        let _joined: Result<(), Box<dyn std::any::Any + Send>> = heartbeat.join();
        // What: the counter the last word carries, taken after the join.
        // Why:  the heartbeat adds to the same counter before it publishes, and a number taken before the join could be
        //       the lower one, so a reader that read the drawn word first would then read a held write's higher number
        //       and see the count go back.
        //       Issue 6864's control is this order's own: it holds the heartbeat before its number and the end above
        //       this line, and reads the file while both wait, so the line moved above the join turns it red.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = counter.add(1);
        // ```
        let next: u64 = counter.fetch_add(1, Ordering::SeqCst) + 1;
        // What: the shared stage word set to the last stage, once no thread reads it any more.
        // Why:  the word is this act's own state, and it names what the file says after the join.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stageWord.set(Stage.Done.order());
        // ```
        stage_word.store(Stage::Done.order() as u64, Ordering::SeqCst);
        let folder: std::fs::File = file.open_the_folder()?;
        return file.publish(&folder, Stage::Done, next);
    }
}
