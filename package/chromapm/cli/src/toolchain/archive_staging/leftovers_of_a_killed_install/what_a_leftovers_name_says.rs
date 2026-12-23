//! What:
//! The fields a hidden sibling's name carries,
//! and what those fields say about the installer that wrote it:
//! whether that installer is known to have ended,
//! and whether it may still be running.
//! Why:
//! The name is the whole record a later install reads about a kill,
//! because a process killed at any instruction is normal on this host,
//! so every question the recovery asks of an installer is a question asked of this record,
//! and reading it beside the algorithm that works on it would make that algorithm too long to read at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-leftovers-name-says.ts
//! function parseName(entry: string): [string, Holds, Owner | undefined] | undefined;
//! function isGone(sibling: Leftover): boolean;
//! function mayStillBeRunning(sibling: Leftover): boolean;
//! ```

/// Imports the owner of a hidden sibling,
/// and the answers to the question whether its installer still runs.
use super::super::the_owner_of_a_hidden_sibling::{
    Liveness,
    Owner,
};
/// Imports the check on the boot field of a name.
use super::super::start_time_and_boot_id_format::is_boot_id;
/// Imports what one hidden sibling holds,
/// the purpose each of those is written with,
/// and the hidden sibling itself.
use super::{
    Holds,
    Leftover,
    holds_of,
};

/// What:
/// The fields of a hidden sibling's name,
/// read from the end of the name,
/// or nothing when the name is not one this scheme writes.
/// Why:
/// The name is the whole record,
/// and a version directory's own name may hold dots,
/// so the purpose and the fields naming the installer are read from the right.
/// The newest shape carries the process id,
/// its start time,
/// the process namespace and the boot;
/// a name from the release before this one carries the process id and start time only,
/// and a name from the release before that carries the process id alone.
/// The two older shapes cannot be judged by this reader,
/// so they are still read,
/// named,
/// and left where they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseName(entry: string): [string, Holds, Owner | undefined] | undefined
/// ```
pub(super) fn parse_name(entry: &str) -> Option<(String, Holds, Option<Owner>)> {
    let stem: &str = entry.strip_prefix('.')?;
    let parts: Vec<&str> = stem.split('.').collect();
    // What: the newest shape ends in the purpose, process id, start, namespace and boot.
    // Why: a name with all four facts is the only one this reader may judge against its own.
    if let [rest @ .., purpose, pid, started, namespace, boot] = parts.as_slice()
        && !rest.is_empty()
        && let Some(holds) = holds_of(purpose)
        && let Ok(number) = pid.parse::<u32>()
        && let Ok(moment) = started.parse::<u64>()
        && let Ok(space) = namespace.parse::<u64>()
        && is_boot_id(boot)
    {
        return Some((
            rest.join("."),
            holds,
            Some(Owner {
                pid: number,
                started: moment,
                boot: Some((*boot).to_string()),
                namespace: Some(space),
            }),
        ));
    }
    // What: the shape the release before this one wrote ends in the purpose, process id and start time.
    // Why: without the boot and namespace it cannot be judged, but it is still one of this tool's names.
    if let [rest @ .., purpose, pid, started] = parts.as_slice()
        && !rest.is_empty()
        && let Some(holds) = holds_of(purpose)
        && let Ok(number) = pid.parse::<u32>()
        && let Ok(moment) = started.parse::<u64>()
    {
        return Some((
            rest.join("."),
            holds,
            Some(Owner {
                pid: number,
                started: moment,
                boot: None,
                namespace: None,
            }),
        ));
    }
    // What: the oldest shape ends in the purpose and process id alone.
    // Why: it carries no fact this reader can judge, so it keeps an owner of nothing.
    if let [rest @ .., purpose, pid] = parts.as_slice()
        && !rest.is_empty()
        && let Some(holds) = holds_of(purpose)
        && pid.parse::<u32>().is_ok()
    {
        return Some((rest.join("."), holds, None));
    }
    return None;
}

/// Whether the installer that made this hidden sibling is known to have ended.
/// A sibling its installer cannot be judged against is never treated as gone.
pub(super) fn is_gone(sibling: &Leftover) -> bool {
    return sibling.liveness() == Liveness::Gone;
}

/// What:
/// Whether the installer that made this hidden sibling may still be running,
/// whether the system reports it running or this reader cannot judge it.
/// Why:
/// A copy put at the version's name while an installer is between its claim and its publish makes that installer's
/// rename fail,
/// and the finished copy of an install that is not this build's is then lost rather than retried;
/// so a name this reader cannot judge is treated as a live installer would be.
/// The one name this leaves out is a name from an earlier build's shape,
/// which carries neither a boot nor a namespace:
/// no install ever removes such a name,
/// so waiting for it would keep the copy of a killed install aside for ever,
/// and putting the copy back costs nothing once a publish of this build replaces a name that appeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mayStillBeRunning(sibling: Leftover): boolean {
///   const answer = sibling.liveness();
///   if (answer === 'running') return true;
///   if (answer === 'gone') return false;
///   return sibling.owner?.carriesThisBootsIdentifier() === true;
/// }
/// ```
pub(super) fn may_still_be_running(sibling: &Leftover) -> bool {
    return match sibling.liveness() {
        Liveness::Running => true,
        Liveness::Gone => false,
        Liveness::Unknown(_) => sibling
            .owner
            .as_ref()
            .is_some_and(|owner| return owner.carries_this_boots_identifier()),
    };
}
