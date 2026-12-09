//! What:
//!  Waits for a child this path owns until that child ends,
//! a stop of the service ends it,
//! or the ceiling of the step comes;
//! when the ceiling comes,
//! the child and everything it started are ended,
//! the child is reaped here,
//! and the stop is answered as a record beside the child's end.
//!  The end itself is read here,
//! as the exit code Git returned or the signal that ended it.
//! Why:
//!  The wait that owns a child is the only place where its number cannot be reused:
//! the kernel keeps an unreaped child's number,
//! and this path is the only one that reaps it,
//! so the signal and the reap are one path in sequence and no reuse falls between them.
//!  A notice thread ends the step through a descriptor taken at its start when it can,
//! but that thread may never have started (the system refused it),
//! and a start the kernel refused a descriptor for leaves it naming nothing for good.
//! In both cases the command waited with no bound over the step at all,
//! which is finding 1 of the fifth review of this step and the rule the owner set on 2026-11-03,
//! "nothing should ever wait forever or indefinitely".
//!  The ceiling here is counted from the step's own start,
//! which this path is the moment of,
//! so it cannot be lost to a look that ran late.
//!  A step in an uninterruptible call is waited for here with no bound:
//! the owner chose that wait and asked for it to be said
//! (2026-11-10,
//! "Keep waiting and say so"),
//! and the notice says,
//! once and while this wait runs,
//! that the stop was sent and the kernel has not released the step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [outcome, ceilingStop] = await waitUntilItEndsTheStopOrTheCeiling(owned, stop, ceiling, 'a Git step of a commit');
//! ```

/// The child,
/// held here until it is reaped.
use crate::process::child_awaited_through_a_pidfd::OwnedChild;
/// The library's own stop of a child this wait owns,
/// which ends the step's tree and runs the caller's after-stop value once it is gone.
use crate::process::child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started::stop_owned_child;
/// Ending what the step started,
/// each through a descriptor opened while its number still named it,
/// and what that came to.
use crate::process::member_signalled_through_its_pidfd::{
    Delivered,
    kill_members,
    unended_in,
};
/// The processes the step started,
/// read while its number still names it.
use crate::process::process_tree::{
    TreeMember,
    descendants_of_read,
};
/// The arm a stop of the service is told through,
/// and the error that says the stop ended the step.
use crate::process::stop_of_the_service_noticed_by_its_children::StopArm;
/// The wait for a step the kernel holds,
///  and the two records it ends with.
use crate::process::waiting_for_a_step_the_kernel_holds::{
    AStalledStep,
    HowTheStallEnded,
    until_it_ends_or_the_hold_bound,
};
/// What a caller asks to happen once a stop has ended the step's child,
/// which no file of this library writes itself:
/// the program hands it in,
/// and the library runs it.
use crate::push::child_watch_clock_marks_and_stopping::AfterTheStop;
/// What one look at the step says about the kernel holding it,
/// the look itself,
/// the one decision this ceiling shares with the notice's thread,
/// what that decision came to,
/// why a step was waited for,
/// and the lines a caller builds about the step its ceiling watches.
use crate::push::child_watch_step_bounds_and_errors::{
    ALookAtTheStep,
    TheLinesAboutAStep,
    TheOneDecisionTwoEnforcersMake,
    TheStall,
    TheStallItWaitsThrough,
    WhatTheLookSays,
    WhyTheStepWasWaitedFor,
};
/// The queue the command's lines go through,
/// which a wait that lasts hands its line to.
/// `Arc` shares the caller's after-stop value with every branch that ends the step.
use std::sync::Arc;
use std::sync::mpsc::SyncSender;
/// Time spans and the monotonic clock.
use std::time::{
    Duration,
    Instant,
};
/// Waiting on the runtime's timer.
use tokio::time::sleep;

/// What:
///  How a Git child ended.
///       `i32` is a signed 32-bit integer,
///  the type of exit codes and signal numbers
///       (siblings `u8`,
///  `i64`).
/// Why:
///   A child killed by a signal has no exit code;
///  callers need both cases to
///       report Git's result faithfully.
///  `i32` is what the operating system returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChildOutcome = { exited: number } | { signaled: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChildOutcome {
    /// The child called `exit` with this code.
    Exited(i32),
    /// The child was terminated by this signal number.
    Signaled(i32),
}

