//! What:
//!  Arm 4's attach and arm 5's read-back:
//!  the context,
//!  the source,
//!  the read-only options,
//!  the exclusive create,
//!  the mount descriptor,
//!  its move onto the held slot descriptor,
//!  and the flags,
//!  source,
//!  filesystem and entries read back.
//! Why:
//!  The exclusive create is the freshness oracle:
//!  a matched extant superblock answers `EBUSY` before the dataset's mount path runs,
//!  and a kernel older than 6.6 refuses the command with `EOPNOTSUPP`,
//!  which the record keeps as a step that could not run
//!  (`doc/planning/cli-git-zfs-start-probe-design.md`,
//!  "The arms" and "Limits").
//!  The read-back proves the mount through the table,
//!  `fstatfs` and a bounded directory read,
//!  and never reads a file's content.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const attached = attachSnapshot(slotDescriptor, 'pool/dataset@ready'); // { mountId, mount }
//! ```

use super::probe_attach_verify::{
    AttachEvidence,
    verify_after_move,
};
use super::probe_call_error::CallError;
use super::probe_descriptor_calls::{
    NODEV_OPTION,
    NOSUID_OPTION,
    READ_ONLY_OPTION,
    SOURCE_OPTION,
    ZFS_FILESYSTEM,
    fsconfig_create,
    fsconfig_flag,
    fsconfig_text,
    fsmount,
    fsopen,
    move_mount_onto_descriptor,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_errno_and_reason_words_a_status_line_carries::probe_errno_names::errno_of;
use super::probe_mount_calls::mount_id_of;
use std::os::fd::AsRawFd;

/// What:
///  Why the attach stopped,
///  naming the step and the errno.
/// Why:
///  The worker writes one status line per step,
///  so the answer is the step that failed and the errno it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttachFailure = { step: Step; errno?: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttachFailure {
    /// The step that failed.
    pub step: super::probe_arms::ProbeStep,
    /// The errno the call answered,
    /// where it answered one.
    pub errno: Option<i32>,
}

impl AttachFailure {
    /// This failure as a status line's answer.
    pub fn errno_name(&self) -> Option<&'static str> {
        return self.errno.and_then(errno_of);
    }
}

/// The step one call is,
/// so a failure names it.
fn failed(
    step: super::probe_arms::ProbeStep,
    error: CallError,
) -> AttachFailure {
    return AttachFailure {
        step,
        errno: Some(error.errno),
    };
}

/// What:
///  Attach the configured source read-only through the held slot descriptor.
/// Why:
///  Every call is one step,
///  and the order is the design's:
///  context,
///  source,
///  options,
///  exclusive create,
///  mount descriptor,
///  move.
///  The worker keeps its own state in one value beside the step callback.
///  It answers an error when a call failed,
///  the read-back refused,
///  or the mount could not be read through `fstatfs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attachSnapshotWith(slot, source, context, onStep);
/// ```
pub(crate) fn attach_snapshot_with<Context>(
    slot: &std::os::fd::OwnedFd,
    slot_path: &std::path::Path,
    source: &str,
    keep_descriptor: bool,
    context: &mut Context,
    on_step: fn(&mut Context, super::probe_arms::ProbeStep),
) -> Result<AttachEvidence, AttachFailure> {
    use super::probe_arms::ProbeStep;
    let filesystem = match fsopen(ZFS_FILESYSTEM) {
        Ok(filesystem) => filesystem,
        Err(error) => return Err(failed(ProbeStep::AttachContext, error)),
    };
    on_step(context, ProbeStep::AttachContext);
    if let Err(error) = fsconfig_text(filesystem.as_raw_fd(), SOURCE_OPTION, source) {
        return Err(failed(ProbeStep::AttachSource, error));
    }
    on_step(context, ProbeStep::AttachSource);
    for option in [READ_ONLY_OPTION, NOSUID_OPTION, NODEV_OPTION] {
        if let Err(error) = fsconfig_flag(filesystem.as_raw_fd(), option) {
            return Err(failed(ProbeStep::AttachOptions, error));
        }
    }
    on_step(context, ProbeStep::AttachOptions);
    if let Err(error) = fsconfig_create(filesystem.as_raw_fd(), true) {
        return Err(failed(ProbeStep::AttachExclusiveCreate, error));
    }
    on_step(context, ProbeStep::AttachExclusiveCreate);
    let mount = match fsmount(filesystem.as_raw_fd()) {
        Ok(mount) => mount,
        Err(error) => return Err(failed(ProbeStep::AttachMountDescriptor, error)),
    };
    let mount_id: u64 = match mount_id_of(mount.as_raw_fd()) {
        Ok(number) => number,
        Err(_) => {
            return Err(AttachFailure {
                step: ProbeStep::AttachMountDescriptor,
                errno: Some(libc::ENOENT),
            });
        }
    };
    on_step(context, ProbeStep::AttachMountDescriptor);
    if let Err(error) = move_mount_onto_descriptor(mount.as_raw_fd(), slot.as_raw_fd()) {
        return Err(failed(ProbeStep::AttachPlace, error));
    }
    on_step(context, ProbeStep::AttachPlace);
    // The mount descriptor holds a reference on the mount, and a reference the worker keeps would make the unmount arm answer EBUSY.
    if keep_descriptor {
        std::mem::forget(mount);
    } else {
        drop(mount);
    }
    let evidence = match verify_after_move(slot_path, mount_id, source) {
        Ok(evidence) => evidence,
        Err(failure) => {
            return Err(AttachFailure {
                step: ProbeStep::VerifyMount,
                errno: failure.errno,
            });
        }
    };
    on_step(context, ProbeStep::VerifyMount);
    return Ok(evidence);
}

/// What:
///  The state one control's step function receives.
/// Why:
///  A control hands in a callable and keeps the attach path unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StepClosure { constructor(readonly onStep) {} }
/// ```
struct StepClosure<'a, OnStep: FnMut(super::probe_arms::ProbeStep)> {
    /// The callable the control hands in.
    on_step: &'a mut OnStep,
}

/// What:
///  Calls a control's callable with one attach step.
/// Why:
///  The attach path hands each step through this named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (context, step) => context.onStep(step)
/// ```
fn call_step_closure<OnStep: FnMut(super::probe_arms::ProbeStep)>(
    context: &mut StepClosure<'_, OnStep>,
    step: super::probe_arms::ProbeStep,
) {
    (context.on_step)(step);
}

/// What:
///  Attach the configured source read-only through the held slot descriptor.
/// Why:
///  A control supplies one callable that receives each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attachSnapshot(slot, source, onStep);
/// ```
///
/// # Errors
/// A call failed,
///  the read-back refused,
///  or the mount could not be read through `fstatfs`.
///
/// Each step's line is written by `on_step` as that call returns,
///  so a timeout inside a call names the call in flight rather than the last one that finished.
pub fn attach_snapshot<F: FnMut(super::probe_arms::ProbeStep)>(
    slot: &std::os::fd::OwnedFd,
    slot_path: &std::path::Path,
    source: &str,
    keep_descriptor: bool,
    mut on_step: F,
) -> Result<AttachEvidence, AttachFailure> {
    let mut context = StepClosure {
        on_step: &mut on_step,
    };
    return attach_snapshot_with(
        slot,
        slot_path,
        source,
        keep_descriptor,
        &mut context,
        call_step_closure::<F>,
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "probe_attach_arm_tests.rs"]
mod tests;
