//! What:
//!  Result records and injected inputs of the disk-weight and cgroup checks.
//! Why:
//!  The file probes,
//!  hierarchy checks and public argument builder share these types without a module loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/container-limit/core/src/disk-weight-options.ts and disk-weight-support.ts
//! ```

/// Import ordered maps for an injected environment.
use std::collections::BTreeMap;
/// Import formatting for the support value words.
use std::fmt;
/// Import the write sink trait for the absence note.
use std::io::Write;
/// Import path types for an injected cgroup root.
use std::path::Path;

/// What:
///  What the control-group hierarchy says about the disk weight.
/// Why:
///  Only a proved absence drops the option;
///  an unclear layout keeps today's arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiskWeightSupport = 'available' | 'absent' | 'unclear';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskWeightSupport {
    /// What:
    ///  The hierarchy can carry `io.weight`.
    /// Why:
    ///  The container keeps both disk-weight options.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'available'
    /// ```
    Available,
    /// What:
    ///  The hierarchy proved it cannot carry `io.weight`.
    /// Why:
    ///  The weight options are dropped and one note is written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'absent'
    /// ```
    Absent,
    /// What:
    ///  The hierarchy layout was not recognised.
    /// Why:
    ///  An unknown layout keeps the disk-weight options.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'unclear'
    /// ```
    Unclear,
}

/// What:
///  `Display` renders the support value with the TypeScript literal words.
/// Why:
///  Fixture outcomes record the words available,
///  absent and unclear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(support);
/// ```
impl fmt::Display for DiskWeightSupport {
    /// What:
    ///  Writes the literal word of this support value.
    /// Why:
    ///  Tests compare support values through the captured fixture text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function textOf(support: DiskWeightSupport): string;
    /// ```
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

/// What:
///  `DiskWeightOptions` holds the injected inputs of the disk-weight helpers.
/// Why:
///  Each field replaces one process or filesystem default so tests stay deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiskWeightOptions = {
///   readonly environment?: Readonly<Record<string, string | undefined>>;
///   readonly controlGroupRoot?: string;
///   readonly userId?: number;
///   readonly rootful?: boolean;
///   readonly stderr?: { readonly write: (chunk: string) => boolean };
/// };
/// ```
pub struct DiskWeightOptions<'options> {
    /// What:
    ///  `environment: Option<&BTreeMap<String, String>>` is the injected environment,
    ///  or absent to read the process environment.
    ///  Its sibling `HashMap` would lose the deterministic map order used by tests.
    /// Why:
    ///  The switch name and value can be supplied without changing process state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly environment?: Readonly<Record<string, string | undefined>>;
    /// ```
    pub environment: Option<&'options BTreeMap<String, String>>,
    /// What:
    ///  `control_group_root: Option<&Path>` is the injected cgroup hierarchy root,
    ///  or absent to inspect `/sys/fs/cgroup`.
    ///  Its sibling `PathBuf` would own a path the caller already holds.
    /// Why:
    ///  Tests point the probes at disposable directory trees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly controlGroupRoot?: string;
    /// ```
    pub control_group_root: Option<&'options Path>,
    /// What:
    ///  `user_id: Option<u32>` is the account that starts the container,
    ///  or absent to read the process effective user.
    ///  Its siblings `u16` and `usize` are narrower or index-sized.
    /// Why:
    ///  Rootless cgroup paths embed the account number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly userId?: number;
    /// ```
    pub user_id: Option<u32>,
    /// What:
    ///  `rootful: Option<bool>` overrides whether rootful Podman starts the container.
    /// Why:
    ///  The account default picks rootful only for user zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly rootful?: boolean;
    /// ```
    pub rootful: Option<bool>,
    /// What:
    ///  `stderr: Option<&mut dyn Write>` collects the absence note,
    ///  or writes standard error when absent.
    /// Why:
    ///  A test captures the note without touching the process standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly stderr?: { readonly write: (chunk: string) => boolean };
    /// ```
    pub stderr: Option<&'options mut dyn Write>,
}

