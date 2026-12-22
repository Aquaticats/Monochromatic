//! What:
//!  Reading control-group files and inspecting whether the kernel exposes `io.weight`.
//! Why:
//!  These probes only read existing files,
//!  start no container and write nothing,
//!  so the disk-weight support check stays a pure observation of an injected hierarchy root.
//!  Captured from `package/container-limit/core/src/disk-weight-files.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { controllersAt, pathKindOf, kernelExposesIoWeight } from './disk-weight-files.ts';
//! ```

/// Import the shared hierarchy constants and probe result types.
use crate::container_image_disk_weight_types::{
    CGROUP_CONTROLLERS_FILE,
    ControllerList,
    DiskWeightSupport,
    IO_CONTROLLER,
    IO_COST_MODEL_FILE,
    IO_WEIGHT_FILE,
    PathKind,
};
/// Import filesystem reading for the probes.
use std::fs;
/// Import path types for the inspected entries.
use std::path::Path;

/// Whether an input/output error says the inspected path is absent.
fn is_missing_path_error(error: &std::io::Error) -> bool {
    let code: Option<i32> = error.raw_os_error();
    return code == Some(2) || code == Some(20);
}

/// The kind of entry at a path,
/// following symbolic links.
pub(crate) fn path_kind_of(file_path: &Path) -> PathKind {
    match fs::metadata(file_path) {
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

/// Raw text of one cgroup file or why it is unavailable.
fn read_cgroup_text(file_path: &Path) -> Result<String, PathKind> {
    match fs::read_to_string(file_path) {
        Ok(text) => return Ok(text),
        Err(error) => {
            if is_missing_path_error(&error) {
                return Err(PathKind::Missing);
            }
            return Err(PathKind::Unreadable);
        }
    }
}

/// Read a cgroup's controller or subtree-control words.
pub(crate) fn controllers_at(file_path: &Path) -> ControllerList {
    let text: String = match read_cgroup_text(file_path) {
        Ok(value) => value,
        Err(PathKind::Missing) => return ControllerList::Missing,
        Err(_) => return ControllerList::Unreadable,
    };
    let mut words: Vec<String> = Vec::new();
    for field in text.split([' ', '\n', '\t']) {
        if !field.is_empty() {
            words.push(field.to_string());
        }
    }
    return ControllerList::Words {
        words,
    };
}

/// Whether a controller list includes the `io` controller.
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

/// Whether the kernel itself exposes `io.weight` under a root.
pub(crate) fn kernel_exposes_io_weight(root: &Path) -> DiskWeightSupport {
    let cost_model_kind: PathKind = path_kind_of(&root.join(IO_COST_MODEL_FILE));
    if cost_model_kind == PathKind::File {
        return DiskWeightSupport::Available;
    }
    if cost_model_kind != PathKind::Missing {
        return DiskWeightSupport::Unclear;
    }
    let entries = match fs::read_dir(root) {
        Ok(iterator) => iterator,
        Err(_) => return DiskWeightSupport::Unclear,
    };
    let mut io_child: Option<String> = None;
    for entry_result in entries {
        let entry = match entry_result {
            Ok(value) => value,
            Err(_) => return DiskWeightSupport::Unclear,
        };
        let file_type = match entry.file_type() {
            Ok(value) => value,
            Err(_) => return DiskWeightSupport::Unclear,
        };
        if !file_type.is_dir() {
            continue;
        }
        let child_name: String = entry.file_name().to_string_lossy().into_owned();
        let controller_list = controllers_at(&root.join(&child_name).join(CGROUP_CONTROLLERS_FILE));
        match list_includes_io(controller_list) {
            Some(true) => {
                io_child = Some(child_name);
                break;
            }
            _ => continue,
        }
    }
    let child_name: String = match io_child {
        Some(name) => name,
        None => return DiskWeightSupport::Unclear,
    };
    let weight_kind: PathKind = path_kind_of(&root.join(child_name).join(IO_WEIGHT_FILE));
    if weight_kind == PathKind::File {
        return DiskWeightSupport::Available;
    }
    if weight_kind == PathKind::Unreadable {
        return DiskWeightSupport::Unclear;
    }
    return DiskWeightSupport::Absent;
}
