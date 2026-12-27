//! What:
//! The files that let containers and builds get stand-ins.
//! Why:
//! Podman reads the hook from a folder,
//! and a build starts its steps through a link to the command.
//! Both belong to the installation and go away with the uninstallation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function writeFilesForContainers(hooks: string, runtime: string, command: string): void;
//! function removeFilesForContainers(hooks: string, runtime: string): void;
//! ```

/// What:
/// Files and folders.
/// Why:
/// Both files are made and removed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, renameSync, rmSync, symlinkSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A file that is not there any more is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// Turning a number into permissions.
/// Why:
/// The hook folder and its file have fixed permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
/// The base for a link that is made in the place of a link of the same name.
/// Why:
/// A link takes the place of an old one at once,
/// without a moment where neither is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const symlinkSync = fs.symlinkSync;
/// ```
use std::os::unix::fs::symlink;

/// What:
/// The type for a borrowed path.
/// Why:
/// The installation and the uninstallation name the same places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// Putting a file in place at once.
/// Why:
/// The hook file is replaced when the command is installed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { put } from './files_of_a_person.ts';
/// ```
use crate::installing::files_of_a_person::put;

/// What:
/// The settings of the hook.
/// Why:
/// They name the installed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forContainersHooks } from './texts_for_other_programs.ts';
/// ```
use crate::installing::texts_for_other_programs::for_containers_hooks;

/// What:
/// Who may read the hook settings.
/// Why:
/// Podman runs as the person and not as the administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVERYONE_MAY_READ = { mode: 0o644 };
/// ```
const EVERYONE_MAY_READ: u32 = 0o644;

/// What:
/// Who may enter the folder and read its files.
/// Why:
/// Podman runs as the person and not as the administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FOLDER_FOR_EVERYONE = 0o755;
/// ```
const A_FOLDER_FOR_EVERYONE: u32 = 0o755;

/// What:
/// The name of the hook file in its folder.
/// Why:
/// Podman reads every file in it whose name ends in `.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_FILE = 'secret-store.json';
/// ```
const HOOK_FILE: &str = "secret-store.json";

/// What:
/// Writes the folder of hooks and the link for builds.
/// `hooks_folder` is the folder that Podman reads,
/// `runtime_link` is the second name of the command,
/// and `command` is the installed command.
/// Why:
/// A container that Podman starts uses the hook,
/// and a build starts each step through the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFilesForContainers(hooksFolder: string, runtimeLink: string, command: string): void
/// ```
pub fn write_files_for_containers(
    hooks_folder: &Path,
    runtime_link: &Path,
    command: &Path,
) -> Result<(), String> {
    make_folder(hooks_folder)?;
    let hook: std::path::PathBuf = hooks_folder.join(HOOK_FILE);
    put(
        &hook,
        for_containers_hooks(&command.to_string_lossy()).as_bytes(),
        crate::keeping_secrets_in_files::writing_a_file_in_one_step::Access {
            mode: EVERYONE_MAY_READ,
            group: None,
        },
    )?;
    return link_in_one_step(command, runtime_link);
}

/// What:
/// Takes the folder of hooks and the link for builds away.
/// Why:
/// Nothing of the installation is left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeFilesForContainers(hooksFolder: string, runtimeLink: string): void
/// ```
pub fn remove_files_for_containers(
    hooks_folder: &Path,
    runtime_link: &Path,
) -> Result<(), String> {
    remove(hooks_folder)?;
    remove(runtime_link)?;
    remove_folder_when_empty(hooks_folder)?;
    remove_folder_when_empty(runtime_link)?;
    return Ok(());
}

/// What:
/// Takes away the folder around a removed file when nothing else is in it.
/// Why:
/// Both the folder of hooks and the folder of the build link belong to us,
/// and another file in them belongs to somebody else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeFolderWhenEmpty(path: string): void
/// ```
fn remove_folder_when_empty(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() {
        return Ok(());
    }
    return match fs::remove_dir(parent) {
        Ok(()) => Ok(()),
        Err(problem)
            if matches!(
                problem.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) =>
        {
            Ok(())
        }
        Err(problem) => Err(format!("{} cannot be removed: {problem}", parent.display())),
    };
}

/// What:
/// Makes a folder and every folder above it that is not there.
/// Why:
/// The places of the installation may not all exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFolder(path: string): void
/// ```
fn make_folder(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        return Ok(());
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        make_folder(parent)?;
    }
    return match fs::create_dir(path) {
        Ok(()) => match fs::set_permissions(
            path,
            fs::Permissions::from_mode(A_FOLDER_FOR_EVERYONE),
        ) {
            Ok(()) => Ok(()),
            Err(problem) => Err(format!(
                "{} cannot be made readable: {problem}",
                path.display()
            )),
        },
        Err(problem) if problem.kind() == io::ErrorKind::AlreadyExists && path.is_dir() => {
            match fs::set_permissions(
                path,
                fs::Permissions::from_mode(A_FOLDER_FOR_EVERYONE),
            ) {
                Ok(()) => Ok(()),
                Err(other) => Err(format!(
                    "{} cannot be made readable: {other}",
                    path.display()
                )),
            }
        }
        Err(problem) => Err(format!("{} cannot be made: {problem}", path.display())),
    };
}

/// What:
/// Gives the command another name in one step.
/// Why:
/// An old link of the same name stays until the new one takes its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkInOneStep(command: string, link: string): void
/// ```
fn link_in_one_step(
    command: &Path,
    link: &Path,
) -> Result<(), String> {
    let Some(parent) = link.parent() else {
        return Err(format!("{} is in no folder", link.display()));
    };
    make_folder(parent)?;
    let name: std::ffi::OsString = std::ffi::OsString::from(format!(
        ".{}.new-{}",
        link.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let temporary: std::path::PathBuf = link.with_file_name(name);
    let _left_over = fs::remove_file(&temporary);
    symlink(command, &temporary)
        .map_err(|problem| return format!("{} cannot be made: {problem}", temporary.display()))?;
    return match fs::rename(&temporary, link) {
        Ok(()) => Ok(()),
        Err(problem) => {
            let _cleanup = fs::remove_file(&temporary);
            Err(format!("{} cannot be set up: {problem}", link.display()))
        }
    };
}

/// What:
/// Removes a file,
/// a link or a folder with everything in it.
/// Why:
/// An uninstallation that broke off may have removed part already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remove(path: string): void
/// ```
fn remove(path: &Path) -> Result<(), String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(problem) => return Err(format!("{} cannot be looked at: {problem}", path.display())),
    };
    let result: io::Result<()> = if metadata.file_type().is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    return match result {
        Ok(()) => Ok(()),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(problem) => Err(format!("{} cannot be removed: {problem}", path.display())),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // files_for_containers.unit.test.ts
/// ```
#[cfg(test)]
#[path = "files_for_containers_tests.rs"]
mod tests;
