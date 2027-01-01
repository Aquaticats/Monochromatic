//! What:
//!  The add's wait for the clone's mount,
//!  verified at the slot in the caller's own namespace.
//! Why:
//!  A clone that exists is not a mounted clone,
//!  and only the caller's view says
//!  whether the slot holds the clone's root
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Add and Git registration",
//!  step 4).
//!  The handler attaches through the durable intent and files a receipt,
//!  but the add reads the mount table through the slot itself:
//!  the wait must end on what the person's own namespace shows,
//!  and the receipt is the handler's account of the same fact.
//!  The deadline is the protocol's provisional request deadline,
//!  which step 22 sizes;
//!  a deadline is not cancellation,
//!  so the report says the request stays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const mount = waitForTheMount(slot, clone, PROVISIONAL_MOUNT_REQUEST_DEADLINE);
//! ```

use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attached_mount_identity::{
    MountIdentity,
    mount_identity_of,
};
/// Recovery advice shared with commands that wait for a receipt.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::the_words_of_a_receipt_wait::{
    MOUNT_EVENT_JOURNAL,
    NEXT_RETRY_AFTER_A_DEADLINE,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::{
    A_FEW_SECONDS,
    LivenessRead,
    TheRequestsLiveness,
    read_the_requests_liveness,
    the_ceiling_words,
    the_pool_of_a_clone_dataset,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// The wait's poll interval,
/// the protocol's own between two receipt reads.
pub const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// The bound on one add's wait,
/// the protocol's provisional mount-request deadline until step 22 sizes it.
pub const MOUNT_WAIT: Duration =
    crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_request_wait::PROVISIONAL_MOUNT_REQUEST_DEADLINE;

/// What:
///  The mount wait in force for this thread:
///  the shipped bound,
///  or one a control asked for on this thread.
/// Why:
///  A control of a proof that gets no mount answer needs the bound to pass in a moment,
///  without waiting thirty seconds or changing the process environment.
pub(crate) fn the_mount_wait() -> Duration {
    #[cfg(test)]
    if let Some(asked) = MOUNT_WAIT_FOR_THIS_THREAD.with(std::cell::Cell::get) {
        return asked;
    }
    return MOUNT_WAIT;
}

// A control's own mount wait for this thread.
#[cfg(test)]
thread_local! {
    /// The shortened bound this thread's mount waits use;
    /// nothing outside a control.
    static MOUNT_WAIT_FOR_THIS_THREAD: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
}

// A control's own answer to whether the clone stands mounted at its slot, for this thread.
#[cfg(test)]
thread_local! {
    /// Whether the slot shows the clone's mount on this thread;
    /// nothing outside a control.
    static THE_CLONE_STANDS_MOUNTED_FOR_THIS_THREAD: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// What:
///  Whether a slot shows the clone's mount,
///  stated by a control for this thread,
///  cleared when the value is dropped.
#[cfg(test)]
pub(crate) struct TheMountedAnswerForTheControl;

/// Clear the mounted answer this thread was given.
#[cfg(test)]
impl Drop for TheMountedAnswerForTheControl {
    fn drop(&mut self) {
        THE_CLONE_STANDS_MOUNTED_FOR_THIS_THREAD.with(|cell| {
            cell.set(None);
        });
    }
}

/// What:
///  State whether `the_mount_at` answers the clone's mount on this thread until the value is dropped.
/// Why:
///  A host control has no ZFS mount at its slot,
///  and the command that reads the kept path must still see the clone that path belongs to.
#[cfg(test)]
pub(crate) fn a_control_states_that_a_clone_is_mounted(
    stands: bool
) -> TheMountedAnswerForTheControl {
    THE_CLONE_STANDS_MOUNTED_FOR_THIS_THREAD.with(|cell| {
        cell.set(Some(stands));
    });
    return TheMountedAnswerForTheControl;
}

/// What:
///  A shortened mount wait for this thread,
///  cleared when the value is dropped.
#[cfg(test)]
pub(crate) struct TheMountWaitForTheControl;

/// Clear the shortened mount wait this thread was given.
#[cfg(test)]
impl Drop for TheMountWaitForTheControl {
    fn drop(&mut self) {
        MOUNT_WAIT_FOR_THIS_THREAD.with(|cell| {
            cell.set(None);
        });
    }
}

/// What:
///  Shorten this thread's mount wait to `within` until the returned value is dropped.
#[cfg(test)]
pub(crate) fn a_control_shortens_the_mount_wait_to(within: Duration) -> TheMountWaitForTheControl {
    MOUNT_WAIT_FOR_THIS_THREAD.with(|cell| {
        cell.set(Some(within));
    });
    return TheMountWaitForTheControl;
}

/// What:
///  The slot's own mount,
///  once it shows the clone's root.
/// Why:
///  The mount's source names the dataset,
///  its mount point names the slot,
///  and its identity is what the verification compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountedHere = { mount: MountIdentity; waited: Duration };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MountedHere {
    /// The mount the slot holds.
    pub mount: MountIdentity,
    /// How long the wait took.
    pub waited: Duration,
}

/// What:
///  Wait until the slot shows the clone's own mount,
///  or report what it showed.
/// Why:
///  The one fact that ends the wait is the caller's own mount view:
///  a source that is the clone's dataset and a mount point that is the slot.
///  The pause holds this command's own thread,
///  which runs no task of the runtime;
///  the guard's exception list names it for that reason and awaits it when the route is a task
///  (`checking_the_source_tree_against_the_rules/blocking_code_off_the_runtime_rules_tests.rs`).
///
/// # Errors
/// The deadline passed,
/// or the slot cannot be opened.
pub fn wait_for_the_mount(
    slot: &Path,
    clone: &str,
    still_waiting: impl FnMut(Duration),
) -> Result<MountedHere, String> {
    return wait_for_the_mount_with(
        slot,
        clone,
        still_waiting,
        &TheRequestsLiveness::live(the_pool_of_a_clone_dataset(clone)),
        the_mount_wait(),
    );
}

/// What:
///  The wait over a given liveness probe and bound.
/// Why:
///  A control hands in a stand-in pool file and a short bound,
///  so it sees the wait go on past its deadline while the clone's pool writes slowly
///  and end at it with the words that name both dead states.
///
/// # Errors
/// The deadline passed while the request was dead,
/// or the slot cannot be opened.
pub(super) fn wait_for_the_mount_with(
    slot: &Path,
    clone: &str,
    mut still_waiting: impl FnMut(Duration),
    liveness: &TheRequestsLiveness<'_>,
    bound: Duration,
) -> Result<MountedHere, String> {
    let started: Instant = Instant::now();
    let mut told_why: bool = false;
    let mut last: String;
    loop {
        match one_look(slot, clone) {
            Ok(Some(mount)) => {
                return Ok(MountedHere {
                    mount,
                    waited: started.elapsed(),
                });
            }
            Ok(None) => last = format!("the slot shows no mount of {clone}"),
            Err(reason) => last = reason,
        }
        let elapsed = started.elapsed();
        still_waiting(elapsed);
        if elapsed >= liveness.ceiling {
            let why: String = the_ceiling_words(liveness);
            return Err(format!(
                "{} {why}.",
                the_missing_mount_at_the_deadline(slot, clone, &last, elapsed)
            ));
        }
        if elapsed >= A_FEW_SECONDS
            && !told_why
            && let LivenessRead::Alive {
                why,
            } = read_the_requests_liveness(liveness)
        {
            told_why = true;
            warn(
                "worktreeAddMountWait",
                format!(
                    "the add's wait for the mount at {} goes on after {} s: {why}; it ends when the clone is mounted or the pool's slow write group and root's pass are over",
                    slot.display(),
                    elapsed.as_secs()
                )
                .as_str(),
            );
        }
        let pause: Duration = if elapsed < bound {
            POLL_INTERVAL.min(bound.saturating_sub(elapsed))
        } else {
            match read_the_requests_liveness(liveness) {
                LivenessRead::Alive {
                    ..
                } => POLL_INTERVAL,
                LivenessRead::NotAlive {
                    why,
                } => {
                    return Err(format!(
                        "{} {why}.",
                        the_missing_mount_at_the_deadline(slot, clone, &last, elapsed)
                    ));
                }
            }
        };
        std::thread::sleep(pause);
    }
}

/// What:
///  The refusal when the command never saw the clone mounted at its slot.
///
/// Why:
///  A pending request can outlive the add.
///  A late mount cannot resume the interrupted work that would prepare the Git files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = theMissingMountAtTheDeadline(slot, clone, last);
/// ```
fn the_missing_mount_at_the_deadline(
    slot: &Path,
    clone: &str,
    last: &str,
    bound: Duration,
) -> String {
    return format!(
        "the clone {clone} was not mounted at {} within {} milliseconds, so the fill cannot see the clone in this command's namespace; {last}. The durable mount request stays on the clone and a later sweep may still act on it.{NEXT_RETRY_AFTER_A_DEADLINE} Keep the slot unused because a later mount does not finish the add. The clone can still contain the checkout's copied `.git` directory. From the original checkout, inspect the mount and run `git monochromatic-git-policy-cli doctor`. Its `zfs: unresolved-requests:` check compares the requests it can read with this boot's receipts. {MOUNT_EVENT_JOURNAL} For startup check `journalctl --boot --unit=reconcile-git-worktree-clone-mounts.service` where installed. Once the requested clone is mounted at this slot and its request is answered, repeat the same `git worktree add` from the original checkout to finish preparing it. Check that command succeeds before using the slot.",
        slot.display(),
        bound.as_millis()
    );
}

/// One look at the slot's mount.
fn one_look(
    slot: &Path,
    clone: &str,
) -> Result<Option<MountIdentity>, String> {
    let folder: std::fs::File = match std::fs::File::open(slot) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the slot {} cannot be opened ({error})",
                slot.display()
            ));
        }
    };
    let mount: MountIdentity = match mount_identity_of(&folder) {
        Ok(mount) => mount,
        Err(refusal) => {
            return Err(format!(
                "the slot's mount cannot be read ({})",
                refusal.message()
            ));
        }
    };
    if mount.source != clone || mount.mount_point != slot || mount.file_system_type != "zfs" {
        return Ok(None);
    }
    return Ok(Some(mount));
}

