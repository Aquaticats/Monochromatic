//! What:
//!  Arm 2's four refusal controls:
//!  the walk that must not follow a symbolic link,
//!  the one that must not leave the tree through `..`,
//!  the one that must not cross into another mount,
//!  and the one that must not open a folder replaced under its recorded identity.
//! Why:
//!  Each refusal is what the product's walk promises a caller,
//!  and each one must refuse with the answer the measured refusal gave,
//!  so a control that attached,
//!  or refused with another errno,
//!  fails this arm rather than passing it
//!  (`doc/planning/cli-git-zfs-start-probe-design.md`,
//!  "The arms" and M5).
//!  The success control sits beside these in `probe_walk_arm.rs`:
//!  the walk it takes reached the slot and recorded its identity before these ran,
//!  so a walk that refuses everything fails its own arm.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refuseALink(scratch, slot); refuseAnEscape(scratch); refuseACrossing(scratch); refuseAChangedIdentity(scratch);
//! ```

use super::probe_call_error::CallError;
use super::probe_open_beneath::open_directory_beneath;
use super::probe_walk_arm::{
    BOUND_NAME,
    REFUSAL_TREE,
    WalkFailure,
    errno_of_call,
    walk_call,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::symlink_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The symbolic link that must refuse with `ELOOP`.
pub const LINK_NAME: &str = "link";
/// The folder whose identity is recorded and then replaced.
pub const REPLACED_NAME: &str = "replaced";
/// The name the replaced folder is moved to,
/// which is how its identity changes under the recorded one.
pub const REPLACED_ELSEWHERE_NAME: &str = "replaced-elsewhere";
/// What:
///  Run the four refusal controls inside the probe's own tree,
///  each of which must refuse and must refuse with the design's own answer.
/// Why:
///  A control that attached would make the walk's refusals unproven,
///  and the success control is the walk above,
///  which opened the slot before these ran.
///
/// # Errors
/// A call failed or a control did not refuse as designed.
pub fn refusal_controls(
    scratch: &Path,
    slot: &Path,
) -> Result<(), WalkFailure> {
    let root: std::fs::File = match open_root(scratch) {
        Ok(root) => root,
        Err(error) => return Err(walk_call("open_root", &error)),
    };
    let refusal: std::fs::File = match open_directory_at(&root, OsStr::new(REFUSAL_TREE)) {
        Ok(refusal) => refusal,
        Err(error) => return Err(walk_call("open_directory_at", &error)),
    };
    if let Err(error) = symlink_at(slot, &refusal, OsStr::new(LINK_NAME)) {
        return Err(walk_call("symlink_at", &error));
    }
    match open_directory_at(&refusal, OsStr::new(LINK_NAME)) {
        Ok(_) => {
            return Err(WalkFailure::Control {
                control: "link",
                errno: None,
            });
        }
        Err(error) if errno_of_call(&error) == Some(libc::ELOOP) => {}
        Err(error) => {
            return Err(WalkFailure::Control {
                control: "link",
                errno: errno_of_call(&error),
            });
        }
    }
    match open_directory_beneath(&root, "../escape") {
        Ok(_) => {
            return Err(WalkFailure::Control {
                control: "escape",
                errno: None,
            });
        }
        Err(CallError {
            errno,
            ..
        }) if errno == libc::EXDEV => {}
        Err(CallError {
            errno,
            ..
        }) => {
            return Err(WalkFailure::Control {
                control: "escape",
                errno: Some(errno),
            });
        }
    }
    if let Err(error) = super::probe_mount_calls::bind_mount(slot, bound_slot_of(scratch).as_path())
    {
        return Err(WalkFailure::Call {
            call: error.call,
            errno: Some(error.errno),
        });
    }
    match open_beneath_components(&root, &[REFUSAL_TREE, BOUND_NAME, "slot"]) {
        Ok(_) => {
            return Err(WalkFailure::Control {
                control: "crossing",
                errno: None,
            });
        }
        Err(errno) if errno == Some(libc::EXDEV) => {}
        Err(errno) => {
            return Err(WalkFailure::Control {
                control: "crossing",
                errno,
            });
        }
    }
    let replaced: PathBuf = scratch.join(REFUSAL_TREE).join(REPLACED_NAME);
    if let Err(error) = std::fs::create_dir_all(replaced.as_path()) {
        return Err(walk_call("mkdir", &error));
    }
    let original = match open_directory_at(&refusal, OsStr::new(REPLACED_NAME)) {
        Ok(directory) => directory,
        Err(error) => return Err(walk_call("open_directory_at", &error)),
    };
    let recorded: ObjectId = match identity_of(&original) {
        Ok(recorded) => recorded,
        Err(error) => return Err(walk_call("identity_of", &error)),
    };
    if let Err(error) = std::fs::rename(
        replaced.as_path(),
        scratch
            .join(REFUSAL_TREE)
            .join(REPLACED_ELSEWHERE_NAME)
            .as_path(),
    ) {
        return Err(walk_call("rename", &error));
    }
    if let Err(error) = std::fs::create_dir_all(replaced.as_path()) {
        return Err(walk_call("mkdir", &error));
    }
    let replacement = match open_directory_at(&refusal, OsStr::new(REPLACED_NAME)) {
        Ok(directory) => directory,
        Err(error) => return Err(walk_call("open_directory_at", &error)),
    };
    let now: ObjectId = match identity_of(&replacement) {
        Ok(value) => value,
        Err(error) => return Err(walk_call("identity_of", &error)),
    };
    return if now == recorded {
        Err(WalkFailure::Control {
            control: "changed identity",
            errno: None,
        })
    } else {
        Ok(())
    };
}

/// The bound control's mount point inside the scratch tmpfs.
fn bound_slot_of(scratch: &Path) -> PathBuf {
    return scratch.join(REFUSAL_TREE).join(BOUND_NAME).join("slot");
}

/// Walk one component at a time beneath the held root and answer the errno of the first refusal.
fn open_beneath_components(
    root: &std::fs::File,
    components: &[&str],
) -> Result<(), Option<i32>> {
    let mut held: std::fs::File = match root.try_clone() {
        Ok(held) => held,
        Err(error) => return Err(errno_of_call(&error)),
    };
    for component in components {
        match open_directory_at(&held, OsStr::new(component)) {
            Ok(next) => held = next,
            Err(error) => return Err(errno_of_call(&error)),
        }
    }
    return Ok(());
}
