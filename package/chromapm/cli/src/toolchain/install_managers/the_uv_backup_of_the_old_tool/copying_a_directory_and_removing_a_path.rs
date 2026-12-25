//! What:
//! The file system steps the uv backup shares:
//! copying a directory tree while keeping symlinks,
//! removing a path of any kind a uv restore may replace,
//! and removing a staging or backup folder without hiding the install's own answer.
//! Why:
//! A backup made across file systems,
//! and a restore across them,
//! still has to copy a uv virtual environment whole,
//! replace a directory,
//! a symlink or a file left at the tool's name,
//! and clear up folders whose failure must not change the install's answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function copyADirectory(source, destination): Result<void, io::Error>
//! function removeAPath(path): Result<void, ToolchainError>
//! function removeQuietly(path): void
//! ```

/// Imports `fs` from `std`,
/// which reads,
/// writes and removes the directory trees.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports the rule a path in a printed refusal obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Copies a directory tree,
/// keeping symlinks as symlinks.
/// Why:
/// A backup made across file systems,
/// and a restore across them,
/// still has to copy a uv virtual environment whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyADirectory(source, destination): Result<void, io::Error>
/// ```
pub(super) fn copy_a_directory(
    source: &Path,
    destination: &Path,
) -> Result<(), std::io::Error> {
    let mut pending: Vec<(PathBuf, PathBuf)> =
        vec![(source.to_path_buf(), destination.to_path_buf())];
    while let Some((from, to)) = pending.pop() {
        fs::create_dir_all(&to)?;
        for directory_entry in fs::read_dir(&from)? {
            let entry = directory_entry?;
            let target: PathBuf = to.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                let link: PathBuf = fs::read_link(entry.path())?;
                std::os::unix::fs::symlink(&link, &target)?;
            } else if kind.is_dir() {
                pending.push((entry.path(), target));
            } else {
                fs::copy(entry.path(), &target)?;
                let permissions = fs::metadata(entry.path())?.permissions();
                fs::set_permissions(&target, permissions)?;
            }
        }
    }
    return Ok(());
}

/// What:
/// Removes one path if it exists.
/// Why:
/// A restore may replace a directory,
/// a symlink or a file uv left at the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAPath(path): void
/// ```
pub(super) fn remove_a_path(path: &Path) -> Result<(), ToolchainError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read {} while restoring the uv tool: {error}",
                shown_in_a_sentence(path)
            )));
        }
    };
    let kind = metadata.file_type();
    let removed: std::io::Result<()> = if kind.is_dir() && !kind.is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    if let Err(error) = removed {
        return Err(ToolchainError::failure(format!(
            "cannot remove {} while restoring the uv tool: {error}",
            shown_in_a_sentence(path)
        )));
    }
    return Ok(());
}

/// What:
/// Removes a staging or backup folder,
/// ignoring a failure.
/// Why:
/// Cleanup must not hide the answer the install already has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeQuietly(path): void
/// ```
pub(crate) fn remove_quietly(path: &Path) {
    let _ = fs::remove_dir_all(path);
}
