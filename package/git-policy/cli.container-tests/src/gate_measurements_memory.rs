//! What:
//!  The watch a gate keeps of one container's own memory accounting while it runs,
//!  and the line it prints when that container was killed inside its bound.
//! Why:
//!  A container killed for memory reads like a failing test,
//!  so the gate keeps the last whole reading while the container runs and names the bound
//!  beside the check's own refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! watchContainerMemory({ containerId, root, userId, intervalMilliseconds });
//! containerMemoryKilledLine({ role, sample });
//! ```

/// Import the cgroup reader and its read type.
use crate::gate_measurements_cgroup_memory::read_container_memory;
/// Import the container scope path builder.
use crate::gate_measurements_cgroup_path::container_cgroup_path_of;
/// Import the shared sample,
/// reading,
/// role and ordered counter types.
use crate::gate_measurements_types::{
    ContainerMemoryRead,
    GateContainerRole,
    NamedCounters,
};
/// Import the shared count wording.
use crate::scope_accounting_bound_lines::counted_text;
/// Import the GiB and MiB formatters shared with the bound lines.
use crate::scope_accounting_bound_lines::{
    gib_text,
    mib_text,
};
/// Import the input/output error type a failed read returns at stop.
use std::io;
/// Import path types naming the watched scope.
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

/// Milliseconds between two reads of a container's own control group while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateMemoryPollMilliseconds = 100;
/// ```
pub const GATE_MEMORY_POLL_MILLISECONDS: u64 = 100;

/// The line a gate prints about a memory kill,
/// or the typed statement that no kill happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KilledLine = string | typeof NO_MEMORY_KILL;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MemoryKillLine {
    /// The container met no out-of-memory kill inside its bound.
    NoKill,
    /// The sentence ending in a full stop.
    Line(
        /// The memory-kill sentence the line prints.
        String,
    ),
}

/// Tells whether a container's own events count a kill for memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (events.oom_kill ?? 0) > 0
/// ```
pub fn container_memory_killed(events: &NamedCounters) -> bool {
    let kills: u64 = events.get("oom_kill").unwrap_or(0);
    return kills > 0;
}

/// The name a person reads for one container role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role === 'suite' ? "The suite's container" : "Clippy's container"
/// ```
fn container_name(role: GateContainerRole) -> &'static str {
    return match role {
        GateContainerRole::Suite => "The suite's container",
        GateContainerRole::Clippy => "Clippy's container",
    };
}

/// The line naming a memory kill inside one container's bound,
/// or the statement that none was counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerMemoryKilledLine({ role, sample })
/// ```
pub fn container_memory_killed_line(
    role: GateContainerRole,
    sample: &ContainerMemoryRead,
) -> MemoryKillLine {
    let held: &crate::gate_measurements_types::ContainerMemorySample = match sample.as_sample() {
        Some(found) => found,
        None => return MemoryKillLine::NoKill,
    };
    let kills: u64 = held.events.get("oom_kill").unwrap_or_default();
    if kills == 0 {
        return MemoryKillLine::NoKill;
    }
    let counted: String = counted_text(kills as i64, "out-of-memory kill", "out-of-memory kills");
    let bound: String = match held.max_bytes {
        Some(maximum) => format!(
            "the {} GiB memory.max bound it was given",
            gib_text(maximum)
        ),
        None => String::from("its memory.max bound"),
    };
    let peak: String = match held.peak_bytes {
        Some(highest) => format!(", with a peak of {} MiB", mib_text(highest)),
        None => String::new(),
    };
    let line: String = format!(
        "{} was killed for memory: its cgroup counted {counted} at {bound}{peak}. That is the bound and not a failing test: raise it with --memory after the task name, or with --container-memory when native:gate starts the run.",
        container_name(role)
    );
    return MemoryKillLine::Line(line);
}

/// What one watch has read so far,
/// held in a shared record so the reading thread and callers share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MemoryWatchState = { lastRead: ContainerMemoryRead; stopped: boolean };
/// ```
struct MemoryWatchState {
    /// The last whole reading the scope gave,
    /// or the not-there statement when none was read.
    last_read: ContainerMemoryRead,
    /// Whether the caller has asked the watch to stop.
    stopped: bool,
}