/// What:
///  Read a finished child's status into a `ChildOutcome`.
///       `#[cfg(unix)]` on the inner block compiles it only on Unix-like systems.
/// Why:
///   Unix reports either an exit code or a terminating signal,
///  never both.
///  Other
///       systems report only an exit code.
///  One function serves both,
///  so the part every
///       system shares is the part every test run exercises;
///  a status that is neither
///       cannot be reported faithfully and counts as a general failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeOf(status: { code: number | null; signal: number | null }): ChildOutcome;
/// ```
pub(crate) fn outcome_of(status: std::process::ExitStatus) -> ChildOutcome {
    // `if let Some(code) = ...` runs only when the child exited normally.
    if let Some(code) = status.code() {
        return ChildOutcome::Exited(code);
    }
    #[cfg(unix)]
    {
        // The trait adds `.signal()` to exit statuses on Unix.
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return ChildOutcome::Signaled(signal);
        }
    }
    return ChildOutcome::Exited(1);
}

/// What:
///  A ceiling that came,
///  as the record states it.
/// Why:
///   The step's stop is recorded once,
///  whoever ended it,
///  so the wait answers the same shape the notice's thread does:
///  how long the step lasted,
///  and whether the programs it started could be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CeilingStop = { waited: number; belowListed: boolean; belowUnended: number; stall?: TheStallItWaitsThrough };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CeilingStop {
    /// How long the step lasted before it was ended.
    pub waited: Duration,
    /// Whether the programs below the step were listed,
    /// so one that was not is not reported as gone.
    pub below_listed: bool,
    /// How many programs below the step were not ended:
    /// one the kernel refused a descriptor for,
    /// or one it refused the signal to.
    /// Such a program may still be running,
    /// which the record and the stop's words say.
    pub below_unended: u32,
    /// The ceiling that stood aside for this step,
    /// with the bound the step then ran under and why it was waited for,
    /// and nothing when the usual ceiling ended it.
    /// The record takes it from here when no notice thread ran,
    /// so a stop of a step that was waited for is still told from one that was not,
    /// and the words name the bound that really ended it.
    pub stall: Option<TheStallItWaitsThrough>,
}

// What:
//  A control that ends the step in the interval between the ceiling and the signal.
// Why:
//   That interval is a few instructions wide on a real host,
//  so a control that races a real exit proves nothing;
//  here the wait itself holds the step until the kernel says it ended,
//  and the status waits for the reap below.
#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// Whether the next ceiling holds its step until that step has ended by itself.
    static A_STEP_ENDS_BEFORE_THE_SIGNAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The longest a control's step is waited for once the ceiling has come.
///  Longer than any step a control starts takes to end,
/// so a starved runtime delays the control rather than failing it,
/// and a control whose step never ended fails rather than passing on a window it never made.
#[cfg(all(test, target_os = "linux"))]
const A_CONTROLS_BOUND: Duration = Duration::from_secs(30);

/// Arm the next ceiling to hold its step until that step has ended by itself.
#[cfg(all(test, target_os = "linux"))]
pub(crate) fn a_control_ends_the_step_here() {
    A_STEP_ENDS_BEFORE_THE_SIGNAL.with(|armed| {
        armed.set(true);
    });
}

/// What:
///  Hold the step at the moment between the ceiling and the signal,
///  when a control asked for it,
///  until the kernel says the step ended.
/// Why:
///   A step that finishes there was ended by its own exit,
///  and the reap below still collects that status,
///  which is what the caller must answer with.
///  The wait is bounded so a control's mistake ends the run with the wait's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await aControlHoldsTheStepUntilItEnded(owned);
/// ```
#[cfg(all(test, target_os = "linux"))]
async fn a_control_holds_the_step_until_it_ended(owned: &OwnedChild) {
    if !A_STEP_ENDS_BEFORE_THE_SIGNAL.with(|armed| {
        return armed.replace(false);
    }) {
        return;
    }
    let deadline: Instant = Instant::now() + A_CONTROLS_BOUND;
    while !owned.has_ended_without_reaping() {
        if Instant::now() >= deadline {
            return;
        }
        sleep(Duration::from_millis(1)).await;
    }
    return;
}