/// What:
///  `Default` builds options with every field absent.
/// Why:
///  The absent fields make the helper read the process environment and cgroup root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options: DiskWeightOptions = {};
/// ```
impl<'options> Default for DiskWeightOptions<'options> {
    /// What:
    ///  Returns options whose fields all defer to process defaults.
    /// Why:
    ///  Callers that want the installed behavior need not spell each absent field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return {};
    /// ```
    fn default() -> Self {
        return DiskWeightOptions {
            environment: None,
            control_group_root: None,
            user_id: None,
            rootful: None,
            stderr: None,
        };
    }
}

/// What:
///  The kind of filesystem entry at an inspected path.
/// Why:
///  A missing path,
///  a directory and an unreadable path lead to different support answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'file' | 'directory' | 'other' | 'missing' | 'unreadable';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathKind {
    /// What:
    ///  A regular file.
    /// Why:
    ///  Controller files and weight files must be files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'file'
    /// ```
    File,
    /// What:
    ///  A directory.
    /// Why:
    ///  The hierarchy root and cgroup parents must be directories.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'directory'
    /// ```
    Directory,
    /// What:
    ///  Any other entry kind,
    ///  such as a device or socket.
    /// Why:
    ///  An unexpected kind is not a missing path and stays distinct.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'other'
    /// ```
    Other,
    /// What:
    ///  The path or its parent directory does not exist.
    /// Why:
    ///  Absence advances the rootful parent search and proves some absences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'missing'
    /// ```
    Missing,
    /// What:
    ///  The entry exists but its metadata or content could not be read.
    /// Why:
    ///  An unreadable path leaves the answer unclear rather than absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'unreadable'
    /// ```
    Unreadable,
}

/// What:
///  The cgroup hierarchy version mounted at an inspected root.
/// Why:
///  Version one has no io.weight and refuses the second weight option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HierarchyVersion = 'v2' | 'v1' | 'unclear';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HierarchyVersion {
    /// What:
    ///  The unified cgroup version two hierarchy.
    /// Why:
    ///  Version two carries the controller files the probes read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'v2'
    /// ```
    V2,
    /// What:
    ///  A legacy cgroup version one hierarchy.
    /// Why:
    ///  Version one has no io.weight and drops the disk weight.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'v1'
    /// ```
    V1,
    /// What:
    ///  A layout the hierarchy probe did not recognise.
    /// Why:
    ///  An unrecognised layout keeps the disk-weight options.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'unclear'
    /// ```
    Unclear,
}

/// What:
///  A controller list read from a cgroup file,
///  or why it was unavailable.
/// Why:
///  An empty existing file is a wordless list,
///  while a missing file is a symbol sentinel in TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControllerList = string[] | typeof MISSING_PATH | typeof UNREADABLE_PATH;
/// ```
pub(crate) enum ControllerList {
    /// What:
    ///  The words read from the controller file.
    /// Why:
    ///  Callers search the words for the io controller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'words'; words: string[] }
    /// ```
    Words {
        /// What:
        ///  `words: Vec<String>` holds the whitespace-separated words,
        ///  in file order.
        ///  Its sibling `&[String]` would borrow the read text that is dropped next.
        /// Why:
        ///  The caller reads the words after the file text is gone.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// words: string[];
        /// ```
        words: Vec<String>,
    },
    /// What:
    ///  The controller file or its parent directory is missing.
    /// Why:
    ///  Missing and unreadable both leave the caller uncertain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// MISSING_PATH
    /// ```
    Missing,
    /// What:
    ///  The controller file exists but could not be read.
    /// Why:
    ///  An unreadable file leaves the caller uncertain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// UNREADABLE_PATH
    /// ```
    Unreadable,
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_disk_weight_types_tests.rs"]
mod tests;
