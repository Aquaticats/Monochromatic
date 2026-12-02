//! What:
//!  The child that takes a forced act out of the session of the command that asked for it:
//!  the one line it and its parent speak through a pipe,
//!  with the bound the parent waits for that line under,
//!  the fork,
//!  the session it starts,
//!  the directory outside the clone it changes to,
//!  the hang-up signal it ignores,
//!  the identity it records itself by,
//!  the plan it rereads,
//!  and the two files it files its answer and its own lines in,
//!  which are the traces a person reads once the shell is gone.
//! Why:
//!  The project's fifth answer of 2026-11-28,
//!  "Detach first",
//!  says the removal "forks;
//!  the child starts its own session,
//!  changes to a directory outside the clone,
//!  ignores SIGHUP,
//!  records itself as the requester and makes the act;
//!  the parent exits"
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The removal detaches itself before it ends its own session").
//!  What the act ends may be a process of the session it was started from,
//!  one of its ancestors,
//!  or a task of the unit that asked,
//!  so the process that ends them must sit in none of them:
//!  `setsid(2)` makes the caller the leader of a new session and of a new process group,
//!  its session and group numbers both its own process number,
//!  and "The calling process will be the only process in the new process group and in the new
//!  session."
//!  The same page refuses the call from a process group leader ("EPERM ... Thus,
//!  in particular,
//!  setsid() fails if the calling process is already a process group leader")
//!  and gives the way that always works:
//!  "call fork(2) and have the parent _exit(3),
//!  while the child (which by definition can't be a
//!  process group leader) calls setsid()".
//!  A new session "has no controlling terminal" (`setsid(2)`),
//!  and a controlling terminal is established only "when the session leader first opens a
//!  terminal" (`credentials(7)`),
//!  so no terminal hang-up has a claim on the child;
//!  the ignored hang-up is the second wall for a call that opens one anyway,
//!  because `SIGHUP`'s default action is to terminate the process (`signal(7)`) and a child
//!  "inherits a copy of its parent's signal dispositions" (`signal(7)`).
//!  The fork itself is `fork(2)`'s:
//!  the child's parent is the command,
//!  its memory and its descriptor table are copies,
//!  its number is its own and names no process group and no session that existed before it.
//!  What travels with the request is `RecordedAncestry`:
//!  the session leader and every ancestor of the command,
//!  each by process number and start time,
//!  so the number the kernel gave that process once is never taken for it again
//!  (`/proc/<pid>/stat`'s field 22,
//!  which the record reader in this folder already parses).
//!  Gotcha:
//!  `fork(2)` says that after a fork in a multithreaded program "the child can safely call only
//!  async-signal-safe functions ... until such time as it calls execve(2)",
//!  and this child runs the act without an exec,
//!  exactly as this crate's other forked act does (`mount_namespace_child.rs`,
//!  which forks for `setns` and runs the act there).
//!  A round that can make the child an `execve` of the wrapper owes that change;
//!  until then the four calls below are the async-signal-safe ones the page allows and the act
//!  after them is the risk the crate already carries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = detach(handed, rereadThePlan, (request) => makeTheAct(request));   // the parent's handle
//! // the line it says that handle through, and the handle itself, are `the_line_the_child_says_its_session_in.rs`'s
//! ```

use crate::foundation::iso_time::now_iso;
use crate::foundation::the_holders_a_forced_removal_hands_over::TheClaimTheChildTakesOver;
use crate::foundation::the_holders_a_forced_removal_hands_over::TheForcedActsTrace;
use crate::single_owner_claim::take_claim_over;
use crate::worktree_clone_forced_removal::caller_property::{
    CallerIdentity,
    the_requester_of_this_process,
};
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::forced_receipt::{
    FilingRefusal,
    TheActsAnswer,
    file_the_receipt,
    write_the_lines,
};
use crate::worktree_clone_forced_removal::forced_removal_words::RefusalWord;
use crate::worktree_clone_forced_removal::removal_progress_file::ProgressFile;
use crate::worktree_clone_forced_removal::the_childs_report::ChildRefusal;
use crate::worktree_clone_forced_removal::the_line_the_child_says_its_session_in::{
    THE_CHILD_STOPPED_STEP,
    TheDetachedChild,
    close,
    end_now,
    read_one_line,
    read_the_session_line,
    says_what_stopped_it,
    writes_the_session_it_started,
};
use crate::worktree_clone_forced_removal::the_recorded_set_a_forced_act_may_end::RecordedAncestry;
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
use std::os::fd::RawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;
use std::time::Instant;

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
///  The word the child's failure line carries when the slot's claim had already gone to another
///  command.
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
///  The step the parent's refusal names when the child said nothing.
///  The bound it says nothing within is the one the read of its line runs under.
/// Why:
///  A person reading the refusal must tell a child that was still working from one a call stopped before
///  it had a request to answer,
///  and the two are told apart by the step:
///  this one is the wait itself and not a call that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NOTHING_SAID_STEP = 'the wait for the line the child says its session in';
/// ```
pub(crate) const THE_NOTHING_SAID_STEP: &str =
    "the wait for the line the child says its session in";

