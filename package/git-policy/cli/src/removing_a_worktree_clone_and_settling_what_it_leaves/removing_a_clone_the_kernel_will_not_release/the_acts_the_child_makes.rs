//! What:
//!  What the child holds and does once the parent has handed it the request:
//!  the request's own shapes,
//!  the constants that name where the child reads its record and where it changes to,
//!  the bounded wait on a descriptor that the parent's read of the child's line
//!  and a planted hold both use,
//!  the two places a control can hold a child,
//!  the session the child starts,
//!  the directory outside the clone it changes to,
//!  the hang-up it ignores,
//!  the claim it takes over,
//!  the act it makes,
//!  and the answer it files when a step stopped it.
//! Why:
//!  The parent builds the request and the child reads it,
//!  so the shapes and the act are one subject of their own,
//!  and `the_detached_child.rs` reached the linter's code-line limit with both in it
//!  (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`).
//!  A folder's files may not use each other in a loop,
//!  so the shapes stand beside the child's act and the parent names them from here.
//!  The parent's own fork,
//!  its bound on the child's line,
//!  and the reading of that line stay in `the_detached_child.rs`,
//!  and what a control plants is `the_holds_a_control_plants_for_the_child.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = detach(handed, rereadThePlan, (request) => makeTheAct(request));
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
};
use crate::converting_the_main_checkout::single_owner_claim::take_claim_over;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::{
    CallerIdentity,
    the_requester_of_this_process,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::{
    FilingRefusal,
    TheActsAnswer,
    file_the_receipt,
    write_the_lines,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::removal_progress_file::ProgressFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_line_the_child_says_its_session_in::{
    close,
    end_now,
    says_what_stopped_it,
    writes_the_session_it_started,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_recorded_set_a_forced_act_may_end::RecordedAncestry;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::fd::RawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;
use std::time::Instant;

/// What:
///  The hold one control planted for this thread's child,
///  which the child reads here and a release build never fills in.
/// Why:
///  The cell is a control's and lives in `the_holds_a_control_plants_for_the_child.rs`,
///  and this file reads it at the one place a child asks whether to wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { THE_HOLD_A_CONTROL_PLANTS } from './the_holds_a_control_plants_for_the_child.js';
/// ```
#[cfg(test)]
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holds_a_control_plants_for_the_child::THE_HOLD_A_CONTROL_PLANTS;

// What:     the directory the child changes to, and the one line it writes before it acts.
// Why:      each is a word this module's callers and controls read back, so each is written once.
//
// In TS you'd write (pseudocode):
// ```ts
// const THE_OUTSIDE_DIRECTORY = '/';
// const THE_SESSION_LINE = 'session';
// ```

/// The tree the kernel's process records are read under.
/// Why:
///  The child reads its own record through it,
///  and the command reads its own through the same value before it forks,
///  so one name says where both reads look.
pub(crate) const THE_RECORDS_ROOT: &str = "/proc";

/// The directory the detached child changes to,
/// which is outside every clone because it is the root of the file system.
/// Why:
///  The design asks for "a directory outside the clone" and names no path;
///  the round that measured the detach changed to `/` and kept working
///  (`keep/arm-session-death.log`,
///  `cwd=/`),
///  and no worktree clone can stand at a mount's own root,
///  so `/` is outside every clone this wrapper makes.
pub(crate) const THE_OUTSIDE_DIRECTORY: &str = "/";

/// What:
///  The word the child's failure line carries when the slot's claim had already gone to another command.
/// Why:
///  The line's step is read as one word,
///  and a person reading the refusal must be able to tell this stop from a call the kernel refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CLAIM_STEP = 'claim';
/// ```
pub(crate) const THE_CLAIM_STEP: &str = "claim";

/// What:
///  The plan the removal wrote before it forked,
///  named by the folder its file is in and the clone whose GUID names the file.
/// Why:
///  The child "rereads the plan it was handed"
///  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
///  "Round 7"),
///  because the parent's copy is a memory the fork copied and the file is what stands after the parent is gone:
///  so the request carries where the file is and never its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlanToReread = { commonDir: string; dataset: { fileName(): string } };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct ThePlanToReread<'a> {
    /// The checkout whose plans folder holds the file.
    pub(crate) common_dir: &'a Path,
    /// The clone whose GUID names the file.
    pub(crate) dataset: DatasetGuid,
}

/// What:
///  Everything the parent hands the child:
///  what it recorded of the caller's session and ancestors,
///  the plan to reread,
///  the two files a person reads afterwards,
///  the identity the command read of itself before it forked,
///  and the directory to change to.
/// Why:
///  The child is a copy of the parent's memory,
///  so the request is the one value that says what the act is about,
///  and a control builds the same value over fixture files to hold what the child does.
///  The command's own identity travels because the parent's record is the one read that stops
///  answering once the command exits:
///  the child records itself as the requester and the command as its parent,
///  and only the command's start time had to be read while the command still lived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHandedRequest = { ancestry; plan; receipts; progress; command; outside: string };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct TheHandedRequest<'a> {
    /// The session and ancestors the act may end.
    pub(crate) ancestry: &'a RecordedAncestry,
    /// The plan the child rereads.
    pub(crate) plan: ThePlanToReread<'a>,
    /// The two files the child files its answer and its own lines in,
    /// and the request its answer names.
    pub(crate) trace: TheForcedActsTrace<'a>,
    /// The progress file the act's stages are written in.
    /// It stands beside the handler's receipts in a folder root owns,
    /// so an account's own child that cannot write there goes on with the two files of `trace` alone.
    pub(crate) progress: &'a ProgressFile,
    /// The command's own identity,
    /// read before the fork,
    /// which carries the request's nonce and the boot the writing runs in.
    pub(crate) command: &'a CallerIdentity,
    /// The directory the child changes to.
    pub(crate) outside: &'a Path,
    /// The claim the command holds on the slot,
    /// which the child takes over before it acts.
    pub(crate) claim: &'a TheClaimTheChildTakesOver,
}

/// What:
///  What the child holds when it makes the act:
///  the request it was handed,
///  the identity it recorded itself by,
///  and the plan it reread.
/// Why:
///  The act's caller must not be able to act on the parent's copy of the plan,
///  and it must not be able to name a requester other than the process that will run until the act's last step,
///  so both arrive as values the child made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheChildsRequest<Plan> = { handed; requester: CallerIdentity; plan: Plan };
/// ```
#[derive(Debug)]
pub(crate) struct TheChildsRequest<'a, Plan> {
    /// What the parent handed the child.
    pub(crate) handed: &'a TheHandedRequest<'a>,
    /// The child's own identity,
    /// which is what the request records.
    pub(crate) requester: CallerIdentity,
    /// The plan the child reread from its file.
    pub(crate) plan: Plan,
}

