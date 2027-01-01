//! What:
//!     Reads the cgroup hierarchy and answers the shared Podman disk-weight options,
//!     or none when the machine cannot carry them or the switch is off.
//! Why:
//!     The container-limit rules require every started container to carry the lowest disk weight where possible,
//!     and both programs must pass Podman the same words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/container-limit/core/src/index.ts: diskWeightArguments
//! // package/container-limit/core/src/disk-weight-support.ts: diskWeightSupportOf
//! ```

/// Import the effective account reader.
/// What:
///     `rustix::process::geteuid` answers the account this process runs as.
///     Its sibling `getuid` answers the real account rather than the effective one.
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
///     `std::fs` reads cgroup files and lists a cgroup folder.
///     Its sibling `std::path` names the files.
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
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The cgroup root and each child path are joined and borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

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
enum HierarchyVersion {
    /// The unified cgroup version two hierarchy.
    V2,
    /// A legacy cgroup version one hierarchy.
    V1,
    /// A layout the probe cannot recognise.
    Unclear,
}

/// Whether an error proves the path is absent.
/// What:
///     `fn is_missing_path_error(error: &std::io::Error) -> bool` answers true for `NotFound` and `NotADirectory`.
///     Its sibling is Node's `ENOENT`/`ENOTDIR` check.
/// Why:
///     Only those errors mean nothing stands at the inspected path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMissingPathError = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
fn is_missing_path_error(error: &std::io::Error) -> bool {
    return error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory;
}

/// Tell what stands at one path.
/// What:
///     `fn path_kind_of(file_path: &Path) -> PathKind` follows links as Node's `statSync` does
///     and classifies the path as file,
///     directory,
///     other,
///     missing or unreadable.
///     Its sibling is `pathKindOf` in `package/container-limit/core/src/disk-weight-files.ts`.
/// Why:
///     Each probe branches on the kind without treating an I/O error as absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathKindOf({ filePath }) { try { const s = statSync(filePath); return s.isFile() ? 'file' : s.isDirectory() ? 'directory' : 'other'; } catch (e) { return isMissingPathError(e) ? 'missing' : 'unreadable'; } }
/// ```
fn path_kind_of(file_path: &Path) -> PathKind {
    let metadata_result: Result<fs::Metadata, std::io::Error> = fs::metadata(file_path);
    match metadata_result {
        Ok(metadata) => {
            if metadata.is_file() {
                return PathKind::File;
            }
            if metadata.is_dir() {
                return PathKind::Directory;
            }
            return PathKind::Other;
        }
        Err(error) => {
            if is_missing_path_error(&error) {
                return PathKind::Missing;
            }
            return PathKind::Unreadable;
        }
    }
}

