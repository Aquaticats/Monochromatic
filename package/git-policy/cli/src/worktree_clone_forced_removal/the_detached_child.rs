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
//!  What the child holds once the parent has handed it the request,
//!  and the act it makes there,
//!  are `the_acts_the_child_makes.rs`,
//!  which carries the request's own shapes and the constants the child reads by;
//!  what a control plants to hold a child is `the_holds_a_control_plants_for_the_child.rs`.
//!  This file is the parent's side of the fork:
//!  the two refusals it can answer,
//!  its bound on the line the child says its session in,
//!  the reading of that line,
//!  and the two readings a control takes of this process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = detach(handed, rereadThePlan, (request) => makeTheAct(request));   // the parent's handle
//! // the line it says that handle through, and the handle itself, are `the_line_the_child_says_its_session_in.rs`'s
//! ```

use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::forced_receipt::TheActsAnswer;
use crate::worktree_clone_forced_removal::the_childs_report::ChildRefusal;
use crate::worktree_clone_forced_removal::the_line_the_child_says_its_session_in::{
    THE_CHILD_STOPPED_STEP,
    TheDetachedChild,
    close,
    read_one_line,
    read_the_session_line,
};
use std::os::fd::RawFd;
/// What:
///  `Path` and `PathBuf` are read by the two readings a control takes of this process,
///  which a release build does not hold.
/// Why:
///  A path is what the listing of this process's threads is built from,
///  and that listing runs under `#[cfg(test)]` alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'node:path';   // only inside the gated half of the file
/// ```
#[cfg(test)]
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The request the parent hands the child,
///  the constants that name where the child reads and goes,
///  and the bounded wait on the child's line,
///  re-exported where every caller already names them.
/// Why:
///  These moved to `the_acts_the_child_makes.rs` as the child's own subject
///  (`AGENTS.md` rule `MXL`),
///  and three callers write the paths they wrote before:
///  `the_childs_act.rs`,
///  `the_holders_a_force_ends.rs`,
///  and the two test sidecars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { TheHandedRequest, TheChildsRequest, ThePlanToReread } from './the_acts_the_child_makes.js';
/// export { THE_OUTSIDE_DIRECTORY, THE_RECORDS_ROOT } from './the_acts_the_child_makes.js';
/// ```
pub(crate) use crate::worktree_clone_forced_removal::the_acts_the_child_makes::{
    THE_OUTSIDE_DIRECTORY,
    THE_RECORDS_ROOT,
    TheChildsRequest,
    TheHandedRequest,
    ThePlanToReread,
};

/// What:
///  The wait on the child's line and the child's own act,
///  which this file's fork calls,
///  named where the fork is written.
/// Why:
///  They moved to the child's own file and this file is their only caller,
///  so no caller's path changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makesItsOwnSession, theLineCanBeReadWithin } from './the_acts_the_child_makes.js';
/// ```
use crate::worktree_clone_forced_removal::the_acts_the_child_makes::{
    makes_its_own_session,
    the_line_can_be_read_within,
};

/// What:
///  The guard a control plants,
///  the call that plants it,
///  and the call that takes a reading of the threads at the fork,
///  re-exported where the controls of two folders already name them.
/// Why:
///  They moved to `the_holds_a_control_plants_for_the_child.rs` as one subject,
///  and the controls of two folders keep the paths they wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AChildHeld, aChildHeld, aControlReadsTheThreadsAtTheFork } from './the_holds_a_control_plants_for_the_child.js';
/// ```
#[cfg(test)]
pub(crate) use crate::worktree_clone_forced_removal::the_holds_a_control_plants_for_the_child::{
    AChildHeld,
    a_child_held,
    a_control_reads_the_threads_at_the_fork,
};

/// What:
///  The cell one control's reading of the threads at the fork goes into,
///  which the fork writes at its own line.
/// Why:
///  The cell is a control's and lives in `the_holds_a_control_plants_for_the_child.rs`,
///  so this file reads it under the same gate that declares it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { THE_FILE_A_READING_OF_THE_THREADS_GOES_IN } from './the_holds_a_control_plants_for_the_child.js';
/// ```
#[cfg(test)]
use crate::worktree_clone_forced_removal::the_holds_a_control_plants_for_the_child::THE_FILE_A_READING_OF_THE_THREADS_GOES_IN;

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
        if let Ok(name) = crate::foundation::plain_file::read_plain_text(comm.as_path()) {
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

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_detached_child_tests.rs"]
mod tests;