/// What:
///  The slot's mount as a resume finds it,
///  without waiting.
/// Why:
///  A resumed add reads whether its clone is mounted before it decides where it is,
///  and a slot that shows the clone is the state the phase records.
///
/// # Errors
/// The slot or its mount cannot be read.
pub fn the_mount_at(
    slot: &Path,
    clone: &str,
) -> Result<Option<MountIdentity>, String> {
    // What: `if let` runs the block only when the thread holds a control's answer.
    // Why:  A host control has no ZFS mount to show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stated !== undefined) return stated ? fakeMount : undefined;
    // ```
    #[cfg(test)]
    if let Some(stands) = THE_CLONE_STANDS_MOUNTED_FOR_THIS_THREAD.with(std::cell::Cell::get) {
        if !stands {
            return Ok(None);
        }
        // What: `MountIdentity` carries the kernel's mount facts; a control's stand-in names the slot and clone alone.
        // Why:  The reader asks only whether a mount is present.
        return Ok(Some(MountIdentity {
            mount_id: 0,
            parent_mount_id: 0,
            mount_point: slot.to_path_buf(),
            source: String::from(clone),
            file_system_type: String::from("zfs"),
            device: 0,
            inode: 0,
            observed_path: slot.to_path_buf(),
        }));
    }
    return one_look(slot, clone);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_mount_tests.rs"]
mod tests;