/// Read one cgroup file as lossy text or nothing.
/// What:
///     `fn read_cgroup_text(file_path: &Path) -> Option<String>` answers the file's text
///     or nothing when it is missing or unreadable.
///     Its sibling is `readCgroupText` in the TypeScript probe.
/// Why:
///     Controller files are small text files and an invalid byte reads as replacement text as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCgroupText({ filePath }) { try { return readFileSync(filePath, 'utf8'); } catch { return MISSING_PATH; } }
/// ```
fn read_cgroup_text(file_path: &Path) -> Option<String> {
    let bytes_result: Result<Vec<u8>, std::io::Error> = fs::read(file_path);
    match bytes_result {
        Ok(bytes) => return Some(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
        Err(_) => return Option::None,
    }
}

/// Read a cgroup's controller or subtree-control file as its words.
/// What:
///     `fn controllers_at(file_path: &Path) -> Option<Vec<String>>` splits the file on spaces,
///     tabs and newlines and answers its non-empty words,
///     or nothing when the file is absent or unreadable.
///     Its sibling is `controllersAt` in the TypeScript probe.
/// Why:
///     Every support check asks whether one word list includes the `io` controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controllersAt({ filePath }) { const text = readCgroupText({ filePath }); if (typeof text === 'symbol') return text; return text.replaceAll('\n', ' ').replaceAll('\t', ' ').split(' ').filter(Boolean); }
/// ```
fn controllers_at(file_path: &Path) -> Option<Vec<String>> {
    let Some(text) = read_cgroup_text(file_path) else {
        return Option::None;
    };
    let mut words: Vec<String> = Vec::new();
    for field in text.split([' ', '\n', '\t']) {
        if field.is_empty() {
            continue;
        }
        words.push(field.to_owned());
    }
    return Some(words);
}

/// Whether one controller word list includes the `io` controller.
/// What:
///     `fn list_includes_io(list: Option<Vec<String>>) -> Option<bool>` answers true or false for a word list
///     and nothing for an absent or unreadable file.
///     Its sibling is the TypeScript `controllers.includes('io')` after the symbol check.
/// Why:
///     A missing list gives no answer while a present list answers yes or no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof controllers === 'symbol' ? undefined : controllers.includes('io');
/// ```
fn list_includes_io(list: Option<Vec<String>>) -> Option<bool> {
    let Some(words) = list else {
        return Option::None;
    };
    for word in words.iter() {
        if word == IO_CONTROLLER {
            return Some(true);
        }
    }
    return Some(false);
}

/// Whether the kernel itself can offer `io.weight` to any non-root cgroup.
/// What:
///     `fn kernel_exposes_io_weight(root: &Path) -> DiskWeightSupport` checks the root's `io.cost.model`
///     and otherwise looks for a root child with the `io` controller and whether that child has `io.weight`.
///     Its sibling is `kernelExposesIoWeight` in the TypeScript probe.
/// Why:
///     A root without the policy may still be unclear or proved absent by an io child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kernelExposesIoWeight({ root }) { const model = pathKindOf({ filePath: join(root, 'io.cost.model') }); if (model === 'file') return 'available'; if (model !== 'missing') return 'unclear'; const entries = directoryEntriesAt({ directory: root }); if (typeof entries === 'symbol') return 'unclear'; const ioChild = entries.find((e) => e.isDirectory() && controllersAt({ filePath: join(root, e.name, 'cgroup.controllers') }).includes('io')); if (!ioChild) return 'unclear'; const weight = pathKindOf({ filePath: join(root, ioChild.name, 'io.weight') }); return weight === 'file' ? 'available' : weight === 'missing' ? 'absent' : 'unclear'; }
/// ```
fn kernel_exposes_io_weight(root: &Path) -> DiskWeightSupport {
    let cost_model_path: PathBuf = root.join(IO_COST_MODEL_FILE);
    let cost_model_kind: PathKind = path_kind_of(cost_model_path.as_path());
    if cost_model_kind == PathKind::File {
        return DiskWeightSupport::Available;
    }
    if cost_model_kind != PathKind::Missing {
        return DiskWeightSupport::Unclear;
    }
    let entries_result: Result<fs::ReadDir, std::io::Error> = fs::read_dir(root);
    let entries: fs::ReadDir = match entries_result {
        Ok(iterator) => iterator,
        Err(_) => return DiskWeightSupport::Unclear,
    };
    for entry_result in entries {
        let entry: fs::DirEntry = match entry_result {
            Ok(value) => value,
            Err(_) => return DiskWeightSupport::Unclear,
        };
        let file_type_result: Result<fs::FileType, std::io::Error> = entry.file_type();
        let file_type: fs::FileType = match file_type_result {
            Ok(value) => value,
            Err(_) => return DiskWeightSupport::Unclear,
        };
        if !file_type.is_dir() {
            continue;
        }
        let child_name: String = entry.file_name().to_string_lossy().into_owned();
        let controllers_path: PathBuf =
            root.join(child_name.as_str()).join(CGROUP_CONTROLLERS_FILE);
        let controllers: Option<Vec<String>> = controllers_at(controllers_path.as_path());
        if list_includes_io(controllers) != Some(true) {
            continue;
        }
        let weight_path: PathBuf = root.join(child_name.as_str()).join(IO_WEIGHT_FILE);
        let weight_kind: PathKind = path_kind_of(weight_path.as_path());
        if weight_kind == PathKind::File {
            return DiskWeightSupport::Available;
        }
        if weight_kind == PathKind::Missing {
            return DiskWeightSupport::Absent;
        }
        return DiskWeightSupport::Unclear;
    }
    return DiskWeightSupport::Unclear;
}

/// Tell which cgroup version is mounted at the root.
/// What:
///     `fn hierarchy_version_of(root: &Path) -> HierarchyVersion` recognises a unified hierarchy by its root controllers file
///     and a version-one hierarchy by its `blkio` or `cpu` folders.
///     Its sibling is `hierarchyVersionOf` in the TypeScript probe.
/// Why:
///     A version-one hierarchy has no `io.weight` and refuses `--cgroup-conf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hierarchyVersionOf({ root }) { if (pathKindOf({ filePath: root }) !== 'directory') return 'unclear'; const c = pathKindOf({ filePath: join(root, 'cgroup.controllers') }); if (c === 'file') return 'v2'; if (c === 'unreadable') return 'unclear'; for (const name of ['blkio', 'cpu', 'cpu,cpuacct']) if (pathKindOf({ filePath: join(root, name) }) === 'directory') return 'v1'; return 'unclear'; }
/// ```
fn hierarchy_version_of(root: &Path) -> HierarchyVersion {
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
    let legacy_names: [&str; 3] = ["blkio", "cpu", "cpu,cpuacct"];
    for name in legacy_names {
        let legacy_path: PathBuf = root.join(name);
        if path_kind_of(legacy_path.as_path()) == PathKind::Directory {
            return HierarchyVersion::V1;
        }
    }
    return HierarchyVersion::Unclear;
}

/// Whether a rootful Podman container's cgroup can carry `io.weight`.
/// What:
///     `fn rootful_support_of(root: &Path) -> DiskWeightSupport` checks the root controllers and `machine.slice`
///     or `libpod_parent`,
///     falling back to the root's subtree control.
///     Its sibling is `rootfulSupportOf` in the TypeScript probe.
/// Why:
///     Rootful Podman's scope must show the io controller and the weight file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootfulSupportOf({ root }) { if (!controllersAt({ filePath: join(root, 'cgroup.controllers') }).includes('io')) return 'absent'; if (kernelExposesIoWeight({ root }) !== 'available') return kernelExposesIoWeight({ root }); for (const name of ['machine.slice', 'libpod_parent']) { const p = join(root, name); if (pathKindOf(p) === 'missing') continue; if (pathKindOf(p) !== 'directory') return 'unclear'; if (!controllersAt(join(p, 'cgroup.controllers')).includes('io')) return 'absent'; const w = pathKindOf(join(p, 'io.weight')); if (w === 'file') return 'available'; if (w === 'missing') return 'absent'; return 'unclear'; } return controllersAt(join(root, 'cgroup.subtree_control')).includes('io') ? 'available' : 'unclear'; }
/// ```
fn rootful_support_of(root: &Path) -> DiskWeightSupport {
    let root_controllers_path: PathBuf = root.join(CGROUP_CONTROLLERS_FILE);
    let root_has_io: bool = match list_includes_io(controllers_at(root_controllers_path.as_path()))
    {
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
        let parent_has_io: bool =
            match list_includes_io(controllers_at(parent_controllers_path.as_path())) {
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
    return match list_includes_io(controllers_at(subtree_path.as_path())) {
        Some(true) => DiskWeightSupport::Available,
        _ => DiskWeightSupport::Unclear,
    };
}

/// Whether a rootless Podman container's cgroup can carry `io.weight`.
/// What:
///     `fn rootless_support_of(root: &Path, user_id: u32) -> DiskWeightSupport` checks the kernel support
///     and the account's user manager and child slice cgroups.
///     Its sibling is `rootlessSupportOf` in the TypeScript probe.
/// Why:
///     Rootless Podman sees the io controller only when the account's manager delegated it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootlessSupportOf({ root, userId }) { if (kernelExposesIoWeight({ root }) === 'absent') return 'absent'; const manager = join(root, 'user.slice', `user-${userId}.slice`, `user@${userId}.service`); if (pathKindOf(manager) !== 'directory') return 'unclear'; if (!controllersAt(join(manager, 'cgroup.controllers')).includes('io')) return 'absent'; const slice = join(manager, 'user.slice'); if (pathKindOf(slice) === 'directory') { if (!controllersAt(join(slice, 'cgroup.controllers')).includes('io')) return 'absent'; const w = pathKindOf(join(slice, 'io.weight')); return w === 'file' ? 'available' : w === 'missing' ? 'absent' : 'unclear'; } if (pathKindOf(slice) !== 'missing') return 'unclear'; const mw = pathKindOf(join(manager, 'io.weight')); if (mw === 'missing') return 'absent'; if (mw !== 'file') return 'unclear'; return controllersAt(join(manager, 'cgroup.subtree_control')).includes('io') ? 'available' : 'unclear'; }
/// ```
fn rootless_support_of(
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
    if path_kind_of(user_manager.as_path()) != PathKind::Directory {
        return DiskWeightSupport::Unclear;
    }
    let manager_controllers_path: PathBuf = user_manager.join(CGROUP_CONTROLLERS_FILE);
    let manager_has_io: bool =
        match list_includes_io(controllers_at(manager_controllers_path.as_path())) {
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
        let slice_has_io: bool =
            match list_includes_io(controllers_at(slice_controllers_path.as_path())) {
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
    return match list_includes_io(controllers_at(subtree_path.as_path())) {
        Some(true) => DiskWeightSupport::Available,
        _ => DiskWeightSupport::Unclear,
    };
}

/// What the cgroup hierarchy says about the disk weight.
/// What:
///     `fn disk_weight_support_of(root: &Path) -> DiskWeightSupport` reads the hierarchy version,
///     this process's effective account and whether that account is root.
///     Its sibling is `diskWeightSupportOf` in the TypeScript probe.
/// Why:
///     Rootful Podman uses the root checks and rootless Podman the account's user-manager checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightSupportOf({ controlGroupRoot = '/sys/fs/cgroup' } = {}) { const version = hierarchyVersionOf({ root: controlGroupRoot }); if (version === 'unclear') return 'unclear'; if (version === 'v1') return 'absent'; const uid = process.geteuid(); return uid === 0 ? rootfulSupportOf({ root: controlGroupRoot }) : rootlessSupportOf({ root: controlGroupRoot, userId: uid }); }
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
///     `fn write_absence_note()` writes the shared note and a newline.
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
///     `pub(crate) fn disk_weight_arguments() -> Vec<String>` answers no argument when the switch is off
///     or the hierarchy proved it cannot carry the weight,
///     and both weight arguments otherwise.
///     Its sibling is `diskWeightArguments` in `package/container-limit/core/src/index.ts`.
/// Why:
///     Both programs pass Podman the same two words on a machine that supports them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightArguments() { if (process.env.CONTAINER_LIMIT_DISK_WEIGHT === 'off') return []; const support = diskWeightSupportOf(); if (support === 'absent') { process.stderr.write(`${NOTE}\n`); return []; } return [`--blkio-weight=${10}`, `--cgroup-conf=io.weight=${10}`]; }
/// ```
pub(crate) fn disk_weight_arguments() -> Vec<String> {
    if env::var(DISK_WEIGHT_SWITCH).as_deref() == Ok(DISK_WEIGHT_OFF) {
        return Vec::new();
    }
    let root: &Path = Path::new(CGROUP_ROOT);
    let support: DiskWeightSupport = disk_weight_support_of(root);
    if support == DiskWeightSupport::Absent {
        write_absence_note();
        return Vec::new();
    }
    return vec![
        format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
        format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
    ];
}