/// What:
///  The two moments that end a step this wait owns.
/// Why:
///   A ceiling is not one number any more:
///  a step waiting for a disk is slow and not stuck,
///  so the bound it is ended at is later than the bound it is noticed at,
///  and both are counted from the step's own start.
///  Both arrive from the caller,
///  which is the one place that decides a bound for its own kind of step:
///  this library picks neither,
///  so it names no rule of the program's for the bound of a stalled step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ceilings = { usually: number; whileTheKernelHoldsIt: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ceilings {
    /// The longest the step may last when nothing holds it.
    pub usually: Duration,
    /// The longest it may last while the kernel holds it in a call a signal cannot end,
    /// and never sooner than `usually`.
    pub while_the_kernel_holds_it: Duration,
}

/// What:
///  What the ceiling of one step is told about the command it runs in:
///  one look at the step,
///  the one decision the ceiling shares with the notice's thread,
///  where its lines go,
///  and the lines a caller builds about the step it watches.
/// Why:
///   The wait that owns the child is the one enforcer of the bound that needs no thread,
///  and everything it says or decides is the command's:
///  the look at the kernel's answer about the step,
///  the decision it shares with the notice's thread so the two cannot disagree,
///  the queue the command's lines go through,
///  and the words of a commit.
///  All four are the caller's and none is a property of the ceiling,
///  so they travel together and the wait keeps one argument for them,
///  and no file of this library names a file of the program for the step it watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCeilingIsTold = { look: ALookAtTheStep; stall: TheOneDecisionTwoEnforcersMake; lines?: Queue; linesAboutTheStep: TheLinesAboutAStep };
/// ```
pub struct WhatTheCeilingIsTold<'a> {
    /// One look at the step the ceiling watches,
    /// which reads the kernel's own answer about the step and the programs below it.
    pub look: &'a dyn ALookAtTheStep,
    /// The one decision this ceiling shares with the notice's thread.
    /// It is always one value:
    /// a ceiling no notice thread watches is given a decision of its own by its caller,
    /// so this wait makes none and two enforcers never disagree.
    pub stall: &'a dyn TheOneDecisionTwoEnforcersMake,
    /// Where the command's lines go,
    /// and nothing when it has no writer to hand one to.
    pub lines: Option<&'a SyncSender<String>>,
    /// The lines a caller builds about the step it watches:
    /// the one said while a step the kernel holds is waited for,
    /// and the one said when the stop did not end that step.
    pub lines_about_the_step: &'a dyn TheLinesAboutAStep,
}

impl Ceilings {
    /// What:
    ///  The two bounds of a step whose ceiling is `ceiling` and whose bound after a stall the caller measured as
    ///  `while_the_kernel_holds_it`.
    /// Why:
    ///   The callers name one ceiling and the rule that turns it into the bound a held step is waited for,
    ///  and this library picks neither:
    ///  the rule belongs to the program,
    ///  which is where a person's setting and the package's own measurement meet,
    ///  so the two figures arrive together and no file of this library names that rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ceilings = Ceilings.of(ceiling, stallCeilingOf(ceiling));
    /// ```
    pub fn of(
        ceiling: Duration,
        while_the_kernel_holds_it: Duration,
    ) -> Self {
        return Self {
            usually: ceiling,
            while_the_kernel_holds_it,
        };
    }
}

