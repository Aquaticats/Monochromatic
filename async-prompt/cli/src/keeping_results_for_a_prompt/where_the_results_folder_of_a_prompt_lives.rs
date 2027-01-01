//! What:
//! Finds the runtime folder and makes one private folder for one prompt's results inside it.
//! Why:
//! The design puts each prompt's results under `$XDG_RUNTIME_DIR` on Unix and the per-user
//! temporary folder on Windows,
//! readable by the owner alone,
//! and removed when the worker ends.
//! When no usable runtime or temporary folder variable is set,
//! empty or absolute,
//! or when the folder it names is missing or not a folder,
//! nothing is guessed and no folder is made:
//! falling back to a shared place such as `/tmp` or the home folder could show a prompt's results to another account.
//! Missing runtime folders are not created either,
//! because the XDG standard says the runtime folder already belongs to the account and its manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_results_for_a_prompt/where_the_results_folder_of_a_prompt_lives.ts
//! function runtimeDirectoryFrom(operatingSystem: OperatingSystem, xdgRuntimeDir?: string, tempDirectory?: string): string | undefined;
//! function createResultsFolderIn(runtimeDirectory: string): string;
//! ```

/// Import the environment variables.
/// What:
/// `env` is the part of the standard library that reads how this program was started:
/// its variables and its arguments.
/// A variable that is not set comes back as `None` instead of an empty text.
/// Why:
/// The results folder sits under `XDG_RUNTIME_DIR` when that variable names a usable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const runtimeDirectory: string | undefined = process.env.XDG_RUNTIME_DIR;
/// ```
use std::env;

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes and can be kept;
/// its sibling `str` is always valid UTF-8 and would refuse some folder names.
/// Why:
/// A runtime folder variable is given as `OsString`,
/// and looking at it before making a path needs only to borrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsStr;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads metadata,
/// makes folders and sets permissions.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// The runtime folder is checked and this prompt's folder is made and protected here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the kinds of file-system failure.
/// What:
/// `ErrorKind` names the common reasons an operating call failed,
/// such as `AlreadyExists` or `NotFound`.
/// Why:
/// Two prompts started at the same instant may try one folder name,
/// and only a name that already exists is retried under the next number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // Node checks error.code === 'EEXIST'.
/// ```
use std::io::ErrorKind;

/// Import the way to set a new folder's mode while making it.
/// What:
/// `DirBuilderExt` is a trait that adds `.mode(...)` to `fs::DirBuilder` on Unix.
/// It is under `os::unix` because Unix permission bits do not exist on Windows.
/// Why:
/// Asking for `0700` while creating the folder keeps it private from its first instant,
/// instead of leaving a moment when the account's umask could make it wider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: mkdirSync(path, { mode: 0o700 }) asks for the mode while creating.
/// ```
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

/// Import the way to state a folder's permission bits.
/// What:
/// `PermissionsExt` is a trait that gives `Permissions::from_mode` and the raw permission mode on Unix.
/// It is under `os::unix` because permission bits are a Unix concept;
/// Windows uses access control lists instead.
/// Why:
/// The created folder must be exactly `0700`,
/// which a restrictive umask could otherwise leave unreadable to its owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, 0o700) sets the mode after creating.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The runtime folder and the checks on it only read paths handed in by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The new prompt folder's path is built here and returned to its owner to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the integer that names each new folder.
/// What:
/// `AtomicU64` is a whole number of 64 bits that can be changed safely from several threads at once,
/// unlike a plain `u64`,
/// and without a lock unlike `Mutex<u64>`.
/// Why:
/// Two prompts in one process must never choose the same folder name at the same instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// let nextFolderNumber: bigint = 0n;
/// ```
use std::sync::atomic::AtomicU64;

/// Import the memory-order choice for that shared number.
/// What:
/// `Ordering` says how strictly an atomic operation orders other memory operations;
/// `Relaxed` only guarantees that the operation itself is one indivisible step.
/// Why:
/// The number only has to be different for each caller in this process,
/// so no other memory needs ordering around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS changes numbers on one thread.
/// ```
use std::sync::atomic::Ordering;

/// Import the program's name.
/// What:
/// `PROGRAM_NAME` is the fixed text a person types to start the program,
/// borrowed for the whole run.
/// Why:
/// Each results folder's name starts with the program's name,
/// so a person or a cleanup tool can tell whose folder it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRAM_NAME } from '../naming_the_program/program_name.ts';
/// ```
use crate::naming_the_program::program_name::PROGRAM_NAME;

