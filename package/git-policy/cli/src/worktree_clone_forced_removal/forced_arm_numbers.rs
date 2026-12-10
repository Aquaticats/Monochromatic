//! What:
//!  The waits a forced removal runs with and the values they hold:
//!  the wait between `SIGTERM` and `SIGKILL`,
//!  the handler's heartbeat period and the wrapper's give-up window,
//!  the wait for a locked unit's stop,
//!  the bound on the destroy's re-ask and the pause between two asks.
//! Why:
//!  A shipped limit carries the measurement it rests on beside it,
//!  and these three rest on step 22's own record,
//!  which proposes each and measures the figure it is sized from
//!  (`doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`,
//!  "The values this measurement would support").
//!  The values are this session's picks with the owner's veto open,
//!  not the owner's answers
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The three waits,
//!  which are the session's picks with the veto open"),
//!  and `SPEC.md`'s forced-arm section says so in one place.
//!  Step 17's build wrote the three as options that answered nothing,
//!  because a number then was a number no measurement supported;
//!  they are set now,
//!  and one function turns them into a window so no caller assembles its own
//!  from half of them.
//!  A build that unsets one still refuses rather than defaulting,
//!  and the refusal names the constant,
//!  because each is sized by a different step.
//!  The probe rounds ran their stand-in with provisional values of the
//!  harness's own ten seconds,
//!  one second for the period and four seconds for the window,
//!  and those are not these:
//!  a harness value that a test reads is never a shipped one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const TERMINATION_WAIT: number | undefined = 2000;
//! const window = theTimeoutWindow(); // { termination, heartbeat }
//! const giveUp = window.heartbeat * GIVE_UP_HEARTBEATS;
//! ```

use std::time::Duration;

/// How long a blocker has to leave after `SIGTERM` before it is sent `SIGKILL`:
/// two seconds.
/// What it rests on:
/// step 22's record measured a cooperating holder leaving in "0 to 2
/// milliseconds" and offers 2,000 milliseconds as "about a thousand times the
/// measured exit"
/// (same record,
/// same section);
/// the value is that proposal,
/// a pick with the owner's veto open
/// (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
/// "The three waits,
/// which are the session's picks with the veto open").
/// Why:
///  The wait is a ceiling:
///  a cooperating holder leaves in milliseconds and never costs it,
///  and a holder that ignores the ask costs all of it and is killed at its end.
/// What it does not cover:
///  a holder that flushes a large file to a real disk,
///  which the record above measured only on a guest's own disk.
/// Gotcha:
///  `Some(...)` is the present variant of [Option],
///  the Rust spelling of `Duration | undefined`,
///  and [Duration] is a span of time rather than a moment.
pub const TERMINATION_WAIT: Option<Duration> = Some(Duration::from_millis(2_000));

/// How often the handler advances its progress file's counter:
/// once a second.
/// What it rests on:
/// step 22's record measured the work one period carries rather than a period,
/// "the sweep at 120 to 853 milliseconds depending on the clones a parent
/// holds",
/// and sizes its proposal from that figure:
/// "A 64-clone sweep is 853 milliseconds,
/// so the four-period window is 4.7 times the largest sweep the first round
/// measured"
/// ("The values this measurement would support").
/// Why:
///  The wrapper reads that counter to tell a dead handler from a slow one,
///  so the period is what makes "no movement" mean something.
/// What it does not cover:
///  a parent past about 205 clones,
///  where one sweep outlasts the whole window;
///  `GIVE_UP_HEARTBEATS` says what happens there.
/// Gotcha:
///  `Some(...)` is the present variant of this period,
///  which is not the wait above.
pub const HEARTBEAT_PERIOD: Option<Duration> = Some(Duration::from_millis(1_000));

/// How many whole heartbeat periods the wrapper waits before it reads the
/// handler as gone:
/// four,
/// so the window is four periods of the value above.
/// What it rests on:
/// the design fixes the multiple and not the period,
/// "a stated multiple of `T_h` (four in this design,
/// since a whole number of periods is what a reader can compare)"
/// (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
/// "The act's liveness"),
/// and step 22 offers a four-period window with the period above.
/// What contradicts the window:
/// step 22's own second round measured 256-clone sweeps at 3,877 to 5,939
/// milliseconds warm and 512-clone sweeps at 8,167 to 12,374,
/// so the window "is shorter than one sweep at 256 clones in two rounds of
/// three and two to three times shorter than one at 512",
/// and the record reads its own cost of one clone as
/// "This measurement contradicts the proposal at any parent above about 205
/// clones".
/// What happens there,
/// from this build:
///  a live handler in one sweep of such a parent moves its counter no sooner
///  than a whole window,
///  `ProgressFile::gives_up` answers "gone" at exactly
///  `TimeoutWindow::give_up`,
///  and the wrapper that asks stops waiting for an act that is still working.
///  No production code calls that reader yet,
///  so no person meets it in this build;
///  the wrapper's own design says the line it then prints names the handler as
///  gone,
///  says nothing further will be ended,
///  and leaves the request as non-force work for a later trigger
///  (same design,
///  same section),
///  and the two-forces design words the same cost as
///  "cancels the act and leaves the plan".
///  None of the receipt's seven refusal words names it
///  (`forced_removal_words.rs`),
///  because the act is the side that never learns the wrapper gave up.
pub const GIVE_UP_HEARTBEATS: u32 = 4;