/// What:
///  Wait for `owned` until it ends,
///  a stop of the service ends it,
///  or the ceiling of the step comes;
///  and answer how it ended,
///  with the stop when the ceiling came first.
/// Why:
///  This is the one wait that can name the step it owns and send its signal without a number a reuse can reach,
///  so a ceiling that no notice thread enforces is still a ceiling.
///  The step is signalled and reaped here,
///  never by a number read at the ceiling.
///  `after_the_stop` is the caller's answer to what a stop of this step leaves behind:
///  the wait hands it to the library's own stop,
///  which runs it once the step's tree is gone,
///  and the wait itself names no folder of the program's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = now(); const ceilingCame = await race([owned.exited, stop.arm, sleep(ceiling)]); if (!ceilingCame) return [outcome, undefined]; killOwned(owned); return [{ signal: 9 }, { waited: now() - began, belowListed }];
/// ```
///
/// # Errors
///
/// The error of a wait the system failed,
/// or `EndedByStop` when the service's stop ended the child.
pub async fn wait_until_it_exits_the_stop_or_the_ceiling(
    mut owned: OwnedChild,
    mut stop: Option<StopArm>,
    ceilings: Ceilings,
    what: &str,
    told: WhatTheCeilingIsTold<'_>,
    after_the_stop: Option<Arc<dyn AfterTheStop>>,
) -> std::io::Result<(ChildOutcome, Option<CeilingStop>)> {
    let WhatTheCeilingIsTold {
        look,
        stall: the_stall,
        lines,
        lines_about_the_step,
    } = told;
    let began: Instant = Instant::now();
    // The child's own end wins over the ceiling when both are ready:
    // a step that finished by itself landed, and stopped after its ceiling is a different record.
    let ended: Option<std::process::ExitStatus> = match stop.as_mut() {
        Some(arm) => tokio::select! {
            biased;
            () = arm.stop_told() => {
                stop_owned_child(owned, after_the_stop.clone()).await;
                return Err(crate::push::child_watch_step_bounds_and_errors::ended_by_the_stop(what));
            }
            finished = owned.wait() => Some(finished?),
            () = sleep(ceilings.usually) => None,
        },
        None => tokio::select! {
            biased;
            finished = owned.wait() => Some(finished?),
            () = sleep(ceilings.usually) => None,
        },
    };
    if let Some(status) = ended {
        return Ok((outcome_of(status), None));
    }
    let mut waited: Duration = began.elapsed();
    // What: The step reached its ceiling while the kernel held it in a disk wait, or while nothing could be learned about it.
    // Why:  Such a step is waiting for the disk and not stuck in its own work,
    //       and a signal cannot shorten that call;
    //       ending it there is what failed a commit on 2026-11-11 whose step had landed a moment later.
    //       So the ceiling stands aside, the commit says so once, and the step is waited for to the bound the package
    //       measured, which an ordinary slow disk never reaches.
    //       The stand-aside is the one decision this ceiling shares with the notice's thread
    //       (`scratch_step_stall_decided_once.rs`), so an enforcer that found the step held is honoured here
    //       even when this look found nothing, and the step is never ended at the usual ceiling after the other stood aside.
    //       A look that could not be made decides nothing and is made again, up to that bound:
    //       reading it as "not held" is how a held step was killed at the usual ceiling (finding 1 of the 2026-11-12 review).
    let stall: Option<TheStallItWaitsThrough> =
        match what_the_ceiling_decides(&mut owned, ceilings, began, the_stall, look).await? {
            // A step that ended while nothing could be read about it landed, and its own status decides.
            HowTheCeilingWasDecided::ItEnded(status) => return Ok((outcome_of(status), None)),
            HowTheCeilingWasDecided::TheUsualCeiling => None,
            HowTheCeilingWasDecided::StoodAside(stood) => {
                let stalled: AStalledStep<'_> = AStalledStep {
                    began,
                    waited: stood.stood_aside_after,
                    until: stood.bound,
                    why: stood.why.clone(),
                    lines,
                    lines_about_the_step,
                };
                match until_it_ends_or_the_hold_bound(&mut owned, &mut stop, stalled).await? {
                    HowTheStallEnded::ItEnded(status) => return Ok((outcome_of(status), None)),
                    // The bound came and the kernel still held it: the step is ended here as any step at its ceiling is.
                    HowTheStallEnded::TheBound => waited = began.elapsed(),
                    HowTheStallEnded::TheStopOfTheService => {
                        stop_owned_child(owned, after_the_stop.clone()).await;
                        return Err(
                            crate::push::child_watch_step_bounds_and_errors::ended_by_the_stop(
                                what,
                            ),
                        );
                    }
                }
                Some(stood)
            }
        };
    // What the step started is read now, while the step is alive:
    // a number cannot be reused while its process holds it, and everything below the step is found by that number only
    // then.
    let walked: Option<Vec<TreeMember>> =
        i32::try_from(owned.id()).ok().and_then(descendants_of_read);
    // What: The interval between the ceiling and the signal.
    // Why:  A step that finishes there was ended by its own exit, and the status the reap collects says so;
    //       the control holds the step here so that order is its own and not a clock's.
    #[cfg(all(test, target_os = "linux"))]
    a_control_holds_the_step_until_it_ended(&owned).await;
    // The step itself is killed through the child this path still owns and has not reaped,
    // so no process that took its number can be reached.
    let _killed: std::io::Result<()> = owned.kill();
    let ended_below: Vec<Delivered> = kill_members(walked.as_deref().unwrap_or_default());
    // What: The programs below the step that this wait could not end.
    // Why:  A signal the kernel refused leaves the program running, and the stop must say so rather than report a walk
    //       that ended everything it listed.
    let below_unended: u32 = unended_in(ended_below.as_slice());
    // A killed step is reaped here, and this wait ends when the kernel releases it:
    // a step in an uninterruptible call cannot act on `SIGKILL` until that call returns,
    // and the owner chose that this commit waits the kernel's time and says so
    // (2026-11-10, "Keep waiting and say so"), an exception to his rule that nothing waits for ever.
    // The line that says why comes from this wait and never from the notice's thread, which a system at its thread
    //  limit never started (`wait_after_the_stop_saying_the_kernel_holds_it.rs`).
    let reaped: Option<std::process::ExitStatus> =
        match crate::process::wait_after_the_stop_saying_the_kernel_holds_it::until_reaped(
            &mut owned,
            waited,
            lines,
            look,
            lines_about_the_step,
        )
        .await
        {
            Ok(collected) => Some(collected),
            // What: A status the wait could not collect.
            // Why:  The step was signalled here and the wait knows nothing of what ended it, which is what the answer says;
            //       a commit is not failed over the reading of a status it already ended the step for
            //       (owner: "Commits should never fail.").
            Err(_not_collected) => None,
        };
    // A status the reap collected decides what ended the step: one that is not the signal this wait sent proves the
    //  step finished by itself in the interval before the signal, and its exit is what the caller must answer.
    if let Some(status) = reaped
        && it_ended_by_itself(status)
    {
        return Ok((outcome_of(status), None));
    }
    return Ok((
        ChildOutcome::Signaled(libc::SIGKILL),
        Some(CeilingStop {
            waited,
            below_listed: walked.is_some(),
            below_unended,
            stall,
        }),
    ));
}

