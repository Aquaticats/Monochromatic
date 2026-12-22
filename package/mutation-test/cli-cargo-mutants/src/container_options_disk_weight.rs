//! What:
//!  Public entry points for the disk-weight arguments and the cgroup support check.
//! Why:
//!  Started containers carry the lowest weight unless the switch is off or the machine proved it absent,
//!  and the absence note names the skipped bound once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { diskWeightSupportOf, diskWeightArguments } from '@monochromatic-dev/container-limit-core/ts';
//! ```

/// Import the hierarchy checks the support dispatch calls.
use crate::container_options_cgroup_support::{
    hierarchy_version_of,
    rootful_support_of,
    rootless_support_of,
};
/// Import the shared constants used by the weight arguments and default root.
use crate::container_options_constants::{
    CGROUP_ROOT,
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    DISK_WEIGHT_UNAVAILABLE_NOTE,
    LOWEST_DISK_WEIGHT,
};
/// Re-export the disk-weight options record beside its entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { DiskWeightOptions } from './disk-weight-options.ts';
/// ```
pub use crate::container_options_disk_weight_types::DiskWeightOptions;
/// Re-export the disk-weight support value beside its function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { DiskWeightSupport } from './disk-weight-options.ts';
/// ```
pub use crate::container_options_disk_weight_types::DiskWeightSupport;
/// Import the typed hierarchy result.
use crate::container_options_disk_weight_types::HierarchyVersion;
/// Import filesystem metadata for the process effective account.
use std::fs;
/// Import the write trait for the absence note.
use std::io::Write;
/// Import the Unix owner field that stands for the effective account.
use std::os::unix::fs::MetadataExt;
/// Import path types for injected roots.
use std::path::Path;

/// What:
///  `effective_user_id` reads the account that owns this process directory.
/// Why:
///  The rootless cgroup path embeds the effective account number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.geteuid() ?? process.getuid();
/// ```
fn effective_user_id() -> Option<u32> {
    let metadata_result: Result<fs::Metadata, std::io::Error> = fs::metadata("/proc/self");
    let metadata: fs::Metadata = match metadata_result {
        Ok(value) => value,
        Err(_) => return None,
    };
    // The process directory belongs to the effective account on Linux.
    return Some(metadata.uid());
}

/// What:
///  `disk_weight_support_of` reports whether a cgroup tree can carry io.weight.
/// Why:
///  The version,
///  account and rootful choice decide which cgroup path proves support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightSupportOf({ controlGroupRoot = CGROUP_ROOT, userId, rootful } = {}): DiskWeightSupport;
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
    // Use the injected account or read this process's effective account.
    let chosen_user: Option<u32> = match user_id {
        Some(value) => Some(value),
        None => effective_user_id(),
    };
    // Rootful is explicit or follows from account zero.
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

/// What:
///  `switch_is_off` reads the disk-weight switch from an injected or process environment.
/// Why:
///  Only the exact value off drops the weight before inspecting any cgroup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// environment[DISK_WEIGHT_SWITCH] === DISK_WEIGHT_OFF;
/// ```
fn switch_is_off(options: &DiskWeightOptions<'_>) -> bool {
    let switch_value: Option<String> = match options.environment {
        Some(environment) => environment.get(DISK_WEIGHT_SWITCH).cloned(),
        None => std::env::var(DISK_WEIGHT_SWITCH).ok(),
    };
    return switch_value.as_deref() == Some(DISK_WEIGHT_OFF);
}

/// What:
///  `write_absence_note` writes the one note that names the missing disk weight.
/// Why:
///  The caller's sink captures the note in tests while production writes standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (stderr ?? process.stderr).write(`${NOTE}\n`);
/// ```
fn write_absence_note(options: &mut DiskWeightOptions<'_>) {
    let note: String = format!("{DISK_WEIGHT_UNAVAILABLE_NOTE}\n");
    match options.stderr.as_mut() {
        Some(sink) => {
            if sink.write_all(note.as_bytes()).is_err() {
                return;
            }
        }
        None => {
            let mut standard_error: std::io::Stderr = std::io::stderr();
            if standard_error.write_all(note.as_bytes()).is_err() {
                return;
            }
        }
    }
}

/// What:
///  `disk_weight_arguments` builds the two weight options for one started container.
/// Why:
///  Each option sets one block-layer weight file,
///  and an absent or unclear machine keeps or drops both together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightArguments(options: DiskWeightOptions = {}): string[];
/// ```
pub fn disk_weight_arguments(options: &mut DiskWeightOptions<'_>) -> Vec<String> {
    if switch_is_off(options) {
        return Vec::new();
    }
    let root: &Path = match options.control_group_root {
        Some(path) => path,
        None => Path::new(CGROUP_ROOT),
    };
    let support: DiskWeightSupport = disk_weight_support_of(root, options.user_id, options.rootful);
    if support == DiskWeightSupport::Absent {
        write_absence_note(options);
        return Vec::new();
    }
    return vec![
        format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
        format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
    ];
}

/// What:
///  `disk_weight_arguments_for_process` builds the weight options from process defaults.
/// Why:
///  A caller that has no injected options still gets the installed behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// diskWeightArguments();
/// ```
pub fn disk_weight_arguments_for_process() -> Vec<String> {
    // Empty options defer environment, cgroup root, account and sink to process defaults.
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions::default();
    return disk_weight_arguments(&mut options);
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_disk_weight_tests.rs"]
mod tests;
