//! The deepest folder that holds all the named files and folders.
//! Paths and mount points come in,
//! "this folder" or "no folder" goes out,
//! and no disk is read.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `Path` is a borrowed view of a file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     The named paths and mount points are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///     `PathBuf` is an owned,
///     growable file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The answer outlives the lists it was worked out from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///     `#[derive(...)]` writes printing,
///     copying and comparing for the type.
///     `<'a>` is a lifetime:
///     the record borrows its path and may not outlive the text it borrows from.
/// Why:
///     One named file or folder,
///     with what the caller learned about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Named = { readonly path: string; readonly isFolder: boolean };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named<'a> {
    /// Where it is:
    /// absolute,
    /// without `..`.
    pub path: &'a Path,
    /// Whether it is a folder,
    /// which counts as itself;
    /// anything else counts as the folder it is in.
    pub is_folder: bool,
}

/// What:
///     `fn folder_of(named: &Named<'a>) -> Option<&'a Path>` gives the folder an entry counts as.
///     `Option` is "a value or nothing";
///     `&'a Path` is a view into the same text the entry borrows.
/// Why:
///     The rule compares folders,
///     not files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderOf = (named: Named): string | undefined => named.isFolder ? named.path : dirname(named.path);
/// ```
fn folder_of<'a>(named: &Named<'a>) -> Option<&'a Path> {
    if named.is_folder {
        // `Some` is the "there is a value" case of `Option`.
        return Some(named.path);
    }
    // `parent()` is the path without its last name, or nothing for the root.
    return named.path.parent();
}

/// What:
///     `pub fn drive_of(folder: &Path, mount_points: &[PathBuf]) -> Option<&Path>` picks the longest mount point
///     that holds `folder`.
///     `&[PathBuf]` is a borrowed list,
///     the sibling of the owned `Vec<PathBuf>`.
/// Why:
///     The mount point is what "the same drive" means;
///     a device number differs between subvolumes of one disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const driveOf = (folder: string, mountPoints: string[]): string | undefined =>
///   mountPoints.filter((point) => isWithin(folder, point)).sort(byDepth).at(-1);
/// ```
pub fn drive_of<'a>(
    folder: &Path,
    mount_points: &'a [PathBuf],
) -> Option<&'a Path> {
    // `let mut` is a variable that may change; `None` is the "no value" case of `Option`.
    let mut drive: Option<&Path> = None;
    for point in mount_points {
        // `starts_with` on paths compares whole folder names, never part of one.
        if !folder.starts_with(point) {
            continue;
        }
        // `let mut` and `if let`: with no drive yet any holder is deeper.
        let mut deeper: bool = true;
        if let Some(held) = drive {
            deeper = point.components().count() > held.components().count();
        }
        if deeper {
            drive = Some(point);
        }
    }
    return drive;
}

/// What:
///     `pub fn common_folder(named: &[Named], mount_points: &[PathBuf]) -> Option<PathBuf>`.
///     `Option<PathBuf>` is an owned path or nothing.
/// Why:
///     It is the whole rule:
///     the deepest folder holding everything named,
///     and nothing when that would span drives or nothing was named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commonFolder(named: Named[], mountPoints: string[]): string | undefined
/// ```
pub fn common_folder(
    named: &[Named],
    mount_points: &[PathBuf],
) -> Option<PathBuf> {
    // The trailing `?` leaves the function with "nothing" when there is no first entry, or it has no folder.
    let first: &Path = folder_of(named.first()?)?;
    let drive: Option<&Path> = drive_of(first, mount_points);
    let mut common: &Path = first;
    // `&named[1..]` is every entry but the first.
    for entry in &named[1..] {
        let folder: &Path = folder_of(entry)?;
        if drive_of(folder, mount_points) != drive {
            return None;
        }
        // Climb until the folder found so far holds this one too; a path has only so many names to drop.
        while !folder.starts_with(common) {
            common = common.parent()?;
        }
    }
    // Relative paths that share no name leave an empty path, which names no folder.
    if common.as_os_str().is_empty() {
        return None;
    }
    // `to_path_buf` copies the borrowed view into an owned path.
    return Some(common.to_path_buf());
}

/// What:
///     `#[cfg(test)]` compiles the module only for tests;
///     `#[path]` names the file it lives in.
/// Why:
///     The tests stay beside the rule without lengthening its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './lib_tests';
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