/// What:
///  What the ceiling does now that it has come:
///  stands aside for this step,
///  or ends it at the usual ceiling.
/// Why:
///   The stand-aside is one decision shared with the notice's thread,
///  so a step the other enforcer found held is waited for here even when this look found nothing.
///  A look that found the kernel holding a process of the step stands aside,
///  a look that found none has the usual ceiling end the step,
///  and a look that could not be made decides nothing at all:
///  the ceiling stays armed and the look is made again until the bound the step is waited for comes,
///  which is where a step nothing can be learned about is ended.
///  Reading a failed look as "not held" is how a held step was killed at the usual ceiling,
///  and a commit that would have landed failed (finding 1 of the 2026-11-12 review).
///  Every wait here is bounded by that same bound,
///  and a step that ends by itself is noticed on the way to the next look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (stall.state() === 'undecided') { const look = whatTheLookSays(step); if (look.held) return stall.standAside(...); if (look.notHeld) return stall.theUsualCeilingEndsIt() ? 'the-usual-ceiling' : stall.state(); if (began.elapsed() >= bound) return stall.standAside({ why: 'its-state-could-not-be-read' }); await sleep(250) }
/// ```
async fn what_the_ceiling_decides(
    owned: &mut OwnedChild,
    ceilings: Ceilings,
    began: Instant,
    the_stall: &dyn TheOneDecisionTwoEnforcersMake,
    look: &dyn ALookAtTheStep,
) -> std::io::Result<HowTheCeilingWasDecided> {
    loop {
        match the_stall.what_is_decided() {
            TheStall::StoodAside(stood) => return Ok(HowTheCeilingWasDecided::StoodAside(stood)),
            TheStall::TheUsualCeilingEndsIt => return Ok(HowTheCeilingWasDecided::TheUsualCeiling),
            TheStall::Undecided => {}
        }
        // What: The later bound is a stand-aside only when it really is later.
        // Why:  A person may set a ceiling above the bound this release waits a step for,
        //       and a control may plant one: standing aside for a bound that is not later would end the step at its ceiling
        //       and say it was waited for.
        if ceilings.while_the_kernel_holds_it <= ceilings.usually {
            let _claimed: bool = the_stall.the_usual_ceiling_ends_it();
            return Ok(HowTheCeilingWasDecided::TheUsualCeiling);
        }
        let what_it_says: WhatTheLookSays = look.what_it_says(owned.id());
        // What: A step whose state could not be read is waited for to the bound this ceiling gives a held step,
        //       and the wait is never the usual ceiling's.
        // Why:  Nothing is known about it, so ending it at the usual ceiling is ending a step that may be waiting for the disk;
        //       the bound is the one the package measured and nothing waits past it.
        let nothing_is_known_and_the_bound_came: bool =
            matches!(what_it_says, WhatTheLookSays::CouldNotLook)
                && began.elapsed() >= ceilings.while_the_kernel_holds_it;
        let decided: TheStall = match what_it_says {
            WhatTheLookSays::TheKernelHoldsIt(held) => {
                the_stall.stand_aside(TheStallItWaitsThrough {
                    stood_aside_after: began.elapsed(),
                    bound: ceilings.while_the_kernel_holds_it,
                    why: WhyTheStepWasWaitedFor::TheKernelHeldIt(held),
                })
            }
            WhatTheLookSays::NotHeld => {
                let _claimed: bool = the_stall.the_usual_ceiling_ends_it();
                the_stall.what_is_decided()
            }
            WhatTheLookSays::CouldNotLook if nothing_is_known_and_the_bound_came => the_stall
                .stand_aside(TheStallItWaitsThrough {
                    stood_aside_after: began.elapsed(),
                    bound: ceilings.while_the_kernel_holds_it,
                    why: WhyTheStepWasWaitedFor::ItsStateCouldNotBeRead,
                }),
            WhatTheLookSays::CouldNotLook => {
                // What: A look that failed decides nothing: it is made again at the pace a failed look is retried at.
                // Why:  A `/proc` read refused at a descriptor or memory limit is the documented cause,
                //       and it is a fact about this look and never about the step.
                //       The step ending by itself is noticed here too, so a commit whose step landed is never waited for to that bound.
                tokio::select! {
                    biased;
                    status = owned.wait() => return Ok(HowTheCeilingWasDecided::ItEnded(status?)),
                    () = sleep(crate::process::wait_after_the_stop_saying_the_kernel_holds_it::AFTER_THE_STOP) => continue,
                }
            }
        };
        return Ok(match decided {
            TheStall::StoodAside(stood) => HowTheCeilingWasDecided::StoodAside(stood),
            // The other enforcer had the usual ceiling end this step before this look could stand aside for it.
            TheStall::TheUsualCeilingEndsIt | TheStall::Undecided => {
                HowTheCeilingWasDecided::TheUsualCeiling
            }
        });
    }
}

