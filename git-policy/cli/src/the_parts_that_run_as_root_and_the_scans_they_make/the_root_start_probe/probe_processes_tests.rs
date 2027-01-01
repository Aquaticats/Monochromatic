//! What:
//!  Controls of the process layer on a machine that mounts nothing:
//!  a pipe pair carries a byte,
//!  a forked child ends in `_exit` and its status is the one it was given,
//!  a process group of the child's own can be made and signalled,
//!  and the two orders a kill can meet are each forced by the control that states it.
//! Why:
//!  The mode's whole supervision rests on these calls,
//!  and a status the parent misreads would name the wrong ending in the record.
//!  A child that needs nothing to finish would end whenever the scheduler ran it next,
//!  so the control whose assertion is the kill's signal holds its child on a pipe,
//!  and the control whose assertion is an exit status lets the child end first and waits for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pid = fork(); if (pid === 0) _exit(7); expect(waitBlocking(pid)).toEqual({ kind: 'exited', status: 7 });
//! ```

use super::super::probe_call_error::CallError;
use super::super::probe_child_prelude::{
    exit_now,
    join_own_process_group,
};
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
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::own_group_of_number;

/// What:
///  `const ENDED_BY_ITSELF: i32 = 0` is the status the child of this file ends with,
///  once its own end is what lets it finish,
///  and `i32` is the signed 32-bit integer such a status is,
///  beside its siblings `u32` and `i64`.
/// Why:
///  Both controls' children state their own status once,
///  and the assertion reads the same name,
///  so a status changed in one place is never asserted as another,
///  and `i32` is what a wait status's exit code and `libc::_exit` both take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDED_BY_ITSELF = 0;
/// ```
const ENDED_BY_ITSELF: i32 = 0;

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
/// So the end of file that would let the child exit with status 0 comes after the kill,
/// and a kill that reached no child releases it to the exit status this control then fails on,
/// rather than leaving it waiting for a signal no group sends.
/// The wait that reads the ending therefore ends where the child's death comes,
/// which is the kill,
/// or the parent's close when the kill reached nothing.
#[test]
fn a_process_group_is_made_and_its_kill_is_a_signal() {
    // What: `pipe_pair()` answers the two owned ends of one pipe (siblings: a `RawFd` number pair,
    //  which owns nothing and closes nothing).
    // Why: the child waits on this pipe, and the parent's close of the writing end is its release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const release = pipe(); // { read: FileHandle; write: FileHandle }
    // ```
    let release: PipeEnds = pipe_pair().expect("the release pipe is made");
    match fork().expect("the fork is made") {
        None => {
            // What: `drop(release.write)` closes this process's copy of the writing end,
            //  since a handle is closed in TS when nothing holds it any more.
            // Why: the parent's copy must be the pipe's only writing end,
            //  or this read would never see the end of file the parent's close means.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // release.write.close();
            // ```
            drop(release.write);
            // What: `read_one_blocking` waits for one byte and answers the pipe's end as an error,
            //  which is the answer this child expects,
            //  and `Result<u8, CallError>` is either answer (siblings: `Option<u8>`, which cannot say why).
            // Why: the wait is the hold,
            //  and no line after it runs until the parent has closed its copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const signalled: number | Error = release.read.read(1); // an Error at the end of the pipe
            // ```
            let _signalled: Result<u8, CallError> = read_one_blocking(raw(&release.read));
            exit_now(ENDED_BY_ITSELF)
        }
        Some(pid) => {
            set_process_group(pid).expect("the group is made");
            // What: `u32::try_from(pid)` reads the process number (a signed `pid_t`),
            //  and answers it as the unsigned number the owner takes,
            //  whose siblings are `usize` and `u64`.
            // Why: the owner's list holds unsigned numbers,
            //  and a number too large for one is a defect this line reports here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const group = pid; // numbers have no width in TS
            // ```
            let group: u32 = u32::try_from(pid).expect("a pid fits a group number");
            // What: `own_group_of_number(group)` hands the test thread's owner one number,
            //  the group this child leads.
            // Why: the owner kills that group however the test ends,
            //  a failing assertion included,
            //  as every other control's child is ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ownedGroups.push(group); // killed when the test thread ends
            // ```
            own_group_of_number(group);
            // What: `kill_process_group(pid)` sends `SIGKILL` to every process of the group,
            //  and answers the kernel's refusal as an error or its acceptance as `Ok`.
            // Why: this is the call the control's assertion is about,
            //  and a refused kill is a defect this line reports.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const killed: void | Error = killProcessGroup(pid);
            // ```
            let killed: Result<(), CallError> = super::kill_process_group(pid);
            // What: `drop(release.write)` closes the parent's writing end.
            // Why: this close is the only thing that lets a child the kill did not reach end,
            //  so the assertion below reads a status rather than waiting for ever.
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

/// A kill whose group holds only a child that already ended is not an error,
/// and the ending the parent reads is that child's own exit status.
///
/// This is the order the mode can meet:
/// `the_parts_that_run_as_root_and_the_scans_they_make/the_mode_and_worker_that_run_the_probe_and_the_namespaces_they_scan/probe_mode.rs` reaps the worker with `reap_now` and then,
/// only on a deadline,
/// kills its group and the worker,
/// and it throws both of those answers away,
/// so a worker that ended in that window leaves its group behind for the kill,
/// and one that was already reaped leaves no group at all,
/// which `kill_process_group` answers as an error.
/// Neither answer reaches the record,
/// which says `TimedOut`,
/// and the ending the parent read before the kill is the worker's own either way.
/// The child ends itself here,
/// because the parent cannot put it in a group without a race against that end,
/// and the wait below reaps nothing,
/// so the kill still finds the group the child led.
/// No group number is registered with the test thread's owner,
/// since a child that has already ended is nothing the owner has to end,
/// and a registered number outlives the group it named.
#[test]
fn a_kill_after_the_child_ended_leaves_its_exit_status() {
    match fork().expect("the fork is made") {
        None => {
            // What: `join_own_process_group()` runs `setpgid(0, 0)` in this child,
            //  which puts it in a new process group whose number is its own process number.
            // Why: the parent kills that group,
            //  and a child that set its own group can end at once without racing the parent's call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const group: void | Error = ownProcessGroup();
            // ```
            let _group: Result<(), CallError> = join_own_process_group();
            exit_now(ENDED_BY_ITSELF)
        }
        Some(pid) => {
            // What: `libc::siginfo_t` is the record a wait writes about an ended process,
            //  and `unsafe { std::mem::zeroed() }` makes an empty one,
            //  which is how TS gives an object its initial value with `{}`.
            // Why: the call below writes into it,
            //  and this control reads no field of it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const information = {} as WaitInformation;
            // ```
            let mut information: libc::siginfo_t = unsafe { std::mem::zeroed() };
            // What: `waitid(P_PID, ...)` with `WEXITED | WNOWAIT` waits for this child's own exit,
            //  and reports it without reaping it,
            //  and its sibling `waitpid` reaps as it reads.
            // Why: the child must have ended before the kill,
            //  and the wait after the kill must still be able to read its status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const waited = waitid(P_PID, pid, information, WEXITED | WNOWAIT); // 0 on an answer
            // ```
            // SAFETY: `waitid` writes the one `siginfo_t` this call owns,
            //  for the child this test started,
            //  and `WNOWAIT` leaves that child unreaped for the wait below.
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
