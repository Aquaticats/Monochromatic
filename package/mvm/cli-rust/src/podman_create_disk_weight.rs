//! What:
//!     Decides whether a Podman create carries the shared lowest disk-weight options,
//!     reading the control-group hierarchy without starting a container.
//! Why:
//!     The container-limit rule puts the lowest disk weight on every started container,
//!     drops it with one note where the machine proved it absent,
//!     and keeps today's arguments where the layout cannot be told.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/container-limit/core/src/index.ts: diskWeightArguments
//! // package/container-limit/core/src/disk-weight-support.ts: diskWeightSupportOf
//! ```

/// Import the effective account number.
/// What:
///     `geteuid` answers the account this process runs as.
///     Its sibling `getuid` answers the real account.
/// Why:
///     Rootless Podman's cgroup path embeds the effective account number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.geteuid();
/// ```
use rustix::process::geteuid;
/// Import the environment reader for the disk-weight switch.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8.
/// Why:
///     `CONTAINER_LIMIT_DISK_WEIGHT=off` turns the weight off before any cgroup probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CONTAINER_LIMIT_DISK_WEIGHT;
/// ```
use std::env;
/// Import the filesystem reads and metadata calls the cgroup probe uses.
/// What:
///     `std::fs` reads cgroup files and their metadata.
///     Its sibling `std::path` names the paths.
/// Why:
///     The probe only reads existing files and starts no container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;
/// Import the error kind that reports an absent path.
/// What:
///     `ErrorKind::NotFound` marks a missing path and `NotADirectory` a path behind a file.
///     Their sibling `PermissionDenied` is an unreadable path.
/// Why:
///     Absence and unreadability lead to different support answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;
/// Import the byte writer for the one absence note.
/// What:
///     `Write::write_all` writes the note to standard error.
///     Its sibling `eprintln!` panics when the stream is closed.
/// Why:
///     A closed error stream must not end a create that otherwise works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(`${NOTE}\n`);
/// ```
use std::io::Write as _;
/// Import the borrowed path type.
/// What:
///     `Path` borrows a filesystem path.
///     Its sibling `PathBuf` owns one and `String` cannot join path segments.
/// Why:
///     The probe reads paths joined under a root it only borrows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Root of the cgroup hierarchy every Linux machine with containers mounts,
/// copied from `CGROUP_ROOT` in `package/container-limit/core/src/disk-weight-options.ts:52`.
const CGROUP_ROOT: &str = "/sys/fs/cgroup";

/// File holding the controllers available below one cgroup,
/// copied from `CGROUP_CONTROLLERS_FILE` in `package/container-limit/core/src/disk-weight-options.ts:59`.
const CGROUP_CONTROLLERS_FILE: &str = "cgroup.controllers";

/// File holding the controllers enabled for one cgroup's children,
/// copied from `CGROUP_SUBTREE_CONTROL_FILE` in `package/container-limit/core/src/disk-weight-options.ts:64`.
const CGROUP_SUBTREE_CONTROL_FILE: &str = "cgroup.subtree_control";

/// Root-only file of the iocost policy,
/// copied from `IO_COST_MODEL_FILE` in `package/container-limit/core/src/disk-weight-options.ts:69`.
const IO_COST_MODEL_FILE: &str = "io.cost.model";

/// File both disk-weight options need the container's cgroup to hold,
/// copied from `IO_WEIGHT_FILE` in `package/container-limit/core/src/disk-weight-options.ts:74`.
const IO_WEIGHT_FILE: &str = "io.weight";

/// Controller whose delegation decides whether a cgroup can carry the weight,
/// copied from `IO_CONTROLLER` in `package/container-limit/core/src/disk-weight-options.ts:79`.
const IO_CONTROLLER: &str = "io";

/// Lowest weight Podman accepts for a container's disk I/O,
/// copied from `LOWEST_DISK_WEIGHT` in `package/container-limit/core/src/index.ts:28`.
const LOWEST_DISK_WEIGHT: u64 = 10;

/// Environment variable that turns the weight off,
/// copied from `DISK_WEIGHT_SWITCH` in `package/container-limit/core/src/index.ts:45`.
const DISK_WEIGHT_SWITCH: &str = "CONTAINER_LIMIT_DISK_WEIGHT";

/// The one value of the switch that turns the weight off,
/// copied from `DISK_WEIGHT_OFF` in `package/container-limit/core/src/index.ts:52`.
const DISK_WEIGHT_OFF: &str = "off";

