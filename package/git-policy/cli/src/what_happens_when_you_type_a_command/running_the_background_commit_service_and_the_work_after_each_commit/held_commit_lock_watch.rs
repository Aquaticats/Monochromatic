//! What:
//!  The inotify watch the commit service keeps on the lock files and branch of the held commits
//!  of its worktree,
//!  and the wait that ends on a queued request,
//!  a change of one of them,
//!  or the bound the caller gave.
//! Why:
//!  The service settles a held commit when its lock or its branch changes,
//!  without a command of the worktree being typed,
//!  and stays asleep while nothing is held:
//!  no thread and no timer is made until a held record exists.
//!  Where inotify cannot be set (the platform has none,
//!  the watch limit is reached,
//!  or the file system refuses one),
//!  `HeldWatch::on` answers nothing and the service looks again after the growing pause of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = HeldWatch.on([{ directory, names }]); // null where no watch can be set
//! const arrival = receiveOrWatch(queue, wait, watch); // { job } | { changed } | { timedOut } | { closed }
//! ```

use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_queue_received_on_the_runtime::{
    Received,
    receive_for_at_most_awaiting,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use std::collections::HashMap;
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

/// The end of a lock's name.
const LOCK_SUFFIX: &[u8] = b".lock";

/// What:
///  One directory the service watches and the names in it that matter.
/// Why:
///  A lock's removal and a branch's move are events naming those files,
///  and an event of another file in the same directory is not one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchDirectory = { directory: string; names: string[] };
/// ```
pub(crate) struct WatchDirectory {
    /// The directory the watch is set on.
    pub(crate) directory: PathBuf,
    /// The names in it whose event wakes the service.
    pub(crate) names: Vec<Vec<u8>>,
}

/// An inotify watch on the lock files and branch of the held commits.
pub(crate) struct HeldWatch {
    /// The inotify descriptor this watch owns.
    descriptor: OwnedFd,
    /// The names each watch descriptor reports,
    /// by the descriptor number inotify gives the watch.
    names_by_descriptor: HashMap<i32, Vec<Vec<u8>>>,
}

/// What ended a wait on a queued request while a held commit was watched.
pub(crate) enum Arrival {
    /// The next queued request.
    Job(Job),
    /// A watched lock or branch changed.
    Changed,
    /// The wait's bound passed.
    TimedOut,
    /// The queue ended or the wait could not run.
    Closed,
}

/// What:
///  A native-endian 32-bit field of an inotify event.
/// Why:
///  inotify's buffer is bytes,
///  not a packed struct,
///  so a field is copied out and read as the machine stores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fieldAt = (buffer: Buffer, at: number, offset: number) => buffer.readUInt32LE(at + offset);
/// ```
fn field_at(
    buffer: &[u8],
    at: usize,
    offset: usize,
) -> u32 {
    let mut bytes: [u8; 4] = [0; 4];
    bytes.copy_from_slice(&buffer[at + offset..at + offset + 4]);
    return u32::from_ne_bytes(bytes);
}

/// What:
///  Whether an inotify event says the watch itself ended:
/// its directory was unmounted,
/// the kernel dropped the watch,
/// or the directory moved.
/// Why:
///  A watch that has ended reports nothing more,
///  so the service must look again and set a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endsTheWatch = (mask: number) => (mask & (IN_UNMOUNT | IN_IGNORED | IN_MOVE_SELF)) !== 0;
/// ```
fn event_ends_watch(mask: u32) -> bool {
    return mask & (libc::IN_UNMOUNT | libc::IN_IGNORED | libc::IN_MOVE_SELF) != 0;
}

/// What:
///  Whether a byte is the NUL that ends an event's name.
/// Why:
///  `parse_events` cuts a name at its first NUL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isZero = (byte: number) => byte === 0;
/// ```
fn is_zero(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  The events of one inotify read as their watch descriptor,
///  mask and name.
/// Why:
///  The buffer is parsed byte by byte,
///  never cast onto a struct,
///  so an unaligned buffer or one cut at its end stays safe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseEvents(buffer) // [{ descriptor, mask, name }]
/// ```
fn parse_events(buffer: &[u8]) -> Vec<(i32, u32, &[u8])> {
    let header: usize = std::mem::size_of::<libc::inotify_event>();
    let mut events: Vec<(i32, u32, &[u8])> = Vec::new();
    let mut at: usize = 0;
    while at + header <= buffer.len() {
        let length: usize = usize::try_from(field_at(buffer, at, 12)).unwrap_or(usize::MAX);
        let start: usize = at + header;
        let end: usize = start.saturating_add(length).min(buffer.len());
        let name: &[u8] = buffer[start..end].split(is_zero).next().unwrap_or(&[]);
        let descriptor: i32 = i32::from_ne_bytes(
            field_at(buffer, at, 0)
                .to_ne_bytes(),
        );
        events.push((descriptor, field_at(buffer, at, 4), name));
        at = start.saturating_add(length);
    }
    return events;
}

impl HeldWatch {
    /// What:
    ///  Sets one watch on each directory,
    ///  and answers nothing where no watch can be set.
    /// Why:
    ///  The service waits on this watch only while a held record stands,
    ///  and a file system that refuses one falls back to the growing pause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// HeldWatch.on(directories) // HeldWatch | undefined
    /// ```
    pub(crate) fn on(directories: &[WatchDirectory]) -> Option<HeldWatch> {
        let descriptor: i32 = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
        if descriptor < 0 {
            return None;
        }
        let owned: OwnedFd = unsafe { OwnedFd::from_raw_fd(descriptor) };
        let mut names_by_descriptor: HashMap<i32, Vec<Vec<u8>>> = HashMap::new();
        let mut seen: HashMap<PathBuf, i32> = HashMap::new();
        let masks: u32 = libc::IN_DELETE
            | libc::IN_MOVED_FROM
            | libc::IN_CREATE
            | libc::IN_MOVED_TO
            | libc::IN_MODIFY
            | libc::IN_CLOSE_WRITE
            | libc::IN_MOVE_SELF
            | libc::IN_DELETE_SELF;
        for target in directories {
            let watch: i32 = match seen.get(&target.directory) {
                Some(wd) => *wd,
                None => {
                    let Ok(path) = std::ffi::CString::new(target.directory.as_os_str().as_bytes()) else {
                        return None;
                    };
                    let added: i32 = unsafe {
                        libc::inotify_add_watch(owned.as_raw_fd(), path.as_ptr(), masks)
                    };
                    if added < 0 {
                        return None;
                    }
                    seen.insert(target.directory.clone(), added);
                    added
                }
            };
            let names: &mut Vec<Vec<u8>> = names_by_descriptor.entry(watch).or_default();
            for name in &target.names {
                if !names.contains(name) {
                    names.push(name.clone());
                }
            }
        }
        return Some(HeldWatch {
            descriptor: owned,
            names_by_descriptor,
        });
    }

    /// What:
    ///  Whether one read of inotify events reports a change of a watched lock or branch.
    /// Why:
    ///  A wake on another file of the watched directory would look at the same state again for nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watch.arrived(buffer) // true when a lock or branch name moved, or the watch ended
    /// ```
    fn arrived(
        &self,
        buffer: &[u8],
    ) -> bool {
        for (descriptor, mask, name) in parse_events(buffer) {
            if mask & libc::IN_Q_OVERFLOW != 0 || event_ends_watch(mask) {
                return true;
            }
            if name.ends_with(LOCK_SUFFIX) {
                return true;
            }
            if let Some(names) = self.names_by_descriptor.get(&descriptor)
                && names.iter().any(|wanted| wanted.as_slice() == name)
            {
                return true;
            }
        }
        return false;
    }
}

/// What:
///  Waits for the next item of `receiver`,
///  a change of the watched files,
///  or `wait`'s end,
///  waited on the runtime.
/// Why:
///  The serving loop is a thread and its wait must end on the watch as well as on a queued request,
///  while the runtime carries both the queue's wake and the descriptor's readiness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await receiveOrWatchAwaiting(receiver, wait, watch)
/// ```
async fn receive_or_watch_awaiting(
    receiver: &mut UnboundedReceiver<Job>,
    wait: Option<Duration>,
    watch: &HeldWatch,
) -> Arrival {
    let Ok(duplicate) = watch.descriptor.try_clone() else {
        return match receive_for_at_most_awaiting(receiver, wait).await {
            Received::Item(job) => Arrival::Job(job),
            Received::Timeout => Arrival::TimedOut,
            Received::Closed => Arrival::Closed,
        };
    };
    // SAFETY: the duplicate is an open file descriptor this function owns and keeps registered until the wait ends.
    let Ok(registered) = (unsafe { tokio::io::unix::AsyncFd::register(duplicate) }) else {
        return match receive_for_at_most_awaiting(receiver, wait).await {
            Received::Item(job) => Arrival::Job(job),
            Received::Timeout => Arrival::TimedOut,
            Received::Closed => Arrival::Closed,
        };
    };
    let timer = async move {
        match wait {
            Some(limit) => tokio::time::sleep(limit).await,
            None => std::future::pending::<()>().await,
        }
    };
    tokio::pin!(timer);
    loop {
        tokio::select! {
            next = receiver.recv() => {
                return match next {
                    Some(job) => Arrival::Job(job),
                    None => Arrival::Closed,
                };
            }
            ready = registered.readable() => {
                let Ok(mut guard) = ready else {
                    return Arrival::Changed;
                };
                let changed = match guard.try_io(|inner| {
                    let mut buffer: [u8; 4096] = [0; 4096];
                    // SAFETY: the buffer is valid for its length and the descriptor is open.
                    let read: isize = unsafe {
                        libc::read(inner.get_ref().as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len())
                    };
                    if read < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    let count: usize = usize::try_from(read).unwrap_or(0);
                    return Ok(watch.arrived(&buffer[..count]));
                }) {
                    Ok(Ok(arrived)) => arrived,
                    Ok(Err(_)) => true,
                    Err(_would_block) => false,
                };
                if changed {
                    return Arrival::Changed;
                }
                guard.clear_ready();
            }
            _ = &mut timer => return Arrival::TimedOut,
        }
    }
}

/// What:
///  `receive_or_watch_awaiting` for the serving loop's own thread,
///  entering the runtime once.
/// Why:
///  The serving loop is a thread that calls synchronous landing steps,
///  so this face is the one it calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// receiveOrWatch(queue, wait, watch)
/// ```
pub(crate) fn receive_or_watch_for_at_most(
    receiver: &mut UnboundedReceiver<Job>,
    wait: Option<Duration>,
    watch: &HeldWatch,
) -> Arrival {
    return match run_on_runtime(receive_or_watch_awaiting(receiver, wait, watch)) {
        Ok(arrival) => arrival,
        Err(refusal) => {
            error(format!("the wait on a held commit's locks could not run: {refusal}").as_str());
            Arrival::Closed
        }
    };
}

/// What:
///  Waits on the queue and,
///  when one is given,
///  on a watch too.
/// Why:
///  The serving loop calls one function whether a watch stands or not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitNext(receiver, wait, watch)
/// ```
pub(crate) fn wait_next(
    receiver: &mut UnboundedReceiver<Job>,
    wait: Option<Duration>,
    watch: Option<&HeldWatch>,
) -> Arrival {
    if let Some(watch) = watch {
        return receive_or_watch_for_at_most(receiver, wait, watch);
    }
    return match run_on_runtime(receive_for_at_most_awaiting(receiver, wait)) {
        Ok(Received::Item(job)) => Arrival::Job(job),
        Ok(Received::Timeout) => Arrival::TimedOut,
        Ok(Received::Closed) => Arrival::Closed,
        Err(refusal) => {
            error(format!("a queue of the service could not be waited on: {refusal}").as_str());
            Arrival::Closed
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_lock_watch_tests.rs"]
mod tests;
