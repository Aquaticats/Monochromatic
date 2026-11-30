//! What:
//!  Controls of the process layer on a machine that mounts nothing:
//!  a pipe pair carries a byte,
//!  a forked child ends in `_exit` and its status is the one it was given,
//!  and a process group of the child's own can be made and signalled.
//! Why:
//!  The mode's whole supervision rests on these calls,
//!  and a status the parent misreads would name the wrong ending in the record.
//!  The child of the group controls can end in no way but the parent's own
//!  close of the pipe it holds,
//!  so the ending the parent reads is the kill's and never the scheduler's
//!  choice between two runs that need nothing of each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pid = fork(); if (pid === 0) _exit(7); expect(waitBlocking(pid)).toEqual({ kind: 'exited', status: 7 });
//! ```

use super::super::probe_call_error::CallError;
use super::super::probe_child_prelude::exit_now;
use super::super::probe_pipe_lines::{
    read_one_blocking,
    write_all,
};
use super::{
    Exit,
    PipeEnds,
    fork,
    pipe_pair,
    raw,
    set_process_group,
    wait_blocking,
};
use crate::testing::test_process_owner::own_group_of_number;

/// What:
///  `const ENDED_BY_ITSELF: i32 = 0` is the status the child of this file's
///  controls ends with when the parent's close lets it run to its own end.
///  `i32` is the signed 32-bit integer a wait status's exit code and
///  `libc::_exit` both take (siblings: `u32`, `i64`).
/// Why:
///  The child states its own status once and the assertion reads the same
///  name,
///  so a status changed in one place is never asserted as another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDED_BY_ITSELF = 0;
/// ```
const ENDED_BY_ITSELF: i32 = 0;

/// What:
///  `fn the_child_waits_for_the_release(release: PipeEnds) -> !` is the
///  child's half of the group controls:
///  it closes this process's copy of the pipe's writing end,
///  waits on the reading end until the parent closes its own copy,
///  and ends with `ENDED_BY_ITSELF`.
///  `PipeEnds` is the pair of owned descriptors a pipe is (sibling: a
///  `RawFd` number, which owns nothing),
///  and `!` is the type of a call that never returns to its caller.
/// Why:
///  A child that needs nothing to finish would end whenever the scheduler
///  ran it next,
///  and the control would then read its exit status instead of the kill's
///  signal.
///  With the parent's copy the only writing end,
///  nothing can end this child but the parent's close,
///  and a child that outlived its parent's death reads the same end of file,
///  because that close is the kernel's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChildWaitsForTheRelease(release: { read: FileHandle; write: FileHandle }): never {
///   release.write.close();
///   release.read.read(1);
///   process.exit(ENDED_BY_ITSELF);
/// }
/// ```
fn the_child_waits_for_the_release(release: PipeEnds) -> ! {
    // What: `drop(release.write)` closes this process's copy of the writing
    //  end (TS closes a handle when nothing holds it any more).
    // Why: the parent's copy must be the pipe's only writing end, or this
    //  read would never see the end of file the parent's close means.
    drop(release.write);
    // What: `read_one_blocking` waits for one byte and answers the pipe's end
    //  as an error, which is the answer this child expects.
    // Why: the wait is the hold, so the child runs no line after it until the
    //  parent has closed its copy of the writing end.
    let _signalled: Result<u8, CallError> = read_one_blocking(raw(&release.read));
    exit_now(ENDED_BY_ITSELF)
}

/// A child forked here ends with the status it was given,
/// and its parent reads that status.
#[test]
fn a_forked_child_ends_with_its_status() {
    match fork().expect("the fork is made") {
        None => exit_now(7),
        Some(pid) => {
            assert_eq!(
                wait_blocking(pid),
                Ok(Exit::Exited {
                    status: 7
                })
            );
        }
    }
}

/// A pipe pair carries one byte between two descriptors.
#[test]
fn a_pipe_pair_carries_one_byte() {
    let ends = pipe_pair().expect("a pipe is made");
    write_all(raw(&ends.write), b"P").expect("the byte is written");
    assert_eq!(read_one_blocking(raw(&ends.read)), Ok(b'P'));
}