/// Import the operating system choice and the chooser for this process.
/// What:
/// `OperatingSystem` names Unix and Windows,
/// and `operating_system_of_this_process` picks the one this binary runs on.
/// Why:
/// The results folder sits under `XDG_RUNTIME_DIR` on Unix and the per-user temporary folder on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem, operatingSystemOfThisProcess } from '../knowing_the_operating_system/operating_system.ts';
/// ```
use crate::knowing_the_operating_system::operating_system::{
    OperatingSystem,
    operating_system_of_this_process,
};

/// Import the path check for each operating system's rules.
/// What:
/// `path_is_absolute_on` asks whether a path is absolute under Unix or Windows spelling.
/// Why:
/// On Windows a drive-rooted or UNC path counts as absolute while a Linux test still checks Unix paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathIsAbsoluteOn } from '../knowing_the_operating_system/paths_on_the_operating_system.ts';
/// ```
use crate::knowing_the_operating_system::paths_on_the_operating_system::path_is_absolute_on;

/// What:
/// The permission bits for one prompt's results folder.
/// `u32` is the whole number type `Permissions::from_mode` takes;
/// its siblings `u64` and `i32` would need a conversion first.
/// Why:
/// Only the owner may enter the folder,
/// as the design requires `0700`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_ONLY_FOLDER_MODE = 0o700;
/// ```
const OWNER_ONLY_FOLDER_MODE: u32 = 0o700;

/// What:
/// The first number a results folder name can get in a process.
/// Why:
/// A counter starts at its first whole number,
/// named here instead of written in the static's initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FOLDER_NUMBER = 0n;
/// ```
const FIRST_FOLDER_NUMBER: u64 = 0;

/// What:
/// How much the folder number grows for each new folder.
/// Why:
/// Each call must get the next number,
/// so the step is one and is named beside the counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXT_FOLDER_NUMBER_STEP = 1n;
/// ```
const NEXT_FOLDER_NUMBER_STEP: u64 = 1;

/// What:
/// The last folder number given in this process.
/// `AtomicU64` is shared safely between threads and `Mutex<u64>` would add a lock nobody needs.
/// Why:
/// Two prompts started from one process must not choose the same folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFolderNumber = FIRST_FOLDER_NUMBER;
/// ```
static NEXT_FOLDER_NUMBER: AtomicU64 = AtomicU64::new(FIRST_FOLDER_NUMBER);

/// What:
/// Creates one folder with the owner-only mode on Unix and a plain folder on Windows.
/// Why:
/// Unix needs `0700` from the first instant,
/// while Windows has access lists instead of mode bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createPrivateFolder(path: string, mode: number): void
/// ```
#[cfg(unix)]
fn create_private_folder(
    path: &Path,
    mode: u32,
) -> Result<(), std::io::Error> {
    // `mode(mode)` asks the operating system to create the folder with these permission bits.
    return fs::DirBuilder::new().mode(mode).create(path);
}

/// What:
/// Creates one folder on a system without Unix permission bits.
/// Why:
/// The folder is still made for the worker;
/// Windows access lists belong to a later piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createPrivateFolder(path: string, mode: number): void { mkdirSync(path, { recursive: false }); }
/// ```
#[cfg(not(unix))]
fn create_private_folder(
    path: &Path,
    _mode: u32,
) -> Result<(), std::io::Error> {
    // `DirBuilder::new().create(path)` makes just this one folder.
    return fs::DirBuilder::new().create(path);
}

/// What:
/// Sets one folder's permission bits on Unix and does nothing on Windows.
/// Why:
/// `0700` must be exact despite a restrictive umask on Unix,
/// while Windows has no Unix mode bits to set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setPrivatePermissions(path: string, mode: number): void { if (process.platform !== 'win32') chmodSync(path, mode); }
/// ```
#[cfg(unix)]
fn set_private_permissions(
    path: &Path,
    mode: u32,
) -> Result<(), std::io::Error> {
    // `Permissions::from_mode(mode)` builds the exact permission bits to apply.
    return fs::set_permissions(path, fs::Permissions::from_mode(mode));
}

/// What:
/// Leaves a Windows folder's permissions unchanged.
/// Why:
/// The Windows open already succeeded,
/// and access lists are not Unix permission bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setPrivatePermissions(path: string, mode: number): void {}
/// ```
#[cfg(not(unix))]
fn set_private_permissions(
    _path: &Path,
    _mode: u32,
) -> Result<(), std::io::Error> {
    // `Ok(())` reports success without changing any access list.
    return Ok(());
}

