//! What:
//!  Whether one process a holder scan saw has ended, learned from a pidfd on
//!  Linux rather than by asking in a loop,
//!  and the blocking wait on the pidfds of the processes a scan saw.
//! Why:
//!  The commit service and a later command destroy an owed clone when the last
//!  copy of its mount is gone.  A holder process's end is the event they can
//!  observe; pidfd_open plus a zero-timeout poll answers whether it has ended
//!  without waiting or polling, and a blocking poll on the same descriptors
//!  wakes on each exit without asking again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ended = aHolderProcessEnded(pid);
//! const wait = openHolderPidfds(tasks); wait.waitUntilAllEnded();
//! ```
use std::os::fd::RawFd;
use std::path::PathBuf;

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
    return match open_pidfd(pid) {
        OpenPidfd::Opened(fd) => {
            let ended: bool = readable_now(fd);
            // SAFETY: fd was opened by pidfd_open and is closed once here.
            unsafe {
                libc::close(fd);
            }
            ended
        }
        OpenPidfd::Gone => true,
        OpenPidfd::Refused => false,
    };
}

/// What one `pidfd_open` answered.
/// Why:
///  `ESRCH` is the kernel's answer for a process that is gone; no other
///  refusal proves an end, and the caller keeps the plan for a later attempt.
enum OpenPidfd {
    /// The process's descriptor is open.
    Opened(RawFd),
    /// The kernel answered `ESRCH`, so the process has already ended.
    Gone,
    /// The kernel refused a descriptor for a live or unknown process.
    Refused,
}

/// Open the pidfd of one process.
fn open_pidfd(pid: u32) -> OpenPidfd {
    // SAFETY: the syscall takes two integers and returns a descriptor or -1.
    let fd: i64 = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0u32) };
    if fd >= 0 {
        return OpenPidfd::Opened(fd as RawFd);
    }
    let error = std::io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ESRCH) {
        return OpenPidfd::Gone;
    }
    return OpenPidfd::Refused;
}

/// Whether one pidfd is readable now, which a pidfd is exactly when its
/// process has ended.
fn readable_now(fd: RawFd) -> bool {
    let mut poll_fd: libc::pollfd = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one initialized pollfd is passed for a zero-timeout poll.
    let ready: i32 = unsafe { libc::poll(&mut poll_fd, 1, 0) };
    return ready > 0 && (poll_fd.revents & libc::POLLIN) != 0;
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
    tasks: &[PathBuf],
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
            if text == "proc" {
                after_proc = true;
            }
        }
    }
    pids.sort_unstable();
    pids.dedup();
    return pids;
}

/// What:
///  The pidfds of the holder processes a scan saw that are still running.
/// Why:
///  A pidfd pins the process instance, so a later process reusing the number
///  is not mistaken for the holder, and a blocking poll learns each end
///  without asking in a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = openTheHolderPidfds(tasks); // undefined when a pidfd could not be made
/// held?.waitUntilAllEnded();
/// ```
pub(crate) struct HolderPidfds {
    /// The open descriptors, each closed once when this value drops or its process ends.
    fds: Vec<RawFd>,
}

impl Drop for HolderPidfds {
    fn drop(&mut self) {
        for fd in self.fds.drain(..) {
            // SAFETY: each descriptor came from pidfd_open and is closed once.
            unsafe {
                libc::close(fd);
            }
        }
    }
}

impl HolderPidfds {
    /// Whether every pinned process has already ended.
    pub fn all_have_ended(&self) -> bool {
        return self.fds.iter().all(|fd| return readable_now(*fd));
    }

    /// Wait until every pinned process has ended, waking on each exit.
    /// Why:
    ///  `poll` with no timeout blocks until one descriptor is readable, so
    ///  the wait wakes when a process ends and asks nothing on a timer.
    pub fn wait_until_all_ended(mut self) {
        while !self.fds.is_empty() {
            let mut watched: Vec<libc::pollfd> = self
                .fds
                .iter()
                .map(|fd| {
                    return libc::pollfd {
                        fd: *fd,
                        events: libc::POLLIN,
                        revents: 0,
                    };
                })
                .collect();
            // SAFETY: watched is a valid array of initialized pollfds.
            let ready: i32 = unsafe {
                libc::poll(
                    watched.as_mut_ptr(),
                    watched.len() as libc::nfds_t,
                    -1,
                )
            };
            if ready < 0 {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() == Some(libc::EINTR) {
                    continue;
                }
                return;
            }
            let ended: Vec<RawFd> = watched
                .iter()
                .filter(|entry| return (entry.revents & libc::POLLIN) != 0)
                .map(|entry| return entry.fd)
                .collect();
            for fd in ended {
                if let Some(at) = self.fds.iter().position(|known| *known == fd) {
                    self.fds.remove(at);
                    // SAFETY: this descriptor is removed before it is closed.
                    unsafe {
                        libc::close(fd);
                    }
                }
            }
        }
    }
}

/// Open one pidfd for every process number a scan's tasks name.
/// Nothing when the list names no process or the kernel refused a descriptor
/// for a process other than one already gone.
pub(crate) fn open_the_holder_pidfds(
    tasks: &[PathBuf],
) -> Option<HolderPidfds> {
    return open_pidfds_or_refusal(tasks).ok();
}

/// The pidfds, or the refusal of one process's descriptor.
fn open_pidfds_or_refusal(
    tasks: &[PathBuf],
) -> Result<HolderPidfds, ()> {
    let pids: Vec<u32> = holder_process_numbers(tasks);
    if pids.is_empty() {
        return Err(());
    }
    let mut fds: Vec<RawFd> = Vec::new();
    for pid in pids {
        match open_pidfd(pid) {
            OpenPidfd::Opened(fd) => fds.push(fd),
            OpenPidfd::Gone => {}
            OpenPidfd::Refused => {
                for open in fds.drain(..) {
                    // SAFETY: each descriptor came from pidfd_open and is closed once.
                    unsafe {
                        libc::close(open);
                    }
                }
                return Err(());
            }
        }
    }
    return Ok(HolderPidfds {
        fds,
    });
}

/// What:
///  Whether every holder process a scan saw has ended.
/// Why:
///  An empty pid list proves nothing ended; a nonempty list with every pid
///  ended lets the destroyer try the pool once more, and a descriptor the
///  kernel refused for a live process proves nothing either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = everyScannedHolderEnded(holderTasks);
/// ```
pub(crate) fn every_scanned_holder_ended(
    tasks: &[PathBuf],
) -> bool {
    let pids: Vec<u32> = holder_process_numbers(tasks);
    if pids.is_empty() {
        return false;
    }
    return match open_pidfds_or_refusal(tasks) {
        Ok(opened) => opened.all_have_ended(),
        Err(()) => pids.iter().all(|pid| return a_holder_process_ended(*pid)),
    };
}

#[cfg(test)]
#[path = "holder_pidfd_tests.rs"]
mod tests;
