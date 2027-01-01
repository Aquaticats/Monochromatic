//! What:
//!  A watch that reads one check scope's accounting on an interval and keeps the last whole sample.
//! Why:
//!  A scope takes its control group with it when it ends,
//!  so the figures a check is judged by must be read while it runs.
//!  A reading taken while the kernel removes the group loses parts of it,
//!  so only a reading that answers every part of its predecessor replaces the kept one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = watchScopeAccounting({ cgroupPath, intervalMilliseconds });
//! watch.lastRead(); await watch.stop();
//! ```

/// Import the scope reader and its reading type.
use crate::scope_accounting_cgroup_reader::{
    ScopeAccountingRead,
    read_scope_accounting,
};
/// Import the input/output error type a failed read returns at stop.
use std::io;
/// Import path types naming the watched control group.
use std::path::{
    Path,
    PathBuf,
};
/// Import shared state,
/// threads and locks for the watch loop.
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};
/// Import the wait duration between two reads.
use std::time::Duration;

/// Default milliseconds between two reads of a check scope while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkScopePollMilliseconds = 50;
/// ```
pub const CHECK_SCOPE_POLL_MILLISECONDS: u64 = 50;

/// What one watch has read so far,
/// held in a shared record so the reading thread and callers share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchState = { lastRead: ScopeAccountingRead; stopped: boolean }
/// ```
struct WatchState {
    /// The last whole reading the scope gave,
    /// or the not-read variant when it gave none.
    last_read: ScopeAccountingRead,
    /// Whether the caller has asked the watch to stop.
    stopped: bool,
}

/// One running check scope's accounting watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeAccountingWatch = { lastRead: () => ScopeAccountingRead; stop: () => Promise<void> }
/// ```
pub struct ScopeAccountingWatch {
    /// The shared record the reading thread updates.
    state: Arc<Mutex<WatchState>>,
    /// The reading thread,
    /// taken once by stop so a repeated stop does nothing.
    thread: Mutex<Option<std::thread::JoinHandle<io::Result<()>>>>,
}

/// Lock a watch state,
/// recovering the inner value after a panic so the record is still readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// state.lock()
/// ```
fn lock_state(state: &Mutex<WatchState>) -> MutexGuard<'_, WatchState> {
    match state.lock() {
        Ok(guard) => return guard,
        Err(poisoned) => return poisoned.into_inner(),
    }
}

/// Lock the thread slot,
/// recovering the inner value after a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thread.lock()
/// ```
fn lock_thread(
    thread: &Mutex<Option<std::thread::JoinHandle<io::Result<()>>>>
) -> MutexGuard<'_, Option<std::thread::JoinHandle<io::Result<()>>>> {
    match thread.lock() {
        Ok(guard) => return guard,
        Err(poisoned) => return poisoned.into_inner(),
    }
}

/// Watch one scope using the supplied reading function,
/// waiting one interval between reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchWithReader(readOnce, intervalMilliseconds): ScopeAccountingWatch
/// ```
fn watch_scope_accounting_with<Read>(
    mut read_once: Read,
    interval: Duration,
) -> ScopeAccountingWatch
where
    Read: FnMut(&ScopeAccountingRead) -> io::Result<ScopeAccountingRead> + Send + 'static,
{
    let state: Arc<Mutex<WatchState>> = Arc::new(Mutex::new(WatchState {
        last_read: ScopeAccountingRead::NotRead,
        stopped: false,
    }));
    let thread_state: Arc<Mutex<WatchState>> = Arc::clone(&state);
    let spawned = std::thread::Builder::new()
        .name(String::from("scope-accounting-watch"))
        .spawn(move || -> io::Result<()> {
            loop {
                let previous: ScopeAccountingRead = {
                    let guard: MutexGuard<'_, WatchState> = lock_state(&thread_state);
                    if guard.stopped {
                        return Ok(());
                    }
                    guard.last_read.clone()
                };
                let read: ScopeAccountingRead = read_once(&previous)?;
                {
                    let mut guard: MutexGuard<'_, WatchState> = lock_state(&thread_state);
                    if let ScopeAccountingRead::Sample(sample) = read {
                        guard.last_read = ScopeAccountingRead::Sample(sample);
                    }
                }
                std::thread::sleep(interval);
            }
        });
    let handle: Option<std::thread::JoinHandle<io::Result<()>>> = match spawned {
        Ok(joined) => Some(joined),
        Err(_) => None,
    };
    return ScopeAccountingWatch {
        state,
        thread: Mutex::new(handle),
    };
}

/// Watch one check scope's own accounting while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchScopeAccounting({ cgroupPath, intervalMilliseconds = 50 }): ScopeAccountingWatch
/// ```
pub fn watch_scope_accounting(
    cgroup_path: &Path,
    interval: Duration,
) -> ScopeAccountingWatch {
    let owned_path: PathBuf = cgroup_path.to_path_buf();
    return watch_scope_accounting_with(
        move |previous: &ScopeAccountingRead| -> io::Result<ScopeAccountingRead> {
            return read_scope_accounting(owned_path.as_path(), previous);
        },
        interval,
    );
}

/// What:
///  `impl ScopeAccountingWatch` answers the last whole reading and stops the reading thread.
/// Why:
///  a check's figures are read while its scope runs,
///  and the caller must be able to stop the thread and still read what it last saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScopeAccountingWatch { lastRead() { ... } async stop() { ... } }
/// ```
impl ScopeAccountingWatch {
    /// The last whole reading the scope gave,
    /// or the not-read variant when it gave none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watch.lastRead()
    /// ```
    pub fn last_read(&self) -> ScopeAccountingRead {
        let guard: MutexGuard<'_, WatchState> = lock_state(&self.state);
        return guard.last_read.clone();
    }

    /// Stop reading,
    /// waiting for the reading thread to end,
    /// and answer any read error the thread met.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await watch.stop()
    /// ```
    pub fn stop(&self) -> io::Result<()> {
        {
            let mut guard: MutexGuard<'_, WatchState> = lock_state(&self.state);
            guard.stopped = true;
        }
        let taken: Option<std::thread::JoinHandle<io::Result<()>>> = {
            let mut slot = lock_thread(&self.thread);
            slot.take()
        };
        let handle: std::thread::JoinHandle<io::Result<()>> = match taken {
            Some(found) => found,
            None => return Ok(()),
        };
        let joined = handle.join();
        return match joined {
            Ok(result) => result,
            Err(_) => Err(io::Error::other(
                "the scope accounting watch thread panicked",
            )),
        };
    }
}

/// What:
///  `Drop for ScopeAccountingWatch` stops the reading thread when a caller drops the watch without stopping it.
/// Why:
///  a watch dropped on an early return would otherwise leave its thread polling the control group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { ... } finally { await watch.stop(); }
/// ```
impl Drop for ScopeAccountingWatch {
    /// Stop the reading thread when a caller drops the watch without stopping it.
    fn drop(&mut self) {
        let _ignored: io::Result<()> = self.stop();
    }
}

/// Sidecar tests for the scope accounting watch.
#[cfg(test)]
#[path = "scope_accounting_watch_tests.rs"]
mod tests;
