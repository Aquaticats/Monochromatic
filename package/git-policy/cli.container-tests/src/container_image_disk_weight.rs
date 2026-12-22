//! What:
//!  Entry points for the lowest disk-weight Podman arguments and the control-group support check.
//! Why:
//!  Every started container gets the lowest disk weight unless the environment switch turns it
//!  off or the machine's control groups cannot carry `io.weight`;
//!  the absence note names the skipped bound once.
//!  The shared constants and types live in one sibling,
//!  file probes in another and hierarchy checks in a third so those files depend one way only.
//!  Captured from `package/container-limit/core/src/index.ts` and its disk-weight files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // diskWeightArguments({ environment, controlGroupRoot, userId, rootful, stderr })
//! ```

/// Import the hierarchy probes called by the support dispatch.
use crate::container_image_cgroup_support::{
    hierarchy_version_of,
    rootful_support_of,
    rootless_support_of,
};
/// Import the hierarchy version type used by the support dispatch.
use crate::container_image_disk_weight_types::HierarchyVersion;
/// Re-export the disk-weight options,
/// support value and public constants.
pub use crate::container_image_disk_weight_types::{
    CFS_PERIOD_MICROSECONDS,
    CGROUP_ROOT,
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    DISK_WEIGHT_UNAVAILABLE_NOTE,
    DiskWeightOptions,
    DiskWeightSupport,
    LOWEST_DISK_WEIGHT,
};
/// Import filesystem reading for the process's effective account.
use std::fs;
/// Import the write sink interface for the absence note.
use std::io::Write;
/// Import the Unix owner field used when no user ID is injected.
use std::os::unix::fs::MetadataExt;
/// Import path types for the inspected root.
use std::path::Path;

/// The process's effective account,
/// read from `/proc/self` ownership.
fn effective_user_id() -> Option<u32> {
    match fs::metadata("/proc/self") {
        Ok(metadata) => return Some(metadata.uid()),
        Err(_) => return None,
    }
}

/// What the control-group hierarchy says about the disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightSupportOf({ controlGroupRoot = CGROUP_ROOT, userId, rootful }: DiskWeightOptions = {}): DiskWeightSupport
/// ```
pub fn disk_weight_support_of(
    control_group_root: &Path,
    user_id: Option<u32>,
    rootful: Option<bool>,
) -> DiskWeightSupport {
    let hierarchy: HierarchyVersion = hierarchy_version_of(control_group_root);
    if hierarchy == HierarchyVersion::Unclear {
        return DiskWeightSupport::Unclear;
    }
    if hierarchy == HierarchyVersion::V1 {
        return DiskWeightSupport::Absent;
    }
    // Account used when the caller injected none.
    let chosen_user: Option<u32> = match user_id {
        Some(value) => Some(value),
        None => effective_user_id(),
    };
    let is_rootful: bool = match rootful {
        Some(value) => value,
        None => chosen_user == Some(0),
    };
    if is_rootful {
        return rootful_support_of(control_group_root);
    }
    let account: u32 = match chosen_user {
        Some(value) => value,
        None => return DiskWeightSupport::Unclear,
    };
    return rootless_support_of(control_group_root, account);
}

/// Disk-weight arguments of a started container,
/// and the absence note when the weight is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightArguments(options: DiskWeightOptions): string[] {
///   if (options.environment.CONTAINER_LIMIT_DISK_WEIGHT === 'off') return [];
///   const support = diskWeightSupportOf(options);
///   if (support === 'absent') { stderr.write(NOTE + '\n'); return []; }
///   return [`--blkio-weight=${LOWEST_DISK_WEIGHT}`, `--cgroup-conf=io.weight=${LOWEST_DISK_WEIGHT}`];
/// }
/// ```
pub fn disk_weight_arguments(options: &mut DiskWeightOptions<'_>) -> Vec<String> {
    let switch: Option<&String> = options.environment.get(DISK_WEIGHT_SWITCH);
    if switch.map(String::as_str) == Some(DISK_WEIGHT_OFF) {
        return Vec::new();
    }
    let root: &Path = match options.control_group_root {
        Some(path) => path,
        None => Path::new(CGROUP_ROOT),
    };
    let support: DiskWeightSupport = disk_weight_support_of(root, options.user_id, options.rootful);
    if support == DiskWeightSupport::Absent {
        let note: String = format!("{DISK_WEIGHT_UNAVAILABLE_NOTE}\n");
        match options.stderr.as_mut() {
            Some(sink) => {
                let _ = sink.write_all(note.as_bytes());
            }
            None => {
                let mut standard_error = std::io::stderr();
                let _ = standard_error.write_all(note.as_bytes());
            }
        }
        return Vec::new();
    }
    return vec![
        format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
        format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
    ];
}

/// Sidecar tests for the disk-weight logic.
#[cfg(test)]
#[path = "container_image_disk_weight_tests.rs"]
mod tests;