/// Line written to standard error when the machine cannot carry the weight,
/// copied from `DISK_WEIGHT_UNAVAILABLE_NOTE` in `package/container-limit/core/src/index.ts:60`.
const DISK_WEIGHT_UNAVAILABLE_NOTE: &str = "container-limit-core: this machine's control groups offer no io.weight disk weight, so containers start without the disk-weight limit; the memory, CPU and process limits stay";

/// Names of the two rootful cgroup parents Podman uses,
/// copied from `ROOTFUL_PARENT_NAMES` in `package/container-limit/core/src/disk-weight-support.ts:32`.
const ROOTFUL_PARENT_NAMES: [&str; 2] = ["machine.slice", "libpod_parent"];

/// What a path is,
/// or that its state could not be told.
/// What:
///     `File` and `Directory` name the entries the probe reads,
///     `Other` names another existing entry,
///     `Missing` names an absent path or one behind a file,
///     and `Unreadable` names one that exists but cannot be inspected.
///     Its sibling in TypeScript is the string union of the same names.
/// Why:
///     An unreadable path leaves the answer unclear instead of proving absence.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PathKind {
    /// A regular file.
    File,
    /// A directory.
    Directory,
    /// Any other existing entry.
    Other,
    /// A path the operating system says does not exist.
    Missing,
    /// A path that exists but could not be inspected.
    Unreadable,
}

/// What the cgroup hierarchy says about the disk weight.
/// What:
///     `Available` means the container's cgroup can hold `io.weight`,
///     `Absent` proves it cannot,
///     and `Unclear` keeps the weight because the layout is not recognised.
///     Its sibling in TypeScript is the string union `'available' | 'absent' | 'unclear'`.
/// Why:
///     Only a proved absence drops the two options.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DiskWeightSupport {
    /// The hierarchy can carry `io.weight`.
    Available,
    /// The hierarchy proved it cannot carry `io.weight`.
    Absent,
    /// The hierarchy's layout is not one the probe recognises.
    Unclear,
}

/// Which cgroup version is mounted at the root.
/// What:
///     `V2` is the unified hierarchy,
///     `V1` is a legacy hierarchy,
///     and `Unclear` is a layout the probe cannot name.
///     Its sibling in TypeScript is the string union `'v2' | 'v1' | 'unclear'`.
/// Why:
///     Version one has no `io.weight` and refuses `--cgroup-conf`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HierarchyVersion {
    /// The unified cgroup version two hierarchy.
    V2,
    /// A legacy cgroup version one hierarchy.
    V1,
    /// A layout the probe cannot recognise.
    Unclear,
}

/// Tell what stands at one path.
/// What:
///     `path_kind_of` follows links as Node's `statSync` does and classifies the path.
///     Its sibling is `pathKindOf` in `package/container-limit/core/src/disk-weight-files.ts`.
/// Why:
///     Each probe branches on the kind without treating an I/O error as absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathKindOf(filePath) { try { const s = statSync(filePath); return s.isFile() ? 'file' : s.isDirectory() ? 'directory' : 'other'; } catch (e) { return (e.code === 'ENOENT' || e.code === 'ENOTDIR') ? 'missing' : 'unreadable'; } }
/// ```
fn path_kind_of(path: &Path) -> PathKind {
    let metadata_result: Result<fs::Metadata, std::io::Error> = fs::metadata(path);
    let metadata: fs::Metadata = match metadata_result {
        Ok(found) => found,
        Err(error) => {
            let absent: bool =
                error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory;
            if absent {
                return PathKind::Missing;
            }
            return PathKind::Unreadable;
        }
    };
    if metadata.is_file() {
        return PathKind::File;
    }
    if metadata.is_dir() {
        return PathKind::Directory;
    }
    return PathKind::Other;
}

/// Whether one controller-file word is the `io` controller.
/// What:
///     `is_io_word(word: &str) -> bool` answers whether the word is `io`.
///     Its sibling is the inline equality check in TypeScript.
/// Why:
///     A named check reads where the file check uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isIoWord = (word) => word === 'io';
/// ```
fn is_io_word(word: &str) -> bool {
    return word == IO_CONTROLLER;
}

/// Whether one controller file lists the `io` controller.
/// What:
///     `file_has_io` answers true or false for a readable file and nothing when it cannot be read.
///     Its sibling is `controllersAt` in `package/container-limit/core/src/disk-weight-files.ts`.
/// Why:
///     Every support check asks the same question of one cgroup file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileHasIo(filePath) { try { return readFileSync(filePath, 'utf8').split(/[ \n\t]/).includes('io'); } catch { return undefined; } }
/// ```
fn file_has_io(path: &Path) -> Option<bool> {
    let bytes: Vec<u8> = fs::read(path).ok()?;
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    return Some(text.split([' ', '\n', '\t']).any(is_io_word));
}