/// How long a locked unit is given to leave its cgroup after its manager is
/// asked to stop it:
/// two seconds.
/// What it rests on:
/// step 22's record measured a transient unit leaving its cgroup in
/// "15,
/// 7,
/// 7,
/// 6 and 6 milliseconds after its manager was asked to stop it,
/// median 7"
/// ("The unmount's wait and the holder scan"),
/// restated as "It was 6 to 15 milliseconds"
/// ("The forced arm's three waits"),
/// and sized by it:
/// "The measured stop was 6 to 15 milliseconds,
/// so 2,000 is over a hundred times the largest measured wait"
/// ("The values this measurement would support").
/// The two-forces design says step 22 "had no measurement at all" for this
/// value;
/// the record holds the one above,
/// of a transient unit that holds nothing.
/// Why:
///  The wait bounds a manager's answer,
///  which is another program's call and not the act's own stage,
///  so it must exceed the slowest stop measured.
/// What it does not cover:
///  a service whose own `ExecStop` takes longer than these two seconds,
///  which the manager's default stop timeout allows up to ninety.
/// Gotcha:
///  `Some(...)` is the present variant of this wait,
///  which is not a period of the handler.
pub const STOP_WAIT: Option<Duration> = Some(Duration::from_millis(2_000));

/// How long the act keeps asking the pool's destroy after the last holder has left:
/// 1000 milliseconds.
/// What it rests on:
///  this round's guest measurement,
///  which took the destroy at the instant each holder's exit was reported and asked again until it answered,
///  over six holder shapes ended by the two signals;
///  and the kernel's own rule,
///  which can defer a mount's last release to a delayed work item
///  (`mntput_no_expire`,
///  `fs/namespace.c` at the guest's kernel,
///  the branch that parks the mount on `delayed_mntput_list`)
///  and so answer the pool `EBUSY` after every holder has gone.
///  The measurement is `/home/user/temp/agent/.../keep/report.md` of the run that made it and the run's own record;
///  what it answered is beside `RELEASE_ASK_PAUSE`.
///  The value is a pick with the owner's veto open,
///  because no answer of the owner's names it
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "The three waits,
///  which are the session's picks with the veto open").
/// Why:
///  Without it the act refuses a removal the kernel has already freed a moment later,
///  and a person reads a refusal about a clone that is gone by the time they read it.
/// What it does not cover:
///  a release the kernel defers past this bound,
///  which no reading of this round made happen;
///  the act then stops with `holder-still-holds` and the pool's word,
///  and the next run adopts the plan.
/// Gotcha:
///  `Some(...)` is the present variant of this wait,
///  which is not the heartbeat's period.
pub const RELEASE_WAIT: Option<Duration> = Some(Duration::from_millis(1_000));

/// How long the act waits between two asks of that destroy:
/// one millisecond.
/// What it rests on:
///  the two-forces design's own order for the re-ask,
///  "the destroy is asked at the instant the exit is reported,
///  then every millisecond until it answers or one second passes"
///  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
///  the fix this round's read left under "M2").
/// Why:
///  The pool answers a destroy it cannot take at once,
///  so a pause shorter than one scheduling tick would spend the bound asking
///  without letting the kernel's deferred work run,
///  and a longer one would answer a release that came in the pause late.
/// What it does not cover:
///  a bound shorter than this pause,
///  which then asks once;
///  this build's bound is a thousand pauses.
pub const RELEASE_ASK_PAUSE: Duration = Duration::from_millis(1);

/// What:
///  A constant a forced removal needs and a build has left unset.
/// Why:
///  A refusal that named only "no value" would leave a person guessing which
///  number is missing,
///  and each constant is sized by a different step.
///  No constant of this module is unset,
///  so this is what a build that unsets one answers with rather than
///  defaulting to a number no measurement supports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RefusedClock extends Error { constructor(readonly constant: string) {} }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusedClock {
    /// `TERMINATION_WAIT` left unset by the build.
    TerminationWait,
    /// `HEARTBEAT_PERIOD` left unset by the build.
    Heartbeat,
    /// `STOP_WAIT` left unset by the build.
    StopWait,
    /// `RELEASE_WAIT` left unset by the build.
    ReleaseWait,
}