/// What:
/// Builds the runtime folder path from the operating system and the environment values it rests on.
/// `Option<&OsStr>` is either a borrowed environment value or nothing;
/// its siblings `OsString` and `&str` would own the value or require UTF-8.
/// Why:
/// Keeping the environment read outside this function lets tests check every case without changing process-wide variables.
/// Unix reads `XDG_RUNTIME_DIR` only,
/// while Windows prefers an absolute `XDG_RUNTIME_DIR` and otherwise uses the per-user temporary folder from `TEMP` or `TMP`.
/// An unset,
/// empty or relative value gives `None`,
/// and no other folder is tried in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeDirectoryFrom(operatingSystem: OperatingSystem, xdgRuntimeDir?: string, tempDirectory?: string): string | undefined {
///   if (operatingSystem === 'windows') {
///     if (xdgRuntimeDir !== undefined && xdgRuntimeDir !== '' && pathIsAbsoluteOn('windows', xdgRuntimeDir)) return xdgRuntimeDir;
///     if (tempDirectory !== undefined && tempDirectory !== '' && pathIsAbsoluteOn('windows', tempDirectory)) return tempDirectory;
///     return undefined;
///   }
///   if (xdgRuntimeDir === undefined || xdgRuntimeDir === '') return undefined;
///   if (!pathIsAbsoluteOn('unix', xdgRuntimeDir)) return undefined;
///   return xdgRuntimeDir;
/// }
/// ```
pub fn runtime_directory_from(
    operating_system: OperatingSystem,
    xdg_runtime_dir: Option<&OsStr>,
    temp_directory: Option<&OsStr>,
) -> Option<PathBuf> {
    // What:
    // `if operating_system == OperatingSystem::Windows` picks the Windows folder rule.
    // Why:
    // Windows reads the per-user temporary folder when `XDG_RUNTIME_DIR` is not an absolute path,
    // while Unix keeps using `XDG_RUNTIME_DIR` alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (operatingSystem === 'windows') { /* ... */ }
    // ```
    if operating_system == OperatingSystem::Windows {
        // What:
        // `if let Some(value) = xdg_runtime_dir && !value.is_empty() && path_is_absolute_on(operating_system, value)`
        // runs only for a set, non-empty and absolute XDG variable.
        // Why:
        // The owner chose that a set absolute XDG variable wins on Windows as on Unix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (xdgRuntimeDir !== undefined && xdgRuntimeDir !== '' && pathIsAbsoluteOn('windows', xdgRuntimeDir)) return xdgRuntimeDir;
        // ```
        if let Some(value) = xdg_runtime_dir
            && !value.is_empty()
            && path_is_absolute_on(operating_system, value)
        {
            // `Some(PathBuf::from(value))` owns the borrowed XDG runtime path and wraps it as present.
            return Some(PathBuf::from(value));
        }
        // What:
        // `if let Some(value) = temp_directory && !value.is_empty() && path_is_absolute_on(operating_system, value)`
        // runs only for a set, non-empty and absolute per-user temporary folder.
        // Why:
        // Windows has no `XDG_RUNTIME_DIR`, so the per-user temporary folder holds each prompt's results folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tempDirectory !== undefined && tempDirectory !== '' && pathIsAbsoluteOn('windows', tempDirectory)) return tempDirectory;
        // ```
        if let Some(value) = temp_directory
            && !value.is_empty()
            && path_is_absolute_on(operating_system, value)
        {
            // `Some(PathBuf::from(value))` owns the per-user temporary folder path and wraps it as present.
            return Some(PathBuf::from(value));
        }
        // `None` means Windows had no usable XDG or temporary folder variable.
        return None;
    }
    // What:
    // `if let Some(value) = xdg_runtime_dir` reads the present variant out of the `Option`.
    // `Option` is Rust's way to say a value may be absent without using `null`.
    // Why:
    // Only a present environment value can name the runtime folder on Unix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (xdgRuntimeDir !== undefined) { /* ... */ }
    // ```
    if let Some(value) = xdg_runtime_dir {
        // `is_empty()` checks for the empty operating system text that counts as unset.
        if value.is_empty() {
            return None;
        }
        // What:
        // `path_is_absolute_on(operating_system, value)` asks whether the Unix path starts at the file system root.
        // Why:
        // A relative path would depend on the shell's current folder,
        // so the same prompt could keep results in different places and leave an old folder behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!pathIsAbsoluteOn('unix', xdgRuntimeDir)) return undefined;
        // ```
        if !path_is_absolute_on(operating_system, value) {
            return None;
        }
        // What:
        // `Some(...)` wraps a present value in `Option`,
        // and `PathBuf::from` turns the borrowed operating system text into an owned path.
        // Why:
        // The caller keeps the runtime folder path while it creates and removes this prompt's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return xdgRuntimeDir;
        // ```
        return Some(PathBuf::from(value));
    }
    // What:
    // `None` is the absent variant of `Option`.
    // Why:
    // Without a runtime variable there is no private place the design allows for results.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Gives the runtime folder named by this program's environment.
/// Why:
/// The caller gets `None` when no usable folder variable is set,
/// empty or absolute,
/// and then makes no results folder at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeDirectory(): string | undefined {
///   const os = operatingSystemOfThisProcess();
///   const temp = os === 'windows' ? (process.env.TEMP ?? process.env.TMP) : undefined;
///   return runtimeDirectoryFrom(os, process.env.XDG_RUNTIME_DIR, temp);
/// }
/// ```
pub fn runtime_directory() -> Option<PathBuf> {
    // What:
    // `env::var_os` returns the variable as an owned operating system text or `None`.
    // `.as_deref()` borrows the text out of that `Option` as `Option<&OsStr>`,
    // so the value can be handed to `runtime_directory_from` without copying.
    // Why:
    // Reading the variables in this one place keeps the environment lookup out of the pure builder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runtimeDirectoryFrom(process.env.XDG_RUNTIME_DIR);
    // ```
    let operating_system: OperatingSystem = operating_system_of_this_process();
    // `xdg_runtime_dir` holds the optional XDG runtime value for either system.
    let xdg_runtime_dir: Option<std::ffi::OsString> = env::var_os("XDG_RUNTIME_DIR");
    // What:
    // `match operating_system` reads the Windows temporary variable only on Windows.
    // Why:
    // Unix keeps its existing rule and never picks up a stray `TEMP` variable as a runtime folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temp = operatingSystem === 'windows' ? (process.env.TEMP ?? process.env.TMP) : undefined;
    // ```
    let temp_directory: Option<std::ffi::OsString> = match operating_system {
        // `OperatingSystem::Windows` reads `TEMP` first and falls back to `TMP`.
        OperatingSystem::Windows => env::var_os("TEMP").or_else(|| return env::var_os("TMP")),
        // `OperatingSystem::Unix` never reads a temporary-folder variable.
        OperatingSystem::Unix => None,
    };
    // What:
    // `runtime_directory_from(...)` builds the runtime folder path from the system and the two borrowed values.
    // Why:
    // The pure builder decides absoluteness under each system's rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runtimeDirectoryFrom(operating_system, xdg_runtime_dir, temp_directory);
    // ```
    return runtime_directory_from(
        operating_system,
        xdg_runtime_dir.as_deref(),
        temp_directory.as_deref(),
    );
}

/// What:
/// Makes one private folder for one prompt inside an existing runtime folder and returns its path.
/// Why:
/// Each prompt needs a folder of its own,
/// readable by the owner alone,
/// so the worker can write results there and remove it when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createResultsFolderIn(runtimeDirectory: string): string {
///   if (!runtimeDirectory.startsWith('/')) throw new Error('not absolute');
///   const metadata = statSync(runtimeDirectory);
///   if (!metadata.isDirectory()) throw new Error('not a folder');
///   while (true) {
///     const number = nextFolderNumber;
///     nextFolderNumber += NEXT_FOLDER_NUMBER_STEP;
///     const path = join(runtimeDirectory, `${PROGRAM_NAME}-${process.pid}-${number}`);
///     try { mkdirSync(path, { mode: 0o700 }); chmodSync(path, 0o700); return path; }
///     catch (error) { if (error.code !== 'EEXIST') throw error; }
///   }
/// }
/// ```
pub fn create_results_folder_in(runtime_directory: &Path) -> Result<PathBuf, String> {
    // What:
    // `.is_absolute()` checks that the runtime folder path starts at the file system root.
    // Why:
    // A relative path would place results under whatever folder happen to be current,
    // which is not a private runtime folder at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!runtimeDirectory.startsWith('/')) throw new Error('not absolute');
    // ```
    if !path_is_absolute_on(
        operating_system_of_this_process(),
        runtime_directory.as_os_str(),
    ) {
        return Err(format!(
            "the runtime folder {} is not an absolute path, so no results folder was made",
            runtime_directory.display()
        ));
    }
    // What:
    // `fs::metadata` asks the file system about the runtime path and returns a `Result`.
    // `Result` has two variants: `Ok(value)` holds the finished answer,
    // and `Err(error)` holds what went wrong.
    // `match` reads whichever variant is present.
    // Why:
    // The folder must already exist as a folder;
    // creating it here could make a world-readable folder in the wrong place under a typo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata: Stats;
    // try { metadata = statSync(runtimeDirectory); }
    // catch (error) { throw new Error(`cannot use the runtime folder ${runtimeDirectory}: ${error}`); }
    // ```
    let metadata: fs::Metadata = match fs::metadata(runtime_directory) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "cannot use the runtime folder {}: {error}",
                runtime_directory.display()
            ));
        }
    };
    // `metadata.is_dir()` checks whether the path names a folder rather than a file or other entry.
    if !metadata.is_dir() {
        return Err(format!(
            "the runtime path {} is not a folder",
            runtime_directory.display()
        ));
    }
    // What:
    // `loop { ... }` repeats the body until a `return` or `break` leaves it.
    // Why:
    // A folder name already left by a crashed process with the same process number is skipped by taking the next number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { /* ... */ }
    // ```
    loop {
        // What:
        // `.fetch_add(NEXT_FOLDER_NUMBER_STEP, Ordering::Relaxed)` returns the old number
        // and adds the named step in one indivisible step.
        // Why:
        // Even two threads making prompt folders at the same moment get different numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = nextFolderNumber;
        // nextFolderNumber += NEXT_FOLDER_NUMBER_STEP;
        // ```
        let number: u64 = NEXT_FOLDER_NUMBER.fetch_add(NEXT_FOLDER_NUMBER_STEP, Ordering::Relaxed);
        // `std::process::id` gives this process's number from the operating system;
        // `u32` is the type it returns on Linux.
        let process_number: u32 = std::process::id();
        // `format!` joins the program name and both numbers into one folder name.
        let folder_name: String = format!("{PROGRAM_NAME}-{process_number}-{number}");
        // `runtime_directory.join(&folder_name)` puts that one folder name under the runtime folder.
        let path: PathBuf = runtime_directory.join(&folder_name);
        // What:
        // `fs::DirBuilder::new()` builds a way to create one folder,
        // `.mode(OWNER_ONLY_FOLDER_MODE)` asks for mode `0700` from the first instant,
        // and `.create(&path)` makes it and returns a `Result`.
        // `&path` lends the path to the call instead of moving it.
        // Why:
        // Creating the folder with its private mode avoids a moment when its contents could be read by another account.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(path, { mode: 0o700 });
        // ```
        let created: Result<(), std::io::Error> =
            create_private_folder(&path, OWNER_ONLY_FOLDER_MODE);
        // `match created` handles the success and each kind of failure.
        match created {
            Ok(()) => {
                // What:
                // `fs::Permissions::from_mode(OWNER_ONLY_FOLDER_MODE)` builds permission bits from the named mode,
                // and `fs::set_permissions` applies them to the folder.
                // Why:
                // A restrictive umask could have removed the owner's own read and write bits,
                // and the folder must be exactly `0700`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // chmodSync(path, 0o700);
                // ```
                if let Err(error) = set_private_permissions(&path, OWNER_ONLY_FOLDER_MODE) {
                    // What:
                    // `fs::remove_dir(&path)` removes the empty folder just made.
                    // The `let _ =` discards a cleanup failure because the permission error is the one to report.
                    // Why:
                    // A folder whose mode could not be set must not be left behind for a worker to use.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // try { rmdirSync(path); } catch {}
                    // ```
                    let _ = fs::remove_dir(&path);
                    return Err(format!(
                        "cannot keep the results folder {} private: {error}",
                        path.display()
                    ));
                }
                // `Ok(path)` wraps the finished folder path as the success variant of `Result`.
                return Ok(path);
            }
            // What:
            // `Err(error) if error.kind() == ErrorKind::AlreadyExists` is a failure whose reason is an existing entry,
            // and `continue` starts the loop again with the next number.
            // Why:
            // Another caller may have chosen this stale name;
            // any other failure means the runtime folder cannot hold the results folder and is reported at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // catch: if (error.code === 'EEXIST') continue; else throw error;
            // ```
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "cannot make the results folder {}: {error}",
                    path.display()
                ));
            }
        }
    }
}
