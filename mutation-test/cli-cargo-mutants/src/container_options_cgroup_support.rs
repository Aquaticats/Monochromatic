//! What:
//!  Decide whether rootful or rootless Podman containers can carry io.weight in a cgroup tree.
//! Why:
//!  The least disk weight stays on an unclear hierarchy and drops only on a proved absence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { hierarchyVersionOf, rootfulSupportOf, rootlessSupportOf } from './disk-weight-support.ts';
//! ```

/// Import the cgroup file probes the checks call.
use crate::container_options_cgroup_files::{
    controllers_at,
    kernel_exposes_io_weight,
    list_includes_io,
    path_kind_of,
};
/// Import the cgroup file names and controller rules.
use crate::container_options_constants::{
    CGROUP_CONTROLLERS_FILE,
    CGROUP_SUBTREE_CONTROL_FILE,
    IO_WEIGHT_FILE,
    ROOTFUL_PARENT_NAMES,
};
/// Import the typed hierarchy and support results.
use crate::container_options_disk_weight_types::{
    DiskWeightSupport,
    HierarchyVersion,
    PathKind,
};
/// Import owned and borrowed path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `hierarchy_version_of` classifies the cgroup hierarchy mounted at a root.
/// Why:
///  Version one lacks io.weight and refuses the second disk-weight option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hierarchyVersionOf({ root }): 'v2' | 'v1' | 'unclear';
/// ```
pub(crate) fn hierarchy_version_of(root: &Path) -> HierarchyVersion {
    let root_kind: PathKind = path_kind_of(root);
    if root_kind != PathKind::Directory {
        return HierarchyVersion::Unclear;
    }
    let controllers_path: PathBuf = root.join(CGROUP_CONTROLLERS_FILE);
    let controllers_kind: PathKind = path_kind_of(controllers_path.as_path());
    if controllers_kind == PathKind::File {
        return HierarchyVersion::V2;
    }
    if controllers_kind == PathKind::Unreadable {
        return HierarchyVersion::Unclear;
    }
    let blkio_path: PathBuf = root.join("blkio");
    let blkio_kind: PathKind = path_kind_of(blkio_path.as_path());
    if blkio_kind == PathKind::Directory {
        return HierarchyVersion::V1;
    }
    let cpu_path: PathBuf = root.join("cpu");
    let cpu_kind: PathKind = path_kind_of(cpu_path.as_path());
    if cpu_kind == PathKind::Directory {
        return HierarchyVersion::V1;
    }
    let combined_path: PathBuf = root.join("cpu,cpuacct");
    let combined_kind: PathKind = path_kind_of(combined_path.as_path());
    if combined_kind == PathKind::Directory {
        return HierarchyVersion::V1;
    }
    return HierarchyVersion::Unclear;
}

/// What:
///  `rootful_support_of` checks a rootful container's cgroup parents for io.weight.
/// Why:
///  Rootful Podman works under machine.slice or libpod_parent and falls back to the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootfulSupportOf({ root }): DiskWeightSupport;
/// ```
pub(crate) fn rootful_support_of(root: &Path) -> DiskWeightSupport {
    let root_controllers_path: PathBuf = root.join(CGROUP_CONTROLLERS_FILE);
    let root_controllers: Option<bool> =
        list_includes_io(controllers_at(root_controllers_path.as_path()));
    let root_has_io: bool = match root_controllers {
        Some(value) => value,
        None => return DiskWeightSupport::Unclear,
    };
    if !root_has_io {
        return DiskWeightSupport::Absent;
    }
    let kernel_support: DiskWeightSupport = kernel_exposes_io_weight(root);
    if kernel_support == DiskWeightSupport::Absent {
        return DiskWeightSupport::Absent;
    }
    if kernel_support == DiskWeightSupport::Unclear {
        return DiskWeightSupport::Unclear;
    }
    for parent_name in ROOTFUL_PARENT_NAMES {
        let parent: PathBuf = root.join(parent_name);
        let parent_kind: PathKind = path_kind_of(parent.as_path());
        if parent_kind == PathKind::Missing {
            continue;
        }
        if parent_kind != PathKind::Directory {
            return DiskWeightSupport::Unclear;
        }
        let parent_controllers_path: PathBuf = parent.join(CGROUP_CONTROLLERS_FILE);
        let parent_controllers: Option<bool> =
            list_includes_io(controllers_at(parent_controllers_path.as_path()));
        let parent_has_io: bool = match parent_controllers {
            Some(value) => value,
            None => return DiskWeightSupport::Unclear,
        };
        if !parent_has_io {
            return DiskWeightSupport::Absent;
        }
        let parent_weight_path: PathBuf = parent.join(IO_WEIGHT_FILE);
        let parent_weight_kind: PathKind = path_kind_of(parent_weight_path.as_path());
        if parent_weight_kind == PathKind::File {
            return DiskWeightSupport::Available;
        }
        if parent_weight_kind == PathKind::Missing {
            return DiskWeightSupport::Absent;
        }
        return DiskWeightSupport::Unclear;
    }
    let subtree_path: PathBuf = root.join(CGROUP_SUBTREE_CONTROL_FILE);
    let subtree: Option<bool> = list_includes_io(controllers_at(subtree_path.as_path()));
    match subtree {
        Some(true) => return DiskWeightSupport::Available,
        _ => return DiskWeightSupport::Unclear,
    }
}