impl RefusedClock {
    /// The constant's own name,
    /// as the design and step 22 spell it.
    pub fn constant(self) -> &'static str {
        return match self {
            RefusedClock::TerminationWait => "T_wait",
            RefusedClock::Heartbeat => "T_h",
            RefusedClock::StopWait => "T_stop",
            RefusedClock::ReleaseWait => "T_release",
        };
    }
}

impl std::fmt::Display for RefusedClock {
    /// One sentence naming the constant and who sizes it.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(
            formatter,
            "the forced removal cannot run: its {} has no value yet, and step 17's build sets one only after the owner decides it or step 22's measurement sizes it",
            self.constant()
        );
    }
}

/// What:
///  The three periods one version of the act runs with,
///  which exist only together.
/// Why:
///  The wrapper's give-up window is counted in the handler's heartbeat periods,
///  so a window whose period is unset compares nothing,
///  and a structure that could hold one of the two without the other would let
///  a caller arm half a liveness check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimeoutWindow = { termination: number; heartbeat: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimeoutWindow {
    /// The wait between `SIGTERM` and `SIGKILL`.
    termination: Duration,
    /// The handler's heartbeat period.
    heartbeat: Duration,
}

impl TimeoutWindow {
    /// What:
    ///  The window these constants give,
    ///  or the first unset constant that stops it.
    /// Why:
    ///  One place turns the constants into a window,
    ///  so no caller can assemble its own from half of them.
    ///  Every constant has a value in this build,
    ///  so the answer here is a window;
    ///  the refusal is what a build that unsets one gives instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const window = TimeoutWindow.ofTheConstants();
    /// ```
    pub fn of_the_constants() -> Result<TimeoutWindow, RefusedClock> {
        // The present variant or the refusal that names the missing constant,
        // which is Rust's narrowing of an option without a null check.
        let Some(heartbeat) = HEARTBEAT_PERIOD else {
            return Err(RefusedClock::Heartbeat);
        };
        let Some(termination) = TERMINATION_WAIT else {
            return Err(RefusedClock::TerminationWait);
        };
        return Ok(TimeoutWindow {
            termination,
            heartbeat,
        });
    }

    /// A window of these two periods,
    /// for a control that needs values the release does not have.
    pub fn at(
        termination: Duration,
        heartbeat: Duration,
    ) -> TimeoutWindow {
        return TimeoutWindow {
            termination,
            heartbeat,
        };
    }

    /// The wait between `SIGTERM` and `SIGKILL`.
    pub fn termination(self) -> Duration {
        return self.termination;
    }

    /// The handler's heartbeat period.
    pub fn heartbeat(self) -> Duration {
        return self.heartbeat;
    }

    /// The wrapper's give-up window:
    /// `GIVE_UP_HEARTBEATS` whole periods,
    /// in which a counter that has not moved reads as a dead handler.
    /// Why the multiple is what it is,
    /// and what a parent past about 205 clones meets there,
    /// is beside `GIVE_UP_HEARTBEATS`.
    pub fn give_up(self) -> Duration {
        return self.heartbeat.saturating_mul(GIVE_UP_HEARTBEATS);
    }
}

/// What:
///  The wait for a locked unit's stop,
///  or the constant that stops it.
/// Why:
///  A stop of a unit is the one act a forced removal asks another program for,
///  and no caller spends this wait:
///  the act ends a holder's blockers through the signal stage and asks no manager,
///  so the value is set and the act stops nothing through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopWait = theStopWait(); // throws while T_stop is unset
/// ```
pub fn the_stop_wait() -> Result<Duration, RefusedClock> {
    return STOP_WAIT.ok_or(RefusedClock::StopWait);
}

/// What:
///  The bound on the destroy's re-ask,
///  or the constant that stops it.
/// Why:
///  The removal's order asks the pool's destroy,
///  and that folder may not name this one,
///  so the arm the crate root builds answers these two numbers for it
///  (`the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over`).
///  A build that unsets the bound still refuses rather than asking once and giving up silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wait = theReleaseWait(); // throws while T_release is unset
/// ```
pub fn the_release_wait() -> Result<Duration, RefusedClock> {
    return RELEASE_WAIT.ok_or(RefusedClock::ReleaseWait);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "forced_arm_numbers_tests.rs"]
mod tests;
