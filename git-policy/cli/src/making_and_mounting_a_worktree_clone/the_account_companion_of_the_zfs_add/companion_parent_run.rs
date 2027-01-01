//! What:
//!  One companion run inside the scratch directory the add made:
//!  the buffers,
//!  the pipe,
//!  the fork with its wrapper-budget retry,
//!  the wait until the child ends,
//!  and the verdict that run is decided by.
//! Why:
//!  The check runs in the add's own process,
//!  which is the process's main thread and not a thread the runtime polls,
//!  so the fork holds no worker;
//!  and the wait itself has no deadline
//!  (`companion_wait_until_the_child_ends.rs`).
//!  The steps live apart from the lines the add calls
//!  (`crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_parent`) so each file says one thing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pid = forkWithRetry(); const ended = await waitUntilTheChildEnds(pid, waiting); readRecords();
//! removeRunDirectory(run); return verdictOf(ended);
//! ```

use super::companion_buffers::{
    CompanionBuffers,
    build,
};
use super::companion_child::{
    ChildStart,
    run as run_the_child,
};
use super::companion_lines::{
    CompanionVerdict,
    Refusal,
};
use super::companion_parent_verdict::the_verdict;
use super::companion_process_calls::{
    Exit,
    effective_ids,
    fork,
    pause,
    pipe_pair,
    read_available,
};
use super::companion_records::{
    Decoded,
    decode_all,
};
use super::companion_scratch::{
    RunDirectory,
    remove_run_directory,
};
use super::companion_settings::Settings;
use super::companion_test_switch::Switch;
/// The wait that ends only when the child does,
/// and what it says on the way.
use super::companion_wait_until_the_child_ends::{
    Waiting,
    wait_until_the_child_ends,
};
use std::os::fd::{
    AsRawFd,
    OwnedFd,
};
use std::time::{
    Duration,
    Instant,
};
/// How long the fork is retried inside the wrapper's start budget,
/// which is the budget its own child starts spend.
pub const FORK_RETRY_BUDGET: Duration = Duration::from_secs(5);

/// How long one refused fork waits before the next attempt.
pub const FORK_RETRY_PAUSE: Duration = Duration::from_millis(50);

/// The largest number of bytes one status read takes,
/// which is every step's record and room to spare.
const STATUS_BYTES: usize = 256;

/// What:
///  Run the check inside one scratch directory,
///  and answer its verdict.
/// Why:
///  Every ending removes the directory the run made.
pub(super) fn run_the_check(
    run: &RunDirectory,
    switch: Switch,
    settings: &Settings,
    waiting: &mut Waiting<'_>,
) -> CompanionVerdict {
    let (user, group): (u32, u32) = effective_ids();
    let buffers: CompanionBuffers = match build(
        run.scratch.as_path(),
        user,
        group,
        switch.fixture(),
        switch.hold(),
    ) {
        Ok(buffers) => buffers,
        Err(refusal) => {
            remove_run_directory(run);
            return CompanionVerdict::Refused {
                refusal: Refusal::Scratch {
                    message: format!(
                        "the scratch path {} cannot be named ({})",
                        refusal.path, refusal.why
                    ),
                },
            };
        }
    };
    let (reading, writing): (OwnedFd, OwnedFd) = match pipe_pair() {
        Ok(ends) => ends,
        Err(error) => {
            remove_run_directory(run);
            return CompanionVerdict::Refused {
                refusal: Refusal::PipeRefused {
                    errno: error.raw_os_error().unwrap_or(libc::EIO),
                },
            };
        }
    };
    let mut mount_table: Vec<u8> =
        vec![
            0;
            usize::try_from(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::MOUNT_TABLE_LIMIT).unwrap_or(1 << 22)
        ];
    let child: libc::pid_t =
        match start_the_child(&buffers, &writing, switch, mount_table.as_mut_slice()) {
            Ok(pid) => pid,
            Err(refusal) => {
                remove_run_directory(run);
                return CompanionVerdict::Refused {
                    refusal,
                };
            }
        };
    drop(writing);
    return wait_for_the_child(run, child, &reading, settings, waiting);
}

/// What:
///  Fork the child,
///  retrying a refusal inside the wrapper's start budget,
///  and let it run.
/// Why:
///  A start the system refused started nothing,
///  so the wrapper's own rule is to ask again,
///  and a budget that runs out is the arm failure the design names.
fn start_the_child(
    buffers: &CompanionBuffers,
    writing: &OwnedFd,
    switch: Switch,
    mount_table: &mut [u8],
) -> Result<libc::pid_t, Refusal> {
    let began: Instant = Instant::now();
    let mut refusals: u32 = 0;
    loop {
        match fork() {
            Ok(None) => {
                if let Switch::Signal {
                    number,
                } = switch
                {
                    // SAFETY: `raise` sends this signal to this process and touches no memory of ours.
                    let _killed: libc::c_int = unsafe { libc::raise(number) };
                }
                if switch == Switch::NoStatus {
                    super::companion_file_calls::exit_now(0);
                }
                run_the_child(
                    &ChildStart {
                        buffers,
                        status: writing.as_raw_fd(),
                    },
                    mount_table,
                );
            }
            Ok(Some(pid)) => {
                let _group = super::companion_process_calls::set_process_group(pid);
                return Ok(pid);
            }
            Err(error) => {
                refusals += 1;
                let errno: i32 = error.raw_os_error().unwrap_or(libc::EAGAIN);
                if began.elapsed() >= FORK_RETRY_BUDGET {
                    return Err(Refusal::ForkRefused {
                        refusals,
                        errno,
                    });
                }
                pause(FORK_RETRY_PAUSE);
            }
        }
    }
}

/// What:
///  Wait for the child to end,
///  read the records it wrote,
///  and decide.
/// Why:
///  A child that ends with no record,
///  or by a signal,
///  is told apart by what it left,
///  and every ending removes the directory the run made.
fn wait_for_the_child(
    run: &RunDirectory,
    child: libc::pid_t,
    reading: &OwnedFd,
    settings: &Settings,
    waiting: &mut Waiting<'_>,
) -> CompanionVerdict {
    let ended: Exit = wait_until_the_child_ends(child, waiting);
    let mut bytes: [u8; STATUS_BYTES] = [0; STATUS_BYTES];
    let mut read: usize = 0;
    while read < bytes.len() {
        let Some(more) = read_once(reading, &mut bytes[read..]) else {
            break;
        };
        if more == 0 {
            break;
        }
        read += more;
    }
    remove_run_directory(run);
    let decoded: Decoded = decode_all(&bytes[..read]);
    return the_verdict(decoded, ended, settings);
}

/// One read of the status pipe,
/// or nothing when the call refused.
fn read_once(
    reading: &OwnedFd,
    into: &mut [u8],
) -> Option<usize> {
    return read_available(reading, into).ok();
}