/// What one cgroup folder says when both weight options need its controller and weight file.
/// What:
///     `weight_at` checks the folder's controllers and its `io.weight` file.
///     Its sibling is the parent and slice branch in `package/container-limit/core/src/disk-weight-support.ts`.
/// Why:
///     Rootful parents and the rootless slice ask the same two questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function weightAt(dir) { const cs = controllersAt(join(dir, 'cgroup.controllers')); if (typeof cs === 'symbol') return 'unclear'; if (!cs.includes('io')) return 'absent'; const w = pathKindOf(join(dir, 'io.weight')); return w === 'file' ? 'available' : w === 'missing' ? 'absent' : 'unclear'; }
/// ```
fn weight_at(dir: &Path) -> DiskWeightSupport {
    let has_io: Option<bool> = file_has_io(&dir.join(CGROUP_CONTROLLERS_FILE));
    match has_io {
        Option::None => return DiskWeightSupport::Unclear,
        Some(false) => return DiskWeightSupport::Absent,
        Some(true) => {}
    }
    let weight_kind: PathKind = path_kind_of(&dir.join(IO_WEIGHT_FILE));
    if weight_kind == PathKind::File {
        return DiskWeightSupport::Available;
    }
    if weight_kind == PathKind::Missing {
        return DiskWeightSupport::Absent;
    }
    return DiskWeightSupport::Unclear;
}

/// Whether the kernel itself can offer `io.weight` to any non-root cgroup.
/// What:
///     `kernel_exposes_io_weight` checks `io.cost.model` and otherwise a child with the `io` controller.
///     Its sibling is `kernelExposesIoWeight` in the TypeScript probe.
/// Why:
///     A root without the policy may still be unclear or proved absent by an io child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kernelExposesIoWeight(root) { const model = pathKindOf(join(root, 'io.cost.model')); if (model === 'file') return 'available'; if (model !== 'missing') return 'unclear'; let entries; try { entries = readdirSync(root, { withFileTypes: true }); } catch { return 'unclear'; } const child = entries.find((e) => e.isDirectory() && controllersAt(join(root, e.name, 'cgroup.controllers')).includes('io')); if (!child) return 'unclear'; const w = pathKindOf(join(root, child.name, 'io.weight')); return w === 'file' ? 'available' : w === 'unreadable' ? 'unclear' : 'absent'; }
/// ```
fn kernel_exposes_io_weight(root: &Path) -> DiskWeightSupport {
    let model_kind: PathKind = path_kind_of(&root.join(IO_COST_MODEL_FILE));
    if model_kind == PathKind::File {
        return DiskWeightSupport::Available;
    }
    if model_kind != PathKind::Missing {
        return DiskWeightSupport::Unclear;
    }
    let entries_result: Result<fs::ReadDir, std::io::Error> = fs::read_dir(root);
    let entries: fs::ReadDir = match entries_result {
        Ok(iterator) => iterator,
        Err(_) => return DiskWeightSupport::Unclear,
    };
    for entry_result in entries {
        let entry: fs::DirEntry = match entry_result {
            Ok(found) => found,
            Err(_) => return DiskWeightSupport::Unclear,
        };
        let file_type_result: Result<fs::FileType, std::io::Error> = entry.file_type();
        let file_type: fs::FileType = match file_type_result {
            Ok(found) => found,
            Err(_) => return DiskWeightSupport::Unclear,
        };
        if !file_type.is_dir() {
            continue;
        }
        let child: std::path::PathBuf = root.join(entry.file_name());
        let has_io: Option<bool> = file_has_io(&child.join(CGROUP_CONTROLLERS_FILE));
        if has_io != Some(true) {
            continue;
        }
        let weight_kind: PathKind = path_kind_of(&child.join(IO_WEIGHT_FILE));
        if weight_kind == PathKind::File {
            return DiskWeightSupport::Available;
        }
        if weight_kind == PathKind::Unreadable {
            return DiskWeightSupport::Unclear;
        }
        return DiskWeightSupport::Absent;
    }
    return DiskWeightSupport::Unclear;
}