/// What:
///  `rootless_support_of` checks a rootless user manager and scope cgroup for io.weight.
/// Why:
///  Rootless Podman needs the io controller delegated to the user manager or its child slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootlessSupportOf({ root, userId }): DiskWeightSupport;
/// ```
pub(crate) fn rootless_support_of(
    root: &Path,
    user_id: u32,
) -> DiskWeightSupport {
    let kernel_support: DiskWeightSupport = kernel_exposes_io_weight(root);
    if kernel_support == DiskWeightSupport::Absent {
        return DiskWeightSupport::Absent;
    }
    let slice_name: String = format!("user-{user_id}.slice");
    let service_name: String = format!("user@{user_id}.service");
    let user_manager: PathBuf = root.join("user.slice").join(slice_name).join(service_name);
    let manager_kind: PathKind = path_kind_of(user_manager.as_path());
    if manager_kind != PathKind::Directory {
        return DiskWeightSupport::Unclear;
    }
    let manager_controllers_path: PathBuf = user_manager.join(CGROUP_CONTROLLERS_FILE);
    let manager_controllers: Option<bool> =
        list_includes_io(controllers_at(manager_controllers_path.as_path()));
    let manager_has_io: bool = match manager_controllers {
        Some(value) => value,
        None => return DiskWeightSupport::Unclear,
    };
    if !manager_has_io {
        return DiskWeightSupport::Absent;
    }
    let user_slice: PathBuf = user_manager.join("user.slice");
    let slice_kind: PathKind = path_kind_of(user_slice.as_path());
    if slice_kind == PathKind::Directory {
        let slice_controllers_path: PathBuf = user_slice.join(CGROUP_CONTROLLERS_FILE);
        let slice_controllers: Option<bool> =
            list_includes_io(controllers_at(slice_controllers_path.as_path()));
        let slice_has_io: bool = match slice_controllers {
            Some(value) => value,
            None => return DiskWeightSupport::Unclear,
        };
        if !slice_has_io {
            return DiskWeightSupport::Absent;
        }
        let slice_weight_path: PathBuf = user_slice.join(IO_WEIGHT_FILE);
        let slice_weight_kind: PathKind = path_kind_of(slice_weight_path.as_path());
        if slice_weight_kind == PathKind::File {
            return DiskWeightSupport::Available;
        }
        if slice_weight_kind == PathKind::Missing {
            return DiskWeightSupport::Absent;
        }
        return DiskWeightSupport::Unclear;
    }
    if slice_kind != PathKind::Missing {
        return DiskWeightSupport::Unclear;
    }
    let manager_weight_path: PathBuf = user_manager.join(IO_WEIGHT_FILE);
    let manager_weight_kind: PathKind = path_kind_of(manager_weight_path.as_path());
    if manager_weight_kind == PathKind::Missing {
        return DiskWeightSupport::Absent;
    }
    if manager_weight_kind != PathKind::File {
        return DiskWeightSupport::Unclear;
    }
    let subtree_path: PathBuf = user_manager.join(CGROUP_SUBTREE_CONTROL_FILE);
    let subtree: Option<bool> = list_includes_io(controllers_at(subtree_path.as_path()));
    match subtree {
        Some(true) => return DiskWeightSupport::Available,
        _ => return DiskWeightSupport::Unclear,
    }
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_cgroup_support_tests.rs"]
mod tests;
