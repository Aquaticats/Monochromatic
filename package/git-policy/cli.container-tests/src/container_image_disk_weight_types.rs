//! What:
//!  Shared constants and types for the disk-weight arguments and control-group inspection.
//! Why:
//!  The entry module,
//!  the file probes and the hierarchy support checks all need the same constants and result types;
//!  keeping them here lets those files depend one way only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/container-limit/core/src/disk-weight-options.ts
//! ```

/// Import formatting for the support display.
use std::fmt;
/// Import the write sink interface for the absence note.
use std::io::Write;
/// Import path types for injected roots and options.
use std::path::Path;

/// Lowest weight Podman accepts for a container's disk I/O.
pub const LOWEST_DISK_WEIGHT: u64 = 10;
/// Length of one CFS scheduling period in microseconds.
pub const CFS_PERIOD_MICROSECONDS: u64 = 100_000;
/// Environment variable that turns the disk weight off.
pub const DISK_WEIGHT_SWITCH: &str = "CONTAINER_LIMIT_DISK_WEIGHT";
/// The only value of the switch that turns the weight off.
pub const DISK_WEIGHT_OFF: &str = "off";
/// Default control-group hierarchy root.
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup";
/// File listing controllers available below one cgroup.
pub(crate) const CGROUP_CONTROLLERS_FILE: &str = "cgroup.controllers";
/// File listing controllers enabled for a cgroup's children.
pub(crate) const CGROUP_SUBTREE_CONTROL_FILE: &str = "cgroup.subtree_control";
/// Root-only file of the iocost policy.
pub(crate) const IO_COST_MODEL_FILE: &str = "io.cost.model";
/// Weight file both disk-weight options need.
pub(crate) const IO_WEIGHT_FILE: &str = "io.weight";
/// Controller whose delegation decides whether a cgroup can carry `io.weight`.
pub(crate) const IO_CONTROLLER: &str = "io";
/// Names of the two rootful cgroup parents Podman uses.
pub(crate) const ROOTFUL_PARENT_NAMES: [&str; 2] = ["machine.slice", "libpod_parent"];
/// Line written when a machine cannot carry the disk weight.
pub const DISK_WEIGHT_UNAVAILABLE_NOTE: &str = "container-limit-core: this machine's control groups offer no io.weight disk weight, so containers start without the disk-weight limit; the memory, CPU and process limits stay";

/// What the control-group hierarchy says about the disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiskWeightSupport = 'available' | 'absent' | 'unclear';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskWeightSupport {
    /// The hierarchy can carry `io.weight`.
    Available,
    /// The hierarchy has proved it cannot carry `io.weight`.
    Absent,
    /// The hierarchy is not recognised,
    /// so the weight arguments stay.
    Unclear,
}

/// Render the support value with the TypeScript words.
impl fmt::Display for DiskWeightSupport {
    /// Render the support value with the words the TypeScript literals use.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            DiskWeightSupport::Available => return formatter.write_str("available"),
            DiskWeightSupport::Absent => return formatter.write_str("absent"),
            DiskWeightSupport::Unclear => return formatter.write_str("unclear"),
        }
    }
}

/// The kind of filesystem entry at an inspected path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'file' | 'directory' | 'other' | 'missing' | 'unreadable';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathKind {
    /// A regular file.
    File,
    /// A directory.
    Directory,
    /// Anything else present.
    Other,
    /// Missing or behind a non-directory path.
    Missing,
    /// Present but not readable.
    Unreadable,
}

/// The kind of cgroup hierarchy mounted at a root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HierarchyVersion = 'v2' | 'v1' | 'unclear';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HierarchyVersion {
    /// Unified cgroup v2.
    V2,
    /// Legacy cgroup v1.
    V1,
    /// Unrecognised layout.
    Unclear,
}

/// A controller list or why it could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controllers = controllersAt({ filePath }); // string[] | MISSING_PATH | UNREADABLE_PATH
/// ```
pub(crate) enum ControllerList {
    /// The whitespace-separated words of the file.
    Words {
        /// The words read from the file.
        words: Vec<String>,
    },
    /// The file or its directory is absent.
    Missing,
    /// The file exists but could not be read.
    Unreadable,
}

/// Injected inputs of the disk-weight helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiskWeightOptions = {
///   environment: Readonly<Record<string, string | undefined>>;
///   controlGroupRoot?: string;
///   userId?: number;
///   rootful?: boolean;
///   stderr?: { write(chunk: string): boolean };
/// };
/// ```
pub struct DiskWeightOptions<'options> {
    /// Environment map the switch is read from.
    pub environment: &'options std::collections::BTreeMap<String, String>,
    /// Control-group root to inspect,
    /// defaulting to `/sys/fs/cgroup`.
    pub control_group_root: Option<&'options Path>,
    /// Account starting the container,
    /// or the process's effective account when absent.
    pub user_id: Option<u32>,
    /// Whether rootful Podman starts the container,
    /// overriding the account's default.
    pub rootful: Option<bool>,
    /// Sink for the one absence note,
    /// or standard error when absent.
    pub stderr: Option<&'options mut dyn Write>,
}