/// Tell which cgroup version is mounted at the root.
/// What:
///     `hierarchy_version_of` recognises a unified hierarchy by its root controllers file
///     and a version-one hierarchy by its `blkio` or `cpu` folders.
///     Its sibling is `hierarchyVersionOf` in the TypeScript probe.
/// Why:
///     A version-one hierarchy has no `io.weight` and refuses `--cgroup-conf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hierarchyVersionOf(root) { if (pathKindOf(root) !== 'directory') return 'unclear'; const c = pathKindOf(join(root, 'cgroup.controllers')); if (c === 'file') return 'v2'; if (c === 'unreadable') return 'unclear'; for (const name of ['blkio', 'cpu', 'cpu,cpuacct']) if (pathKindOf(join(root, name)) === 'directory') return 'v1'; return 'unclear'; }
/// ```
fn hierarchy_version_of(root: &Path) -> HierarchyVersion {
    if path_kind_of(root) != PathKind::Directory {
        return HierarchyVersion::Unclear;
    }
    let controllers_kind: PathKind = path_kind_of(&root.join(CGROUP_CONTROLLERS_FILE));
    if controllers_kind == PathKind::File {
        return HierarchyVersion::V2;
    }
    if controllers_kind == PathKind::Unreadable {
        return HierarchyVersion::Unclear;
    }
    for name in ["blkio", "cpu", "cpu,cpuacct"] {
        if path_kind_of(&root.join(name)) == PathKind::Directory {
            return HierarchyVersion::V1;
        }
    }
    return HierarchyVersion::Unclear;
}

/// Whether a rootful Podman container's cgroup can carry `io.weight`.
/// What:
///     `rootful_support_of` checks the root controllers and `machine.slice` or `libpod_parent`.
///     Its sibling is `rootfulSupportOf` in the TypeScript probe.
/// Why:
///     Rootful Podman's scope must show the io controller and the weight file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootfulSupportOf(root) { const cs = controllersAt(join(root, 'cgroup.controllers')); if (typeof cs === 'symbol') return 'unclear'; if (!cs.includes('io')) return 'absent'; const k = kernelExposesIoWeight(root); if (k !== 'available') return k; for (const name of ['machine.slice', 'libpod_parent']) { const p = join(root, name); if (pathKindOf(p) === 'missing') continue; if (pathKindOf(p) !== 'directory') return 'unclear'; return weightAt(p); } const s = controllersAt(join(root, 'cgroup.subtree_control')); return typeof s !== 'symbol' && s.includes('io') ? 'available' : 'unclear'; }
/// ```
fn rootful_support_of(root: &Path) -> DiskWeightSupport {
    let root_has_io: Option<bool> = file_has_io(&root.join(CGROUP_CONTROLLERS_FILE));
    if root_has_io == Option::None {
        return DiskWeightSupport::Unclear;
    }
    if root_has_io != Some(true) {
        return DiskWeightSupport::Absent;
    }
    let kernel_support: DiskWeightSupport = kernel_exposes_io_weight(root);
    if kernel_support != DiskWeightSupport::Available {
        return kernel_support;
    }
    for parent_name in ROOTFUL_PARENT_NAMES {
        let parent: std::path::PathBuf = root.join(parent_name);
        let parent_kind: PathKind = path_kind_of(parent.as_path());
        if parent_kind == PathKind::Missing {
            continue;
        }
        if parent_kind != PathKind::Directory {
            return DiskWeightSupport::Unclear;
        }
        return weight_at(parent.as_path());
    }
    let subtree_has_io: Option<bool> = file_has_io(&root.join(CGROUP_SUBTREE_CONTROL_FILE));
    if subtree_has_io == Some(true) {
        return DiskWeightSupport::Available;
    }
    return DiskWeightSupport::Unclear;
}