/// A child's own process group can be made from the parent's side,
/// and the ending of one killed group is a signal,
/// never an exit status.
///
/// The child ends in no other way than the kill:
/// it waits on a pipe whose only writing end is the parent's,
/// and the parent closes that end after it has killed the group.
/// So the end of file that would let the child exit with status 0 comes
/// after the kill,
/// and a kill that reached no child releases it to the exit status this
/// control's assertion then fails on,
/// rather than leaving it waiting for a signal no group sends.
#[test]
fn a_process_group_is_made_and_its_kill_is_a_signal() {
    let release: PipeEnds = pipe_pair().expect("the release pipe is made");
    match fork().expect("the fork is made") {
        None => the_child_waits_for_the_release(release),
        Some(pid) => {
            set_process_group(pid).expect("the group is made");
            // What: `u32::try_from(pid)` reads the process number (a signed
            //  `pid_t`) as the unsigned number the owner takes (siblings:
            //  `usize`, `u64`).
            // Why: the owner's list holds unsigned numbers, and a number too
            //  large for one is a defect this line reports here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const group = pid; // numbers have no width in TS
            // ```
            let group: u32 = u32::try_from(pid).expect("a pid fits a group number");
            // What: `own_group_of_number(group)` hands the number of the group
            //  this child leads to the test thread's owner.
            // Why: the owner kills that group however the test ends, a failing
            //  assertion included, as every other control's child is ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ownedGroups.push(group); // killed when the test thread ends
            // ```
            own_group_of_number(group);
            let killed: Result<(), CallError> = super::kill_process_group(pid);
            // What: `drop(release.write)` closes the parent's writing end (TS
            //  closes a handle when nothing holds it any more).
            // Why: this close is the only thing that lets a child the kill did
            //  not reach end, so the assertion below reads a status instead of
            //  waiting for ever on a signal nothing sends.
            drop(release.write);
            assert_eq!(killed, Ok(()));
            match wait_blocking(pid) {
                Ok(Exit::Signaled {
                    signal,
                }) => assert_eq!(signal, libc::SIGKILL),
                other => panic!("{other:?}"),
            }
        }
    }
}

/// A kill whose group holds only a child that has already ended is not an
/// error,
/// and the ending the parent reads is that child's own exit status.
///
/// The mode reaps the worker with `WNOHANG` and kills its group only after
/// that,
/// and both of its kills throw the answer away
/// (`start_probe/probe_mode.rs`,
/// `reap_now` and then `kill_process_group`),
/// so this order is the one the product keeps:
/// a kill that finds nothing to end must not fail,
/// and it leaves the ending the parent already read as it is.
/// The child's own ending is placed before the kill by a wait that reaps
/// nothing,
/// so no host's speed decides the answer.
#[test]
fn a_kill_after_the_child_ended_leaves_its_exit_status() {
    let release: PipeEnds = pipe_pair().expect("the release pipe is made");
    match fork().expect("the fork is made") {
        None => the_child_waits_for_the_release(release),
        Some(pid) => {
            set_process_group(pid).expect("the group is made");
            let group: u32 = u32::try_from(pid).expect("a pid fits a group number");
            own_group_of_number(group);
            // What: `drop(release.write)` releases the child, which then runs
            //  to its own end.
            // Why: the order this control is about needs the child ended
            //  before the kill.
            drop(release.write);
            // What: `libc::siginfo_t` is the record a wait writes about an
            //  ended process; `unsafe { std::mem::zeroed() }` makes an empty
            //  one (TS gives an object its initial value with `{}`).
            // Why: the call below writes into it and the control reads this
            //  control's own value only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const information = {} as WaitInformation;
            // ```
            let mut information: libc::siginfo_t = unsafe { std::mem::zeroed() };
            // SAFETY: `waitid` writes the one `siginfo_t` this call owns for
            //  the child this test started, and `WNOWAIT` leaves that child
            //  unreaped for the wait below.
            // What: `waitid(P_PID, ...)` with `WEXITED | WNOWAIT` waits for
            //  this child's own exit and reports it without reaping it
            //  (siblings: `waitpid`, which reaps).
            // Why: the child must have ended before the kill, and the wait
            //  after the kill must still be able to read its status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const waited = waitid(P_PID, pid, information, WEXITED | WNOWAIT); // 0 on an answer
            // ```
            let waited: libc::c_int = unsafe {
                libc::waitid(
                    libc::P_PID,
                    pid as libc::id_t,
                    &mut information,
                    libc::WEXITED | libc::WNOWAIT,
                )
            };
            assert_eq!(waited, 0, "the child's own ending is waited for");
            assert_eq!(super::kill_process_group(pid), Ok(()));
            assert_eq!(
                wait_blocking(pid),
                Ok(Exit::Exited {
                    status: ENDED_BY_ITSELF
                })
            );
        }
    }
}