/// What:
///  The plan reread the child makes before it acts.
/// Why:
///  The detach takes a named value,
///  and a closure implementing this trait still answers for a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RereadsThePlan<Plan> { reread(plan): Result<Plan, string> }
/// ```
pub(crate) trait RereadsThePlan<Plan> {
    /// Reread the plan the request names.
    fn reread(
        self,
        plan: &ThePlanToReread<'_>,
    ) -> Result<Plan, String>;
}

impl<F, Plan> RereadsThePlan<Plan> for F
where
    F: for<'a, 'b> FnOnce(&'a ThePlanToReread<'b>) -> Result<Plan, String>,
{
    fn reread(
        self,
        plan: &ThePlanToReread<'_>,
    ) -> Result<Plan, String> {
        return self(plan);
    }
}

/// What:
///  The act the child makes on its reread request.
/// Why:
///  The detach takes a named value,
///  and a closure implementing this trait still answers for a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ActsOnTheChildsRequest<Plan> { act(request): [TheActsAnswer, string[]] }
/// ```
pub(crate) trait ActsOnTheChildsRequest<Plan> {
    /// Make the act on the request the child holds.
    fn act(
        self,
        request: &TheChildsRequest<'_, Plan>,
    ) -> (TheActsAnswer, Vec<String>);
}