/// Whether a rootless Podman container's cgroup can carry `io.weight`.
/// What:
///     `rootless_support_of` checks the kernel support and the account's user manager and slice cgroups.
///     Its sibling is `rootlessSupportOf` in the TypeScript probe.
/// Why:
///     Rootless Podman sees the io controller only when the account's manager delegated it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootlessSupportOf(root, userId) { if (kernelExposesIoWeight(root) === 'absent') return 'absent'; const manager = join(root, 'user.slice', `user-${userId}.slice`, `user@${userId}.service`); if (pathKindOf(manager) !== 'directory') return 'unclear'; const cs = controllersAt(join(manager, 'cgroup.controllers')); if (typeof cs === 'symbol') return 'unclear'; if (!cs.includes('io')) return 'absent'; const slice = join(manager, 'user.slice'); const sk = pathKindOf(slice); if (sk === 'directory') return weightAt(slice); if (sk !== 'missing') return 'unclear'; const mw = pathKindOf(join(manager, 'io.weight')); if (mw === 'missing') return 'absent'; if (mw !== 'file') return 'unclear'; const s = controllersAt(join(manager, 'cgroup.subtree_control')); return typeof s !== 'symbol' && s.includes('io') ? 'available' : 'unclear'; }
/// ```
fn rootless_support_of(
    root: &Path,
    user_id: u32,
) -> DiskWeightSupport {
    if kernel_exposes_io_weight(root) == DiskWeightSupport::Absent {
        return DiskWeightSupport::Absent;
    }
    let manager: std::path::PathBuf = root
        .join("user.slice")
        .join(format!("user-{user_id}.slice"))
        .join(format!("user@{user_id}.service"));
    if path_kind_of(manager.as_path()) != PathKind::Directory {
        return DiskWeightSupport::Unclear;
    }
    let manager_has_io: Option<bool> = file_has_io(&manager.join(CGROUP_CONTROLLERS_FILE));
    if manager_has_io == Option::None {
        return DiskWeightSupport::Unclear;
    }
    if manager_has_io != Some(true) {
        return DiskWeightSupport::Absent;
    }
    let slice: std::path::PathBuf = manager.join("user.slice");
    let slice_kind: PathKind = path_kind_of(slice.as_path());
    if slice_kind == PathKind::Directory {
        return weight_at(slice.as_path());
    }
    if slice_kind != PathKind::Missing {
        return DiskWeightSupport::Unclear;
    }
    let manager_weight_kind: PathKind = path_kind_of(&manager.join(IO_WEIGHT_FILE));
    if manager_weight_kind == PathKind::Missing {
        return DiskWeightSupport::Absent;
    }
    if manager_weight_kind != PathKind::File {
        return DiskWeightSupport::Unclear;
    }
    let subtree_has_io: Option<bool> = file_has_io(&manager.join(CGROUP_SUBTREE_CONTROL_FILE));
    if subtree_has_io == Some(true) {
        return DiskWeightSupport::Available;
    }
    return DiskWeightSupport::Unclear;
}

/// What the cgroup hierarchy says about the disk weight.
/// What:
///     `disk_weight_support_of` reads the hierarchy version and this process's effective account.
///     Its sibling is `diskWeightSupportOf` in the TypeScript probe.
/// Why:
///     Rootful Podman uses the root checks and rootless Podman the account's user-manager checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightSupportOf(root) { const v = hierarchyVersionOf(root); if (v === 'unclear') return 'unclear'; if (v === 'v1') return 'absent'; const uid = process.geteuid(); return uid === 0 ? rootfulSupportOf(root) : rootlessSupportOf(root, uid); }
/// ```
fn disk_weight_support_of(root: &Path) -> DiskWeightSupport {
    let hierarchy: HierarchyVersion = hierarchy_version_of(root);
    if hierarchy == HierarchyVersion::Unclear {
        return DiskWeightSupport::Unclear;
    }
    if hierarchy == HierarchyVersion::V1 {
        return DiskWeightSupport::Absent;
    }
    let effective_user: u32 = geteuid().as_raw();
    if effective_user == 0 {
        return rootful_support_of(root);
    }
    return rootless_support_of(root, effective_user);
}

/// Write the one absence note to standard error and ignore a failed write.
/// What:
///     `write_absence_note` writes the shared note and a newline.
///     Its sibling is today's `process.stderr.write` in `diskWeightArguments`.
/// Why:
///     The other bounds stay and a closed error stream must not end the create.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(`${NOTE}\n`);
/// ```
fn write_absence_note() {
    let note: String = format!("{DISK_WEIGHT_UNAVAILABLE_NOTE}\n");
    let mut standard_error: std::io::Stderr = std::io::stderr();
    let _ = standard_error.write_all(note.as_bytes());
}

/// Build the shared Podman disk-weight arguments for this machine.
/// What:
///     `disk_weight_arguments` answers no argument when the switch is off or the hierarchy proved absence,
///     and both weight arguments otherwise.
///     Its sibling is `diskWeightArguments` in `package/container-limit/core/src/index.ts`.
/// Why:
///     Both programs pass Podman the same two words on a machine that supports them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightArguments() { if (process.env.CONTAINER_LIMIT_DISK_WEIGHT === 'off') return []; const support = diskWeightSupportOf('/sys/fs/cgroup'); if (support === 'absent') { process.stderr.write(`${NOTE}\n`); return []; } return ['--blkio-weight=10', '--cgroup-conf=io.weight=10']; }
/// ```
pub(crate) fn disk_weight_arguments() -> Vec<String> {
    if env::var(DISK_WEIGHT_SWITCH).as_deref() == Ok(DISK_WEIGHT_OFF) {
        return Vec::new();
    }
    let support: DiskWeightSupport = disk_weight_support_of(Path::new(CGROUP_ROOT));
    if support == DiskWeightSupport::Absent {
        write_absence_note();
        return Vec::new();
    }
    return vec![
        format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
        format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
    ];
}
