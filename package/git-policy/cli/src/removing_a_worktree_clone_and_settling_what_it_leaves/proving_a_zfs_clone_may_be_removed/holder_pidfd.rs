//! What:
//!  Whether one process a holder scan saw has ended, learned from a pidfd on
//!  Linux rather than by asking in a loop.
//! Why:
//!  The commit service and a later command destroy an owed clone when the last
//!  copy of its mount is gone.  A holder process's end is the event they can
//!  observe; pidfd_open plus a zero-timeout poll answers whether it has ended
//!  without waiting or polling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ended = aHolderProcessEnded(pid);
//! ```
use std::os::fd::RawFd;

/// What:
///  Whether one process has ended as its pidfd reports now.
/// Why:
///  pidfd_open fails with ESRCH for a process already gone; a live process's
///  pidfd is not readable until its exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = aHolderProcessEnded(1234);
/// ```
pub(crate) fn a_holder_process_ended(pid: u32) -> bool {
    // SAFETY: the syscall takes two integers and returns a descriptor or -1.
    let fd: i64 = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0u32) };
    if fd < 0 {
        let error = std::io::Error::last_os_error();
        return error.raw_os_error() == Some(libc::ESRCH);
    }
    let raw: RawFd = fd as RawFd;
    let mut poll_fd: libc::pollfd = libc::pollfd {
        fd: raw,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one initialized pollfd is passed for a zero-timeout poll.
    let ready: i32 = unsafe { libc::poll(&mut poll_fd, 1, 0) };
    let ended: bool = ready > 0 && (poll_fd.revents & libc::POLLIN) != 0;
    // SAFETY: raw was opened by pidfd_open and is closed once here.
    unsafe {
        libc::close(raw);
    }
    return ended;
}

/// What:
///  Every process number a set of holder tasks names.
/// Why:
///  A scan names each holder namespace by one task path; the process number
///  its path carries is what pidfd_open takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pids = holderProcessNumbers(tasks);
/// ```
pub(crate) fn holder_process_numbers(
    tasks: &[std::path::PathBuf],
) -> Vec<u32> {
    let mut pids: Vec<u32> = Vec::new();
    for task in tasks {
        let mut after_proc: bool = false;
        for component in task.components() {
            let text: String = component.as_os_str().to_string_lossy().into_owned();
            if after_proc {
                if let Ok(pid) = text.parse::<u32>() {
                    pids.push(pid);
                }
                break;
            }
            if text == "proc" || task.starts_with("/proc") && component.as_os_str() == "proc" {
                after_proc = true;
            }
        }
        if pids.last().copied() != None && !pids.contains(&0) {
            continue;
        }
    }
    pids.sort_unstable();
    pids.dedup();
    return pids;
}

/// What:
///  Whether every holder process a scan saw has ended.
/// Why:
///  An empty pid list proves nothing ended; a nonempty list with every pid
///  ended lets the destroyer try the pool once more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = everyScannedHolderEnded(holderTasks);
/// ```
pub(crate) fn every_scanned_holder_ended(
    tasks: &[std::path::PathBuf],
) -> bool {
    let pids: Vec<u32> = holder_process_numbers(tasks);
    if pids.is_empty() {
        return false;
    }
    return pids.iter().all(|pid| return a_holder_process_ended(*pid));
}

#[cfg(test)]
#[path = "holder_pidfd_tests.rs"]
mod tests;