impl<F, Plan> ActsOnTheChildsRequest<Plan> for F
where
    F: for<'a, 'b> FnOnce(&'a TheChildsRequest<'b, Plan>) -> (TheActsAnswer, Vec<String>),
{
    fn act(
        self,
        request: &TheChildsRequest<'_, Plan>,
    ) -> (TheActsAnswer, Vec<String>) {
        return self(request);
    }
}

/// What:
///  Wait until the child's line can be read,
///  but no longer than the bound the caller gives,
///  and answer whether it can.
/// Why:
///  The parent's read of that line is the one wait a person's terminal and the slot's claim sit behind,
///  so it ends at the bound even when the child never writes;
///  `poll` answers readiness of either the bytes or the end of the pipe,
///  so a child that ended without saying anything is read as the empty line it wrote.
/// Gotcha:
///  readiness is the news that the first byte is there and not that the whole line is,
///  and the read that follows waits for the rest of what the child wrote:
///  a line inside one pipe write arrives whole,
///  and one the pipe split waits only for the child's next write,
///  which the room the pipe still holds lets it make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineCanBeReadWithin(readEnd: number, within: number): boolean
/// ```
pub(super) fn the_line_can_be_read_within(
    read_end: RawFd,
    within: Duration,
) -> std::io::Result<bool> {
    let deadline: Instant = Instant::now() + within;
    loop {
        // What: what is left of the bound, which is a `Duration` and never a negative one.
        // Why:  the kernel takes whole milliseconds, so a bound that has run out ends the wait here rather than in
        //  a call that would wait for the next millisecond.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = deadline - now; if (left <= 0) return false;
        // ```
        let left: Duration = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(false);
        }
        // What: the milliseconds `poll` is given, which is the rest of the bound.
        // Why:  `poll` takes whole milliseconds and reads `-1` as "no bound at all", so the wait never asks for one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const milliseconds = Math.max(1, Math.min(2 ** 31 - 1, Math.ceil(left)));
        // ```
        let milliseconds: libc::c_int =
            libc::c_int::try_from(left.as_millis().max(1)).unwrap_or(libc::c_int::MAX);
        // What: the one descriptor this call watches for bytes, which is the parent's reading end of the pipe.
        // Why:  `poll` is told which events to watch and writes the ones that happened into `revents`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const watched: { fd: number; events: number; revents: number } = { fd: readEnd, events: POLLIN, revents: 0 };
        // ```
        let mut watched: libc::pollfd = libc::pollfd {
            fd: read_end,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `watched` is one initialised `pollfd` this call owns, the call writes only its `revents` field, and
        //  the timeout is the millisecond count computed from this call's own deadline.
        let ready: libc::c_int = unsafe { libc::poll(&mut watched, 1, milliseconds) };
        if ready > 0 {
            return Ok(true);
        }
        if ready == 0 {
            return Ok(false);
        }
        // What: the error `poll` answered, which a signal's arrival interrupts without anything having failed.
        // Why:  an interrupted wait asks again for what is left of its own bound, and any other error is a read this
        //  caller must be told about rather than one it reads as a child that said nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = lastError(); if (error !== EINTR) throw error;
        // ```
        let error: std::io::Error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

/// What:
///  The hold a control planted for the child this thread forks,
///  or nothing.
/// Why:
///  One read is what the child asks and what a release build answers nothing to,
///  so no release line holds a wait a person did not ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHoldAControlPlanted(): APlantedHold | undefined
/// ```
fn the_hold_a_control_planted() -> Option<(PathBuf, RawFd, RawFd, Duration, bool)> {
    #[cfg(test)]
    return THE_HOLD_A_CONTROL_PLANTS.with(|planted| return planted.borrow().clone());
    // A build that is not a test has no hold to read, and the child begins the act at once.
    #[cfg(not(test))]
    return None;
}

/// What:
///  Hold this child where a control planted a hold for the place the child is at,
///  and do nothing where it planted none or planted it for the other place.
/// Why:
///  A control of the parent's bound needs a child that says nothing for longer than that bound,
///  and the child is the only process that can say which one it is once the parent has given up on it:
///  it writes its own process number into the file the control named,
///  then waits until the control closes the writing end of the descriptor it planted,
///  or the span passes.
///  A release build plants no hold,
///  so the child goes on at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdTheChildIfAControlPlantedAHoldHere(afterTheClaim: boolean): void {
///   const planted = theHoldAControlPlanted();
///   if (planted === undefined || planted[4] !== afterTheClaim) return;
///   write(planted[0], String(getpid()));
///   close(planted[2]);
///   waitForBytes(planted[1], planted[3]);
/// }
/// ```
fn hold_the_child_if_a_control_planted_a_hold_here(after_the_claim: bool) {
    // What: the planted hold taken apart into its five facts, or an early return where nothing was planted.
    // Why:  `let Some(..) = .. else { return }` is the early return for a missing value that this file already uses
    //  (`write_the_threads_at_the_fork`), and a release build always answers `None`, so it returns here at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planted = theHoldAControlPlanted(); if (planted === undefined) return;
    // const [numberFile, heldOn, release, span, plantedAfterTheClaim] = planted;
    // ```
    let Some((number_file, held_on, release, span, planted_after_the_claim)) =
        the_hold_a_control_planted()
    else {
        return;
    };
    // The hold stands at the other place, so this place goes on without it.
    if planted_after_the_claim != after_the_claim {
        return;
    }
    let _written: std::io::Result<()> =
        std::fs::write(number_file.as_path(), format!("{}\n", std::process::id()));
    // What: this child's own copy of the writing end, closed so that the control's close is the
    //       only one left and its own wait ends then.
    // Why:  a fork copies the whole descriptor table, so a copy left here keeps the pipe readable-for-writing and
    //  the child would wait out the whole span instead of the bound the control spent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // close(release);
    // ```
    close(release);
    let _held: std::io::Result<bool> = the_line_can_be_read_within(held_on, span);
}

/// What:
///  The four calls the child makes before it acts,
///  the line it writes to its parent,
///  and then the act itself.
/// Why:
///  `setsid` is here and not in the parent because a process group leader cannot make a session,
///  and the three calls after it are what makes the child independent of the terminal that is about to die.
/// Gotcha:
///  This function never returns:
///  a child that returned would run a second copy of the act's caller,
///  so every path ends in `_exit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makesItsOwnSession(handed, report, reread, act): never;
/// ```
pub(super) fn makes_its_own_session<Plan, Reread, Act>(
    handed: &TheHandedRequest<'_>,
    report: RawFd,
    reread: Reread,
    act: Act,
) -> !
where
    Reread: RereadsThePlan<Plan>,
    Act: ActsOnTheChildsRequest<Plan>,
{
    // SAFETY: `setsid` takes no argument and touches no memory of this process.
    let session: libc::pid_t = unsafe { libc::setsid() };
    if session < 0 {
        says_what_stopped_it(
            report,
            "setsid",
            std::io::Error::last_os_error().raw_os_error(),
        );
        end_now(1);
    }
    let outside: std::ffi::CString =
        match std::ffi::CString::new(handed.outside.as_os_str().as_encoded_bytes()) {
            Ok(text) => text,
            Err(_error) => {
                says_what_stopped_it(report, "CString::new", Some(libc::EINVAL));
                end_now(1);
            }
        };
    // SAFETY: the bytes are this call's own NUL-terminated copy of the directory's name.
    if unsafe { libc::chdir(outside.as_ptr()) } != 0 {
        says_what_stopped_it(
            report,
            "chdir",
            std::io::Error::last_os_error().raw_os_error(),
        );
        end_now(1);
    }
    // SAFETY: `signal` takes a signal number and a disposition and touches no memory of ours.
    let _ignored: libc::sighandler_t = unsafe { libc::signal(libc::SIGHUP, libc::SIG_IGN) };
    // What: the place before the claim's takeover, where a control may have planted a hold.
    // Why:  a control of the parent's bound needs a child that says nothing for longer than that bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holdTheChildIfAControlPlantedAHoldHere({ afterTheClaim: false });
    // ```
    hold_the_child_if_a_control_planted_a_hold_here(false);
    // What: the slot's claim taken over from the command that forked this child, before the act and
    //       before the parent is told anything.
    // Why:  the command ends before the act does, so a claim naming it would say the slot is free
    //  while this child still destroys; and a claim another command took after the fork means two
    //  writers, so the child stops rather than acting beside it (the alpha.58 read's finding 4).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { takeClaimOver(claim.file, claim.prefix, nowIso()); } catch { sayFailed(report, 'claim', undefined); endNow(1); }
    // ```
    if let Some(directory) = handed.claim.file.parent()
        && let Err(_refused) = take_claim_over(
            directory,
            handed.claim.prefix.as_os_str(),
            handed.claim.file.as_path(),
            now_iso().as_str(),
        )
    {
        says_what_stopped_it(report, THE_CLAIM_STEP, None);
        end_now(1);
    }
    // What: the place after the claim's takeover and before the line, where a control may have planted a hold.
    // Why:  a child that has renamed its own record over the claim and is slow to say so is the state the parent's
    //  bound must leave the claim to (issue 6899), and only a hold at this place makes a control reach it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holdTheChildIfAControlPlantedAHoldHere({ afterTheClaim: true });
    // ```
    hold_the_child_if_a_control_planted_a_hold_here(true);
    writes_the_session_it_started(report);
    close(report);
    let (answer, lines): (TheActsAnswer, Vec<String>) = makes_the_act(handed, reread, act);
    // What: the act's own lines and its answer filed where the account that typed the command owns the folder.
    // Why:  the receipt's folder the mount handler writes is root's,
    //  so a child of the account could not file there and its answer was dropped;
    //  the lines are filed first, so an answer that stands always has the lines that explain it
    //  (the alpha.58 read's finding 5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fileTheLines(handed.trace.lines, lines);
    // fileTheAnswer(handed.trace.receipt, answer);
    // endNow(answer.outcome === 'done' ? 0 : 1);
    // ```
    let _lines_filed: Result<(), String> = write_the_lines(handed.trace.lines, lines.as_slice());
    let _filed: Result<(), FilingRefusal> = file_the_receipt(handed.trace, &answer);
    end_now(if answer.outcome == ReceiptOutcome::Done {
        0
    } else {
        1
    });
}

/// What:
///  Reread the plan,
///  record this child as the requester,
///  publish the act's first stage,
///  and make the act.
/// Why:
///  The order is the design's:
///  the plan is reread before anything acts on it,
///  the requester the property names is the process that will run until the act's last step,
///  and the first stage is published before the act reads anything so a person watching the
///  folder sees which stage it reached.
///  A step that refuses files the receipt with what stopped it and makes no act.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makesTheAct(handed, reread, act): TheActsAnswer;   // refused steps answer 'failed'
/// ```
fn makes_the_act<Plan, Reread, Act>(
    handed: &TheHandedRequest<'_>,
    reread: Reread,
    act: Act,
) -> (TheActsAnswer, Vec<String>)
where
    Reread: RereadsThePlan<Plan>,
    Act: ActsOnTheChildsRequest<Plan>,
{
    let plan: Plan = match reread.reread(&handed.plan) {
        Ok(plan) => plan,
        // What: a plan the child could not reread is a read the act could not make, which is the design's
        //       `holder-blind`.
        // Why:  the receipt's grammar refuses a failed answer that names no step, and the act's own vocabulary is
        //       round 9's, so this takes the nearest word the design already gives rather than a new one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return whatTheChildCouldNotDo(handed, RefusalWord.HolderBlind, None);
        // ```
        Err(_said) => {
            return what_the_child_could_not_do(handed, RefusalWord::HolderBlind, None);
        }
    };
    // SAFETY: `getpid` takes no argument and reads one number.
    let number: i32 = unsafe { libc::getpid() };
    let requester: CallerIdentity = match the_requester_of_this_process(
        handed.command.nonce.clone(),
        Path::new(THE_RECORDS_ROOT),
        number,
    ) {
        // What: the child's own number and start time, and the command as the parent the property records.
        // Why:  the child's own recorded parent stops answering the moment the command exits, and the start time that
        //  proves the number is the command's was read while the command lived.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { pid: own.pid, started: own.started, parent: handed.command.pid, parentStarted: handed.command.started }
        // ```
        Ok(own) => CallerIdentity {
            nonce: handed.command.nonce.clone(),
            pid: own.pid,
            started: own.started,
            parent: handed.command.pid,
            parent_started: handed.command.started,
            boot: own.boot,
        },
        // What: a requester the kernel no longer answers for is the design's `caller-gone`.
        // Why:  the property must name a live process, and a removal whose requester cannot be proved is the state
        //       that word already describes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return whatTheChildCouldNotDo(handed, RefusalWord.CallerGone, None);
        // ```
        Err(_refusal) => {
            return what_the_child_could_not_do(handed, RefusalWord::CallerGone, None);
        }
    };
    // What: the act's first stage and the heartbeat that keeps it moving, which ends with this value.
    // Why:  the wrapper that would have watched the file is gone, so the file is a person's and a later command's,
    //  and a stage that never moved again would read as an act that stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writing = handed.progress.answering(handed.command.nonce.clone()).begin();
    // ```
    let writing: Option<
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_progress_file_writes::ProgressWriting,
    > = match handed
        .progress
        .answering(handed.command.nonce.clone())
        .begin()
    {
        Ok(writing) => Some(writing),
        // What: a progress file that cannot be written leaves the two files `handed.trace` names as the act's only
        //       traces, and the act goes on: the file is a watcher's and never the answer's authority.
        // Why:  the progress file stands in the folder root owns, so an account's own child cannot write it, and a
        //       child that stopped here would answer nothing at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(_refusal) => None,
        // ```
        Err(_refusal) => None,
    };
    let answer: (TheActsAnswer, Vec<String>) = act.act(&TheChildsRequest {
        handed,
        requester,
        plan,
    });
    if let Some(still_running) = writing {
        let _finished = still_running.finish();
    }
    return answer;
}

/// What:
///  File the receipt for a step of the child that could not go on,
///  and answer what the child's own answer then is.
/// Why:
///  A child that stopped before the act has no other trace:
///  the parent has returned,
///  the terminal the command was started from may be gone,
///  and the receipt is the one file a person reads afterwards.
///  The receipt's grammar refuses a failed answer that names no step,
///  so each step names the word the design already gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheChildCouldNotDo(handed, word, errno): TheActsAnswer;   // filed here
/// ```
fn what_the_child_could_not_do(
    handed: &TheHandedRequest<'_>,
    word: RefusalWord,
    errno: Option<i32>,
) -> (TheActsAnswer, Vec<String>) {
    // What: the answer of a child that stopped before it had a request, named by the step's own word.
    // Why:  the receipt's grammar refuses a failed answer that names no step,
    //  and the request it names is the plan's own nonce so the next command matches it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = { outcome: 'failed', failedStep: word, errno };
    // ```
    let nonce: RequestNonce = match RequestNonce::parse(handed.trace.nonce) {
        Ok(nonce) => nonce,
        Err(_refusal) => handed.command.nonce.clone(),
    };
    let answer: TheActsAnswer = TheActsAnswer {
        dataset: handed.plan.dataset,
        nonce,
        outcome: ReceiptOutcome::Failed,
        failed_step: Some(word),
        errno,
    };
    // What: the line that says which step stopped the child before it acted, filed beside the answer.
    // Why:  the answer names one bounded word,
    //  and a person reading the lines learns which step it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = [`the forced act's child stopped before it acted, at the step \`${word.word()}\``];
    // ```
    let lines: Vec<String> = vec![format!(
        "the forced act's child stopped before it acted, at the step `{}`",
        word.word()
    )];
    let _filed = write_the_lines(handed.trace.lines, lines.as_slice());
    let _answer_filed = file_the_receipt(handed.trace, &answer);
    return (answer, lines);
}