/// What:
///  Why `detach` answered no session,
///  and what that leaves of the act.
/// Why:
///  A caller must tell a refusal after which no act follows from one after which the act may be running,
///  because the first says nothing was ended and leaves the slot's claim to the command,
///  and the second may not say that and must leave the claim to the child
///  (issue 6899):
///  the difference is made here,
///  where the position of the refusal (before the fork or after it) is known,
///  and never read back from the words of a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDetachRefused = { kind: 'no-act-follows'; refusal: ChildRefusal } | { kind: 'the-act-may-be-running'; refusal: ChildRefusal };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum TheDetachRefused {
    /// No child was made,
    /// or the child said that a call stopped it before it acted:
    /// nothing was ended and the command's claim on the slot stands as its own.
    NoActFollows(ChildRefusal),
    /// A child was made,
    /// and what it said (or did not say) does not prove that it did not go on:
    /// the act may be running and the slot's claim is left to the child.
    TheActMayBeRunning(ChildRefusal),
}

/// What:
///  The plan the removal wrote before it forked,
///  named by the folder its file is in and the clone whose GUID names the file.
/// Why:
///  The child "rereads the plan it was handed"
///  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
///  "Round 7"),
///  because the parent's copy is a memory the fork copied and the file is what stands after the
///  parent is gone:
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
///  and it must not be able to name a requester other than the process that will run until the
///  act's last step,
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
fn the_line_can_be_read_within(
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

// What:
//  The hold a control plants where a held allocator lock or a slow flush to disk would stop the child
//  before it says which session it started:
//  the file the held child writes its own process number into,
//  the descriptor it waits on for bytes that have not come,
//  the writing end it closes so that the control's close is what ends its hold,
//  the longest it waits,
//  and whether it waits before the child takes the slot's claim over or after;
//  a release build holds none of it.
// Why:
//  The defect the parent's own bound answers is a child that says nothing because the claim's
//  takeover is stuck,
//  and a child that has taken the claim over and is slow to say so (issue 6899) is the same bound met a step later,
//  and a held allocator lock or a slow flush cannot be produced on demand on this machine,
//  so a control plants the wait that fault would cost and names where the child writes the number
//  the control ends it by.
//  The hold is a descriptor and not a clock because the fault it stands for ends when something else
//  moves: closing the writing end of the control's own pipe ends the hold at once,
//  which is the shape `start_probe/probe_worker.rs` holds a step with,
//  and a wait on a clock would be a pause no one else can end.
//  Nothing in the parent's own memory can tell the child to go on:
//  its copy was taken at the fork,
//  so the hold's end travels through the descriptor or the span.
// Gotcha:
//  The child inherits a copy of the whole descriptor table, the writing end included,
//  so the child closes that copy itself and the control's close is then the only one left:
//  without that, the pipe keeps a writer and the child waits out the whole span.
//  The child writes its number with the file calls this build always had,
//  which allocate,
//  and a child forked from a multi-threaded process may wait on a lock a thread of the parent held:
//  that is the fault this hold stands in for,
//  and a control that meets it reads the parent's own bound answering rather than the child's number.
//
// Why the hold is a `RefCell` and not a `Cell`:
//  the number and the span are not `Copy`,
//  and a `Cell` answers only what it can copy out.
//
// In TS you'd write (pseudocode):
// ```ts
// const planted = theHoldAControlPlanted(); // undefined in a release build
// if (planted !== undefined) {
//   write(planted[0], String(getpid()));
//   close(planted[2]);
//   waitForBytes(planted[1], planted[3]);
// }
// ```
#[cfg(test)]
thread_local! {
    /// The hold one control planted for this thread's child,
    /// or nothing.
    static THE_HOLD_A_CONTROL_PLANTS: std::cell::RefCell<Option<APlantedHold>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
///  One planted hold carries five facts.
///  The child reads the file it writes its own process number into first,
///  then the descriptor it waits on,
///  then the writing end it closes,
///  then the longest it waits,
///  and last whether it waits after it has taken the slot's claim over (`true`) or before (`false`).
/// Why:
///  One name is what the child destructures.
///  The five facts cannot drift apart between the control that plants them
///  and the child that waits on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type APlantedHold = [numberFile: string, heldOn: number, release: number, span: number, afterTheClaim: boolean];
/// ```
#[cfg(test)]
type APlantedHold = (PathBuf, RawFd, RawFd, Duration, bool);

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
///  The hold a control plants for the child of its own thread,
///  put back when this value goes.
/// Why:
///  A guard puts the hold back however the control ends,
///  so a failed assertion does not leave the next test's child held;
///  the hold travels across the fork,
///  and the number the held child writes is what the control ends it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planted = plantHold([numberFile, heldOn, release, span, afterTheClaim]); try { runTheControl() } finally { planted.restore() }
/// ```
#[cfg(test)]
pub(crate) struct AChildHeld {
    /// What the thread's hold was before this control planted one.
    before: Option<APlantedHold>,
}

/// What:
///  Hold this thread's next child until bytes reach `held_on` or `span` passes,
///  before it takes the slot's claim over (`after_the_claim` false)
///  or after it has taken it and before it says which session it started (`after_the_claim` true),
///  and have it write its own process number into `number_file` first.
/// Why:
///  A control of the parent's bound needs a child that says nothing for longer than that bound,
///  and it must own that child before it makes any assertion;
///  closing `release` is what lets the child go on,
///  so a control spends its own bound and never the span it planted.
///  A claim file that names the child while the command's bound runs out is the state issue 6899 is about,
///  and a control reaches it only by a child that has made the rename and then stands still:
///  the number file's existence is the news that the rename was made,
///  so a control reads the claim only once it holds that number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aChildHeld(span: number, numberFile: string, heldOn: number, release: number, afterTheClaim: boolean): AChildHeld;
/// ```
#[cfg(test)]
pub(crate) fn a_child_held(
    span: Duration,
    number_file: &Path,
    held_on: RawFd,
    release: RawFd,
    after_the_claim: bool,
) -> AChildHeld {
    return AChildHeld {
        before: THE_HOLD_A_CONTROL_PLANTS.with(|planted| {
            return planted.replace(Some((
                number_file.to_path_buf(),
                held_on,
                release,
                span,
                after_the_claim,
            )));
        }),
    };
}

#[cfg(test)]
impl Drop for AChildHeld {
    /// Put the thread's hold back,
    /// which is the only thing this value does.
    fn drop(&mut self) {
        THE_HOLD_A_CONTROL_PLANTS.with(|planted| {
            let _put_back: Option<APlantedHold> = planted.replace(self.before.clone());
        });
    }
}

// What:
//  The file a control's reading of this process's threads at the fork is written into,
//  or nothing.
// Why:
//  `fork(2)` says that after a fork in a multithreaded program the child may call only async-signal-safe
//  functions until it calls `execve(2)`,
//  so how many threads this process has at the line of the fork is the whole fact that hazard is read from,
//  and no release build answers it.
//  One cell is what the fork reads and what a release build leaves empty,
//  so the read costs a release nothing at all.
//  The cell is a thread's own,
//  because the fork is made on the thread that called `detach`
//  and a control plants its reading there.
//
// In TS you'd write (pseudocode):
// ```ts
// let theFileAReadingGoesIn: string | undefined; // undefined in every build a person runs
// ```
#[cfg(test)]
thread_local! {
    /// The file one control's reading of the threads at the fork goes into,
    /// or nothing.
    static THE_FILE_A_READING_OF_THE_THREADS_GOES_IN: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
///  A control's reading of this process's threads at the fork,
///  put back when this value goes.
/// Why:
///  A guard puts the cell back however the control ends,
///  so a failed assertion does not leave the next removal of this thread writing a reading nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = aControlReadsTheThreadsAtTheFork(file); try { runTheRemoval() } finally { reading.restore() }
/// ```
#[cfg(test)]
pub(crate) struct AReadingOfTheThreadsAtTheFork {
    /// What the thread's cell held before this control planted a file.
    before: Option<PathBuf>,
}

/// What:
///  Write this process's threads into `into` at the line of the fork,
///  until the returned value goes.
/// Why:
///  The count at that line is what `fork(2)` and this module's own doc are about,
///  and nothing outside the process can read it at that moment:
///  the reading is taken there by the code that forks,
///  so a control reads what the fork really saw rather than what a process had a moment before or after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aControlReadsTheThreadsAtTheFork(into: string): AReadingOfTheThreadsAtTheFork;
/// ```
#[cfg(test)]
pub(crate) fn a_control_reads_the_threads_at_the_fork(
    into: &Path
) -> AReadingOfTheThreadsAtTheFork {
    return AReadingOfTheThreadsAtTheFork {
        before: THE_FILE_A_READING_OF_THE_THREADS_GOES_IN.with(|file| {
            return file.replace(Some(into.to_path_buf()));
        }),
    };
}

#[cfg(test)]
impl Drop for AReadingOfTheThreadsAtTheFork {
    /// Put the thread's cell back,
    /// which is the only thing this value does.
    fn drop(&mut self) {
        THE_FILE_A_READING_OF_THE_THREADS_GOES_IN.with(|file| {
            let _put_back: Option<PathBuf> = file.replace(self.before.clone());
        });
    }
}

/// What:
///  The names of the threads this process has now,
///  one per thread and sorted,
///  as the kernel lists them under `THE_RECORDS_ROOT`.
/// Why:
///  A name is what tells a worker of the process's runtime from the thread that writes its diagnostics from the
///  thread a control's own harness runs its test on,
///  which is the difference a reader of the count needs;
///  sorted,
///  because two readings of one process are compared and the kernel's order is its own business.
///  A thread that ended between the listing and the read of its own name is left out,
///  and the count a reading states is the number of names it holds,
///  so a reading never counts a thread it cannot name.
/// Gotcha:
///  The kernel cuts a name to fifteen bytes,
///  so a name read here is a prefix of the one its starter gave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfTheThreadsThisProcessHas(): string[] { return readdir(`/proc/self/task`).map((t) => read(`/proc/self/task/${t}/comm`).trim()).sort(); }
/// ```
#[cfg(test)]
pub(crate) fn the_threads_this_process_has() -> Vec<String> {
    let folder: PathBuf = Path::new(THE_RECORDS_ROOT).join("self").join("task");
    let listing: std::fs::ReadDir = match std::fs::read_dir(folder.as_path()) {
        Ok(listing) => listing,
        Err(_refused) => return Vec::new(),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in listing {
        let Ok(task) = entry else { continue };
        let comm: PathBuf = task.path().join("comm");
        // What: the kernel's own name of that thread, read through this crate's own plain read.
        // Why:  a file read that opens for reading waits for a writer a named pipe may never send, so the crate reads
        //  every file through `plain_file`'s open that does not block; the source guard refuses any other read in a
        //  release file, a build for a control included.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = readPlainText(`/proc/self/task/${task}/comm`); if (name !== undefined) names.push(name.trimEnd());
        // ```
        if let Ok(name) = crate::plain_file::read_plain_text(comm.as_path()) {
            names.push(String::from(name.trim_end()));
        }
    }
    names.sort();
    return names;
}

/// What:
///  Write this process's threads where the control's reading goes,
///  when a control planted a file and never in a release build.
/// Why:
///  The fork calls this on its way to `fork(2)`,
///  so a build that is not a test holds the call as nothing at all and pays no read of `/proc` for a fact only a
///  measurement asks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheThreadsAtTheFork(): void { const planted = theFileAReadingGoesIn; if (planted === undefined) return; writeFile(planted, names()); }
/// ```
#[cfg(test)]
fn write_the_threads_at_the_fork() {
    let planted: Option<PathBuf> = THE_FILE_A_READING_OF_THE_THREADS_GOES_IN.with(|file| {
        return file.borrow().clone();
    });
    let Some(at) = planted else { return };
    let names: Vec<String> = the_threads_this_process_has();
    let mut text: String = format!("count {}\n", names.len());
    for name in names {
        text.push_str(name.as_str());
        text.push('\n');
    }
    let _written: std::io::Result<()> = std::fs::write(at.as_path(), text);
}

/// What:
///  Fork one child that takes the act out of this command's session and makes it.
/// Why:
///  The parent's own session may be one the act ends,
///  so the act runs in a process that is in neither the recorded session nor the recorded
///  ancestry,
///  and the parent returns once the child has said which session it started,
///  or once the bound this crate's window constants give that line has passed.
///  The parent reads that line as news to print and never as a permission the child waits for:
///  the child says it before it makes the act,
///  a write nobody reads is dropped,
///  and nothing here ties the child's life to its parent's,
///  so a parent that never read the line leaves a child that makes the act alone
///  (`the_detached_child_tests.rs`,
///  `a_child_whose_parent_never_reads_its_line_still_makes_the_act`).
///  That is on purpose and not a limit:
///  the route's own act ends the session the command was started in,
///  so a child that stopped with its command could not make the act the command asked for.
///  The child rereads the plan from its file rather than reading the parent's copy,
///  records itself as the requester,
///  publishes the act's first stage and its heartbeat,
///  makes the act,
///  and files the receipt a person reads once the shell is gone.
///
/// # Errors
/// `TheDetachRefused::NoActFollows`:
/// the bounds were unset,
/// the pipe or the fork was refused,
/// or the child said that a call stopped it before it had a request to answer;
/// those are answers no act follows.
/// `TheDetachRefused::TheActMayBeRunning`:
/// every other answer,
/// which a child exists for and which does not prove that no act was made,
/// and a caller must read them as "the act may be running":
/// the child wrote a line this build cannot read as the session it started,
/// the child ended before it said which session it started,
/// the child said nothing within the bound the read runs under,
/// and the wait itself failed.
/// All of them are answered after the child has already gone on,
/// because the line is said before the act and a write nobody reads is dropped,
/// so a caller settles the slot by the receipt and the plan and never by this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = detach(handed, rereadThePlan, (request) => act(request));
/// ```
pub(crate) fn detach<Plan, Reread, Act>(
    handed: &TheHandedRequest<'_>,
    reread: Reread,
    act: Act,
) -> Result<TheDetachedChild, TheDetachRefused>
where
    Reread: FnOnce(&ThePlanToReread<'_>) -> Result<Plan, String>,
    Act: FnOnce(&TheChildsRequest<'_, Plan>) -> (TheActsAnswer, Vec<String>),
{
    // What: the bound the read of the child's line runs under, taken from the crate's own window constants before
    //       anything is forked.
    // Why:  a build that leaves one of them unset refuses the act rather than defaulting to a number no measurement
    //  supports (`forced_arm_numbers.rs`), and a refusal here comes before a child exists, so it ends nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = TimeoutWindow.ofTheConstants();   // a refusal when a build left one unset
    // ```
    let window: TimeoutWindow = match TimeoutWindow::of_the_constants() {
        Ok(window) => window,
        Err(refusal) => {
            return Err(TheDetachRefused::NoActFollows(ChildRefusal {
                calling: "TimeoutWindow::of_the_constants",
                errno: None,
                said: refusal.to_string(),
            }));
        }
    };
    let mut ends: [libc::c_int; 2] = [0; 2];
    // SAFETY: `ends` is a live two-element array the call fills with the two descriptors it makes.
    let piped: libc::c_int = unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) };
    if piped != 0 {
        return Err(TheDetachRefused::NoActFollows(ChildRefusal {
            calling: "pipe2",
            errno: std::io::Error::last_os_error().raw_os_error(),
            said: String::from("the pipe the child says which session it started through"),
        }));
    }
    let read_end: RawFd = ends[0];
    let write_end: RawFd = ends[1];
    // What: a control's reading of this process's threads at the line of the fork, and nothing in a release build.
    // Why:  the count here is what `fork(2)`'s rule about a multithreaded program is about, so a control reads it
    //  where the fork is made and not a moment before or after it; a release build holds no read and no cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheThreadsAtTheFork(); // nothing at all unless a control planted a file
    // ```
    #[cfg(test)]
    write_the_threads_at_the_fork();
    // SAFETY: `fork` takes no argument, and the child below runs its own copy of this process.
    let child: libc::pid_t = unsafe { libc::fork() };
    if child < 0 {
        close(read_end);
        close(write_end);
        return Err(TheDetachRefused::NoActFollows(ChildRefusal {
            calling: "fork",
            errno: std::io::Error::last_os_error().raw_os_error(),
            said: String::from("one child whose own session the act runs in"),
        }));
    }
    if child == 0 {
        close(read_end);
        makes_its_own_session(handed, write_end, reread, act);
    }
    close(write_end);
    // What: the parent's wait for the child's line, bounded by the crate's own give-up window, and the refusal it
    //       answers when the line does not come.
    // Why:  the child takes the slot's claim over before it says anything,
    //  and that step reads a folder, allocates and flushes to disk (the alpha.59 read's finding M8),
    //  so a held allocator lock or a slow flush would otherwise keep the command holding the terminal and the claim
    //  for as long as the fault lasts.
    //  The window is `TimeoutWindow::give_up`, which is `GIVE_UP_HEARTBEATS` whole heartbeat periods and the
    //  crate's own answer to "a process of this act has not moved for this long": four periods of the heartbeat
    //  sized from step 22's measured 853-millisecond sweep (`forced_arm_numbers.rs`,
    //  `doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`, "The values this measurement would support").
    //  What it does not cover: a flush that outlasts those four periods. The parent then answers this refusal,
    //  and the child goes on and files the receipt and the lines that say what it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theLineCanBeReadWithin(readEnd, window.giveUp())) { close(readEnd); throw new ChildRefusal(...); }
    // ```
    match the_line_can_be_read_within(read_end, window.give_up()) {
        Ok(true) => {}
        Ok(false) => {
            close(read_end);
            return Err(TheDetachRefused::TheActMayBeRunning(ChildRefusal {
                calling: THE_NOTHING_SAID_STEP,
                errno: None,
                said: format!(
                    "the child did not say which session it started within {} ms",
                    window.give_up().as_millis()
                ),
            }));
        }
        Err(error) => {
            close(read_end);
            return Err(TheDetachRefused::TheActMayBeRunning(ChildRefusal {
                calling: "poll",
                errno: error.raw_os_error(),
                said: String::from(
                    "the wait for the line the child says which session it started in",
                ),
            }));
        }
    }
    let said: Vec<u8> = read_one_line(read_end);
    close(read_end);
    return the_session_the_line_names(child, said.as_slice());
}

/// What:
///  Read the bytes the child wrote as the one line it says its session in,
///  and answer the session it names,
///  or the refusal and what that refusal leaves of the act.
/// Why:
///  Every answer here comes once a child exists,
///  so each leaves the act possibly running except the one the child itself wrote:
///  a line that says a call stopped it before it acted.
///  An empty line is a child that ended before it said anything,
///  and a line that is not text or not one this build reads is a child that said something else,
///  and neither proves that the child did not go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSessionTheLineNames(child: number, said: Uint8Array): TheDetachedChild;   // throws TheDetachRefused
/// ```
fn the_session_the_line_names(
    child: libc::pid_t,
    said: &[u8],
) -> Result<TheDetachedChild, TheDetachRefused> {
    let line: &str = match std::str::from_utf8(said) {
        Ok(line) => line,
        Err(_error) => {
            return Err(TheDetachRefused::TheActMayBeRunning(ChildRefusal {
                calling: "read",
                errno: None,
                said: String::from("the line the child wrote is not text"),
            }));
        }
    };
    // What: the refusal of a line this build reads, sorted by whether the child said that it stopped before it acted.
    // Why:  that is the one line after which no act follows, and its step's name is the one the line is read into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return readTheSessionLine(child, line); } catch (refusal) { throw refusal.calling === THE_CHILD_STOPPED_STEP ? noActFollows(refusal) : theActMayBeRunning(refusal); }
    // ```
    return read_the_session_line(child, line).map_err(|refusal| {
        if refusal.calling == THE_CHILD_STOPPED_STEP {
            return TheDetachRefused::NoActFollows(refusal);
        }
        return TheDetachRefused::TheActMayBeRunning(refusal);
    });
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
///  and the three calls after it are what makes the child independent of the terminal that is
///  about to die.
/// Gotcha:
///  This function never returns:
///  a child that returned would run a second copy of the act's caller,
///  so every path ends in `_exit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makesItsOwnSession(handed, report, reread, act): never;
/// ```
fn makes_its_own_session<Plan, Reread, Act>(
    handed: &TheHandedRequest<'_>,
    report: RawFd,
    reread: Reread,
    act: Act,
) -> !
where
    Reread: FnOnce(&ThePlanToReread<'_>) -> Result<Plan, String>,
    Act: FnOnce(&TheChildsRequest<'_, Plan>) -> (TheActsAnswer, Vec<String>),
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
    Reread: FnOnce(&ThePlanToReread<'_>) -> Result<Plan, String>,
    Act: FnOnce(&TheChildsRequest<'_, Plan>) -> (TheActsAnswer, Vec<String>),
{
    let plan: Plan = match reread(&handed.plan) {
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
    let writing: Option<crate::worktree_clone_forced_removal::ProgressWriting> = match handed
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
    let answer: (TheActsAnswer, Vec<String>) = act(&TheChildsRequest {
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

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_detached_child_tests.rs"]
mod tests;