/// What:
///  How the ceiling of a step came out once it had come.
/// Why:
///   The two answers end the step differently:
///  a ceiling that stood aside leaves the step running under the later bound,
///  and one that ends it at the usual ceiling does so at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowTheCeilingWasDecided = 'the-usual-ceiling' | { stoodAside: TheStallItWaitsThrough } | { itEnded: number };
/// ```
enum HowTheCeilingWasDecided {
    /// The usual ceiling ends the step here.
    TheUsualCeiling,
    /// The ceiling stood aside,
    /// and the step is waited for to the bound this names.
    StoodAside(TheStallItWaitsThrough),
    /// The step ended by itself while nothing could be learned about it.
    ItEnded(std::process::ExitStatus),
}

/// What:
///  Whether a reaped status proves the step ended by itself,
///  rather than by the signal this wait sent.
/// Why:
///   `SIGKILL` is the only signal sent here,
///  so a status that is not it is the step's own end,
///  and a status with a code is an exit that the kill could not change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itEndedByItself = (status) => status.code !== null || status.signal !== 'SIGKILL';
/// ```
fn it_ended_by_itself(status: std::process::ExitStatus) -> bool {
    // `if let Some(code) = ...` runs only when the child exited normally, and a kill cannot turn an exit into a code.
    if status.code().is_some() {
        return true;
    }
    #[cfg(unix)]
    {
        // The trait adds `.signal()` to exit statuses on Unix.
        use std::os::unix::process::ExitStatusExt;
        return status.signal() != Some(libc::SIGKILL);
    }
    #[cfg(not(unix))]
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "child_awaited_until_it_exits_the_stop_or_the_ceiling_tests.rs"]
mod tests;
