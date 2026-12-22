//! What:
//!  Whether rootful or rootless Podman containers can carry `io.weight` in an injected cgroup hierarchy.
//! Why:
//!  The disk-weight arguments stay on a layout the probe cannot recognise,
//!  and are dropped only
//!  when the hierarchy proves `io.weight` is absent.
//!  These checks read the same files on cgroup v1
//!  and v2,
//!  rootful and rootless.
//!  Captured from `package/container-limit/core/src/disk-weight-support.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { diskWeightSupportOf } from './disk-weight-support.ts';
//! ```

/// Import the file probes this check reads.
use crate::container_image_cgroup_files::{
    controllers_at,
    kernel_exposes_io_weight,
    list_includes_io,
    path_kind_of,
};
/// Import the shared constants and result types.
use crate::container_image_disk_weight_types::{
    CGROUP_CONTROLLERS_FILE,
    CGROUP_SUBTREE_CONTROL_FILE,
    DiskWeightSupport,
    HierarchyVersion,
    IO_WEIGHT_FILE,
    PathKind,
    ROOTFUL_PARENT_NAMES,
};
/// Import owned and borrowed path types.
use std::path::{
    Path,
    PathBuf,
};

/// Which cgroup hierarchy version is mounted at a root.
pub(crate) fn hierarchy_version_of(root: &Path) -> HierarchyVersion {
    let root_kind: PathKind = path_kind_of(root);
    if root_kind != PathKind::Directory {
        return HierarchyVersion::Unclear;
    }
    let controllers_kind: PathKind = path_kind_of(&root.join(CGROUP_CONTROLLERS_FILE));
    if controllers_kind == PathKind::File {
        return HierarchyVersion::V2;
    }
    if controllers_kind == PathKind::Unreadable {
        return HierarchyVersion::Unclear;
    }
    let blkio_kind: PathKind = path_kind_of(&root.join("blkio"));
    if blkio_kind == PathKind::Directory {
        return HierarchyVersion::V1;
    }
    let cpu_kind: PathKind = path_kind_of(&root.join("cpu"));
    if cpu_kind == PathKind::Directory {
        return HierarchyVersion::V1;
    }
    let combined_kind: PathKind = path_kind_of(&root.join("cpu,cpuacct"));
    if combined_kind == PathKind::Directory {
        return HierarchyVersion::V1;
    }
    return HierarchyVersion::Unclear;
}

/// Whether a rootful Podman container's cgroup can carry `io.weight`.
pub(crate) fn rootful_support_of(root: &Path) -> DiskWeightSupport {
    let root_controllers: Option<bool> =
        list_includes_io(controllers_at(&root.join(CGROUP_CONTROLLERS_FILE)));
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
        let parent_kind: PathKind = path_kind_of(&parent);
        if parent_kind == PathKind::Missing {
            continue;
        }
        if parent_kind != PathKind::Directory {
            return DiskWeightSupport::Unclear;
        }
        let parent_controllers: Option<bool> =
            list_includes_io(controllers_at(&parent.join(CGROUP_CONTROLLERS_FILE)));
        let parent_has_io: bool = match parent_controllers {
            Some(value) => value,
            None => return DiskWeightSupport::Unclear,
        };
        if !parent_has_io {
            return DiskWeightSupport::Absent;
        }
        let parent_weight_kind: PathKind = path_kind_of(&parent.join(IO_WEIGHT_FILE));
        if parent_weight_kind == PathKind::File {
            return DiskWeightSupport::Available;
        }
        if parent_weight_kind == PathKind::Missing {
            return DiskWeightSupport::Absent;
        }
        return DiskWeightSupport::Unclear;
    }
    let subtree: Option<bool> =
        list_includes_io(controllers_at(&root.join(CGROUP_SUBTREE_CONTROL_FILE)));
    match subtree {
        Some(true) => return DiskWeightSupport::Available,
        _ => return DiskWeightSupport::Unclear,
    }
}

/// Whether a rootless Podman container's cgroup can carry `io.weight`.
pub(crate) fn rootless_support_of(
    root: &Path,
    user_id: u32,
) -> DiskWeightSupport {
    if kernel_exposes_io_weight(root) == DiskWeightSupport::Absent {
        return DiskWeightSupport::Absent;
    }
    let user_manager: PathBuf = root
        .join("user.slice")
        .join(format!("user-{user_id}.slice"))
        .join(format!("user@{user_id}.service"));
    let manager_kind: PathKind = path_kind_of(&user_manager);
    if manager_kind != PathKind::Directory {
        return DiskWeightSupport::Unclear;
    }
    let manager_controllers: Option<bool> =
        list_includes_io(controllers_at(&user_manager.join(CGROUP_CONTROLLERS_FILE)));
    let manager_has_io: bool = match manager_controllers {
        Some(value) => value,
        None => return DiskWeightSupport::Unclear,
    };
    if !manager_has_io {
        return DiskWeightSupport::Absent;
    }
    let user_slice: PathBuf = user_manager.join("user.slice");
    let slice_kind: PathKind = path_kind_of(&user_slice);
    if slice_kind == PathKind::Directory {
        let slice_controllers: Option<bool> =
            list_includes_io(controllers_at(&user_slice.join(CGROUP_CONTROLLERS_FILE)));
        let slice_has_io: bool = match slice_controllers {
            Some(value) => value,
            None => return DiskWeightSupport::Unclear,
        };
        if !slice_has_io {
            return DiskWeightSupport::Absent;
        }
        let slice_weight_kind: PathKind = path_kind_of(&user_slice.join(IO_WEIGHT_FILE));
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
    let manager_weight_kind: PathKind = path_kind_of(&user_manager.join(IO_WEIGHT_FILE));
    if manager_weight_kind == PathKind::Missing {
        return DiskWeightSupport::Absent;
    }
    if manager_weight_kind != PathKind::File {
        return DiskWeightSupport::Unclear;
    }
    let subtree: Option<bool> = list_includes_io(controllers_at(
        &user_manager.join(CGROUP_SUBTREE_CONTROL_FILE),
    ));
    match subtree {
        Some(true) => return DiskWeightSupport::Available,
        _ => return DiskWeightSupport::Unclear,
    }
}
