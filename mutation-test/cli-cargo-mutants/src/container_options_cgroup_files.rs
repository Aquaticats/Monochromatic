//! What:
//!  Read-only probes of cgroup files and whether the kernel exposes io.weight.
//! Why:
//!  The disk-weight check only reads existing files,
//!  starts no container and writes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { controllersAt, pathKindOf, kernelExposesIoWeight } from './disk-weight-files.ts';
//! ```

/// Import the cgroup file names and controller name.
use crate::container_options_constants::{
    CGROUP_CONTROLLERS_FILE,
    IO_CONTROLLER,
    IO_COST_MODEL_FILE,
    IO_WEIGHT_FILE,
};
/// Import the typed probe results.
use crate::container_options_disk_weight_types::{
    ControllerList,
    DiskWeightSupport,
    PathKind,
};
/// Import filesystem reads for the probes.
use std::fs;
/// Import path types for inspected entries.
use std::path::Path;

/// What:
///  The Linux error number for a path that does not exist.
/// Why:
///  The probe separates absence from an unreadable path by this code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT';
/// ```
const ENOENT: i32 = 2;

/// What:
///  The Linux error number for a path whose parent is not a directory.
/// Why:
///  A path behind a non-directory counts as missing in the TypeScript probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOTDIR';
/// ```
const ENOTDIR: i32 = 20;

/// What:
///  `is_missing_path_error` reports whether an input-output error proves absence.
/// Why:
///  Only absent and unreadable paths lead to different support answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMissingPathError(error: unknown): boolean;
/// ```
fn is_missing_path_error(error: &std::io::Error) -> bool {
    let code: Option<i32> = error.raw_os_error();
    return code == Some(ENOENT) || code == Some(ENOTDIR);
}

/// What:
///  `path_kind_of` classifies one path as file,
///  directory,
///  other,
///  missing or unreadable.
/// Why:
///  Each probe branches on the kind without treating an I/O error as absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathKindOf({ filePath }): PathKind;
/// ```
pub(crate) fn path_kind_of(file_path: &Path) -> PathKind {
    // Follow symbolic links like statSync does; a broken link reports missing.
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

/// What:
///  `read_cgroup_text` reads one cgroup file as text or names why it is unavailable.
/// Why:
///  Controller files are small text files and an invalid byte should read as replacement text,
///  as Node does,
///  instead of turning an existing file unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCgroupText({ filePath }): string | MISSING_PATH | UNREADABLE_PATH;
/// ```
fn read_cgroup_text(file_path: &Path) -> Result<String, PathKind> {
    let bytes_result: Result<Vec<u8>, std::io::Error> = fs::read(file_path);
    match bytes_result {
        Ok(bytes) => {
            // Lossy conversion replaces malformed UTF-8 like Node's utf8 decoder.
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            return Ok(text);
        }
        Err(error) => {
            if is_missing_path_error(&error) {
                return Err(PathKind::Missing);
            }
            return Err(PathKind::Unreadable);
        }
    }
}

/// What:
///  `controllers_at` splits a cgroup controller file into words.
/// Why:
///  The probes only ask whether the io controller appears,
///  and keep the split rule of the TypeScript source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controllersAt({ filePath }): string[] | MISSING_PATH | UNREADABLE_PATH;
/// ```
pub(crate) fn controllers_at(file_path: &Path) -> ControllerList {
    let text_result: Result<String, PathKind> = read_cgroup_text(file_path);
    let text: String = match text_result {
        Ok(value) => value,
        Err(PathKind::Missing) => return ControllerList::Missing,
        Err(_) => return ControllerList::Unreadable,
    };
    let mut words: Vec<String> = Vec::<String>::new();
    for field in text.split([' ', '\n', '\t']) {
        if field.is_empty() {
            continue;
        }
        words.push(field.to_string());
    }
    return ControllerList::Words {
        words,
    };
}

/// What:
///  `list_includes_io` reports whether the words name the io controller.
/// Why:
///  Missing and unreadable lists yield no answer while a word list yields yes or no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof controllers === 'symbol' ? undefined : controllers.includes('io');
/// ```
pub(crate) fn list_includes_io(list: ControllerList) -> Option<bool> {
    match list {
        ControllerList::Words {
            words,
        } => {
            for word in words {
                if word == IO_CONTROLLER {
                    return Some(true);
                }
            }
            return Some(false);
        }
        ControllerList::Missing => return None,
        ControllerList::Unreadable => return None,
    }
}

/// What:
///  `kernel_exposes_io_weight` checks whether the kernel can offer io.weight.
/// Why:
///  A root without io.cost.model may still be unclear or proved absent by an io child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kernelExposesIoWeight({ root }): DiskWeightSupport;
/// ```
pub(crate) fn kernel_exposes_io_weight(root: &Path) -> DiskWeightSupport {
    let cost_model_path: std::path::PathBuf = root.join(IO_COST_MODEL_FILE);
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
    let mut io_child: Option<String> = None;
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
        let child_text: std::ffi::OsString = entry.file_name();
        let child_name: String = child_text.to_string_lossy().into_owned();
        let controllers_path: std::path::PathBuf =
            root.join(child_name.as_str()).join(CGROUP_CONTROLLERS_FILE);
        let controllers: ControllerList = controllers_at(controllers_path.as_path());
        if list_includes_io(controllers) == Some(true) {
            io_child = Some(child_name);
            break;
        }
    }
    let child_name: String = match io_child {
        Some(value) => value,
        None => return DiskWeightSupport::Unclear,
    };
    let weight_path: std::path::PathBuf = root.join(child_name.as_str()).join(IO_WEIGHT_FILE);
    let weight_kind: PathKind = path_kind_of(weight_path.as_path());
    if weight_kind == PathKind::File {
        return DiskWeightSupport::Available;
    }
    if weight_kind == PathKind::Unreadable {
        return DiskWeightSupport::Unclear;
    }
    return DiskWeightSupport::Absent;
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_cgroup_files_tests.rs"]
mod tests;
