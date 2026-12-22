//! What:
//!  The registry of process groups that have started and not yet settled,
//!  and the group kill used by every running handle.
//! Why:
//!  A scenario timeout calls `killActiveGroups` to stop every group the harness started,
//!  exactly as the TypeScript module keeps one module-level set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const activeGroups = new Set<() => void>();
//! killActiveGroups();
//! ```

/// Import reference counting for the group handles held by both the handle and the registry.
/// What:
///     `Arc` shares one `ActiveGroup` between the running process and the registry.
/// Why:
///     Either side may finish first and the other still needs the group number and identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = { id, pid };
/// ```
use std::sync::Arc;

/// Import the mutex that guards the process-wide active group list.
/// What:
///     `Mutex<Vec<Arc<ActiveGroup>>>` serializes insertion and removal.
/// Why:
///     Tests and scenarios may start or settle groups from different threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const activeGroups = new Set<() => void>();
/// ```
use std::sync::Mutex;

/// Import the atomic counter that gives each group a unique registry identity.
/// What:
///     `AtomicU64` issues increasing ids without a lock.
/// Why:
///     Removing a settled group must not remove another group that reused its process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextEntry = 0;
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the signal type and the group killer from the approved process library.
/// What:
///     `Signal::KILL` names `SIGKILL` and `kill_process_group` calls `kill(-pid, sig)`.
/// Why:
///     One syscall ends the leader and every descendant that shares its process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(-pid, 'SIGKILL');
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
};

/// Import the errno value that says the group is already gone.
/// What:
///     `Errno::SRCH` is `ESRCH`,
/// which the TypeScript kill ignores.
/// Why:
///     Ending a group that already exited is the state killing aims for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (error.code === 'ESRCH') return;
/// ```
use rustix::io::Errno;

/// What:
///  One process group started by the runner.
/// Why:
///  The registry and the running handle share its identity and group number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { id: number; pid: number }
/// ```
pub(crate) struct ActiveGroup {
    /// Unique registry identity used to remove this entry when it settles.
    pub(crate) id: u64,
    /// Group leader process number,
    /// which is also the process group number.
    pub(crate) pid: i32,
}

/// What:
///  Every started group that has not settled yet.
/// Why:
///  `kill_active_groups` snapshots and kills every live entry in this one process-wide list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const activeGroups = new Set<() => void>();
/// ```
static ACTIVE_GROUPS: Mutex<Vec<Arc<ActiveGroup>>> = Mutex::new(Vec::new());

/// What:
///  The next group identity to hand out.
/// Why:
///  A process number may be reused after a group settles,
///  so removal must match the identity rather than only the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextGroupId = 1;
/// ```
static NEXT_GROUP_ID: AtomicU64 = AtomicU64::new(1);

/// What:
///  Register one newly started process group.
/// Why:
///  `kill_active_groups` must find it before any timeout can run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// activeGroups.add(killGroup);
/// ```
pub(crate) fn register_active_group(pid: i32) -> Arc<ActiveGroup> {
    let id: u64 = NEXT_GROUP_ID.fetch_add(1, Ordering::SeqCst);
    let group: Arc<ActiveGroup> = Arc::new(ActiveGroup {
        id,
        pid,
    });
    let mut entries = match ACTIVE_GROUPS.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    entries.push(Arc::clone(&group));
    return group;
}

/// What:
///  Remove a settled group from the registry.
/// Why:
///  A settled process must no longer be counted or killed by a later timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// activeGroups.delete(killGroup);
/// ```
pub(crate) fn remove_active_group(id: u64) {
    let mut entries = match ACTIVE_GROUPS.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    entries.retain(|entry| return entry.id != id);
}

/// What:
///  Send `SIGKILL` to one process group and ignore an already absent group.
/// Why:
///  The TypeScript `killGroup` catches only `ESRCH` and rethrows every other refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(-pid, 'SIGKILL'); }
/// catch (error) { if (error.code !== 'ESRCH') throw error; }
/// ```
pub(crate) fn kill_process_group_pid(pid: i32) -> Result<(), String> {
    let group = match Pid::from_raw(pid) {
        Some(found) => found,
        None => return Ok(()),
    };
    return match kill_process_group(group, Signal::KILL) {
        Ok(()) => Ok(()),
        Err(Errno::SRCH) => Ok(()),
        Err(error) => Err(format!(
            "could not send SIGKILL to process group {pid}: {error}"
        )),
    };
}

/// What:
///  Kill every group that has not settled and report how many were signalled.
/// Why:
///  A scenario timeout calls this after a failed wait so nothing the harness started outlives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function killActiveGroups(): number {
///   const groups = [...activeGroups];
///   groups.forEach(kill => kill());
///   return groups.length;
/// }
/// ```
pub fn kill_active_groups() -> Result<usize, String> {
    let groups: Vec<Arc<ActiveGroup>> = match ACTIVE_GROUPS.lock() {
        Ok(entries) => entries.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    };
    let count: usize = groups.len();
    for group in groups {
        kill_process_group_pid(group.pid)?;
    }
    return Ok(count);
}