/// One running container's memory watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerMemoryWatch = { lastRead: () => ContainerMemoryRead; stop: () => Promise<void> };
/// ```
pub struct ContainerMemoryWatch {
    /// The shared record the reading thread updates.
    state: Arc<Mutex<MemoryWatchState>>,
    /// The reading thread,
    /// taken once by stop so a repeated stop does nothing.
    thread: Mutex<Option<std::thread::JoinHandle<io::Result<()>>>>,
}

/// Lock one watch state,
/// recovering the record after a panic so callers still read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// state.lock()
/// ```
fn lock_memory_watch_state(state: &Mutex<MemoryWatchState>) -> MutexGuard<'_, MemoryWatchState> {
    return match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// Lock the watch's thread slot after a panic in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thread.lock()
/// ```
fn lock_memory_watch_thread(
    thread: &Mutex<Option<std::thread::JoinHandle<io::Result<()>>>>
) -> MutexGuard<'_, Option<std::thread::JoinHandle<io::Result<()>>>> {
    return match thread.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// Watch one container's own control group while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchContainerMemory({ containerId, root, userId, intervalMilliseconds = 100 })
/// ```
pub fn watch_container_memory(
    container_id: &str,
    root: Option<&Path>,
    user_id: Option<u32>,
    interval: Duration,
) -> ContainerMemoryWatch {
    let cgroup_path: PathBuf = container_cgroup_path_of(container_id, root, user_id);
    let state: Arc<Mutex<MemoryWatchState>> = Arc::new(Mutex::new(MemoryWatchState {
        last_read: ContainerMemoryRead::CgroupNotThere,
        stopped: false,
    }));
    let thread_state: Arc<Mutex<MemoryWatchState>> = Arc::clone(&state);
    let spawned = std::thread::Builder::new()
        .name(String::from("gate-memory-watch"))
        .spawn(move || -> io::Result<()> {
            loop {
                let previous: ContainerMemoryRead = {
                    let guard: MutexGuard<'_, MemoryWatchState> =
                        lock_memory_watch_state(&thread_state);
                    if guard.stopped {
                        return Ok(());
                    }
                    guard.last_read.clone()
                };
                let read: ContainerMemoryRead = read_container_memory(&cgroup_path, &previous)?;
                if let ContainerMemoryRead::Sample(sample) = read {
                    let mut guard: MutexGuard<'_, MemoryWatchState> =
                        lock_memory_watch_state(&thread_state);
                    guard.last_read = ContainerMemoryRead::Sample(sample);
                }
                std::thread::sleep(interval);
            }
        });
    let handle: Option<std::thread::JoinHandle<io::Result<()>>> = match spawned {
        Ok(joined) => Some(joined),
        Err(_) => None,
    };
    return ContainerMemoryWatch {
        state,
        thread: Mutex::new(handle),
    };
}

/// Methods reading and stopping one container memory watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watch.lastRead(); await watch.stop();
/// ```
impl ContainerMemoryWatch {
    /// The last whole reading the scope gave,
    /// or the not-there statement when it gave none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watch.lastRead()
    /// ```
    pub fn last_read(&self) -> ContainerMemoryRead {
        let guard: MutexGuard<'_, MemoryWatchState> = lock_memory_watch_state(&self.state);
        return guard.last_read.clone();
    }

    /// Stop reading and wait for the reading thread,
    /// answering any read error it met.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await watch.stop()
    /// ```
    pub fn stop(&self) -> io::Result<()> {
        {
            let mut guard: MutexGuard<'_, MemoryWatchState> = lock_memory_watch_state(&self.state);
            guard.stopped = true;
        }
        let taken: Option<std::thread::JoinHandle<io::Result<()>>> = {
            let mut slot = lock_memory_watch_thread(&self.thread);
            slot.take()
        };
        let handle: std::thread::JoinHandle<io::Result<()>> = match taken {
            Some(found) => found,
            None => return Ok(()),
        };
        return match handle.join() {
            Ok(result) => result,
            Err(_) => Err(io::Error::other(
                "the container memory watch thread panicked",
            )),
        };
    }
}

/// Stop the reading thread when a caller drops the watch without stopping it.
impl Drop for ContainerMemoryWatch {
    /// Stop the watch and ignore a read error at disposal.
    fn drop(&mut self) {
        let _ignored: io::Result<()> = self.stop();
    }
}

/// Sidecar tests for the watch and kill branches.
#[cfg(test)]
#[path = "gate_measurements_memory_tests.rs"]
mod tests;
