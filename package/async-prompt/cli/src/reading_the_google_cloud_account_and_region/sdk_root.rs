//! What:
//! Finds the installation-wide `properties` file of the Google Cloud SDK,
//! the file `gcloud` loads from its SDK root before the active configuration file.
//! Why:
//! The record names that file as a source `gcloud` reads and Starship does not.
//! `gcloud` finds its SDK root by walking up to a folder holding `.install`.
//! This piece chooses to start that same walk from the `gcloud` program on `PATH`,
//! because a prompt has no gcloud Python source path to start from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function installationPropertiesPath(environment: GoogleCloudEnvironment): string | undefined;
//! ```

/// Import the file metadata functions.
/// What:
/// `fs` is the standard library's file module;
/// `fs::metadata` reads a path's type and permissions,
/// and `fs::canonicalize` resolves every symbolic link to one real path.
/// Both return an error as a value instead of throwing.
/// Why:
/// Locating `gcloud` checks that a path is an executable file,
/// and finding its SDK root follows the links a `/usr/bin/gcloud` symlink uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Paths are only observed while searching,
/// and the found SDK root is returned owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function sdkRoot(path: string): string | undefined;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the fields that say how a Unix file's permission bits are read.
/// What:
/// `PermissionsExt` is the Unix-specific trait that adds `.mode()` to a file's permissions.
/// It is under `os::unix` because Windows uses access lists instead of these bits.
/// Why:
/// A `PATH` entry counts as a program only when it is executable,
/// as the shell's `command -v` decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// // On Unix a file's mode bits are read with statSync(path).mode.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
/// The environment values that locate the installed program.
/// Why:
/// The SDK root is found through `PATH` and the platform's path separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudEnvironment } from './environment.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::environment::GoogleCloudEnvironment;

/// What:
/// Import the operating system choice.
/// Why:
/// The separator between folders on `PATH` differs between Unix and Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OperatingSystem } from '../knowing_the_operating_system/operating_system.ts';
/// ```
use crate::knowing_the_operating_system::operating_system::OperatingSystem;

/// What:
/// The name of the `gcloud` program as it stands in `PATH`.
/// Why:
/// The installation root is found from this program's resolved path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_PROGRAM_NAME = 'gcloud';
/// ```
const GCLOUD_PROGRAM_NAME: &str = "gcloud";

/// What:
/// The marker folder that names a Google Cloud SDK root,
/// the literal `.install` from the installed Cloud SDK's `config.py:264`.
/// Why:
/// `gcloud`'s `Paths.sdk_root` walks upward until it finds a folder holding this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SDK_MARKER_FOLDER_NAME = '.install';
/// ```
const SDK_MARKER_FOLDER_NAME: &str = ".install";

/// What:
/// The installation-wide properties file name,
/// the literal `properties` from the installed Cloud SDK's `config.py:265`.
/// Why:
/// The located SDK root holds this file at its top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SDK_PROPERTIES_FILE_NAME = 'properties';
/// ```
const SDK_PROPERTIES_FILE_NAME: &str = "properties";

/// What:
/// The separator between path entries on Unix-like systems.
/// Why:
/// `PATH` is one text holding paths separated by this character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNIX_PATH_SEPARATOR = ':';
/// ```
const UNIX_PATH_SEPARATOR: char = ':';

/// What:
/// The separator between path entries on Windows.
/// Why:
/// Windows `PATH` uses a semicolon between its paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_PATH_SEPARATOR = ';';
/// ```
const WINDOWS_PATH_SEPARATOR: char = ';';

/// What:
/// The permission bits that make a Unix file executable by someone.
/// It is the union of owner,
/// group and other execute bits (`0o111`) in Unix permission notation.
/// Why:
/// A `PATH` entry that cannot be executed is not the program the shell would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE_MASK = 0o111;
/// ```
#[cfg(unix)]
const EXECUTABLE_MODE_MASK: u32 = 0o111;

/// What:
/// Finds the installation-wide `properties` file path through the `gcloud` program on `PATH`.
/// `Option<PathBuf>` is a path that may be absent;
/// its siblings are `Result<PathBuf, Error>` for a failure with a reason
/// and a plain `PathBuf` for a path that always exists.
/// Why:
/// A missing `gcloud` or a program with no `.install` ancestor leaves no installation properties to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installationPropertiesPath(environment: GoogleCloudEnvironment): string | undefined
/// ```
pub fn installation_properties_path(environment: &GoogleCloudEnvironment) -> Option<PathBuf> {
    // What:
    // `as_deref()` borrows the optional `PATH` text as `Option<&str>`,
    // and the `?` takes the text out of a present option,
    // ending this function with `None` when the option is absent.
    // `&str` borrows the environment text; its sibling `String` would copy it.
    // Why:
    // Without `PATH` there is no list of places to look for the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = environment.searchPath;
    // if (searchPath === undefined) return undefined;
    // ```
    let search_path: &str = environment.search_path.as_deref()?;
    // What:
    // `match` on the operating system chooses the separator character for `PATH`.
    // Why:
    // Unix lists paths with `:` and Windows with `;`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const separator = environment.operatingSystem === 'windows' ? ';' : ':';
    // ```
    let separator: char = match environment.operating_system {
        OperatingSystem::Unix => UNIX_PATH_SEPARATOR,
        OperatingSystem::Windows => WINDOWS_PATH_SEPARATOR,
    };
    // What:
    // `split(separator)` walks the borrowed `PATH` text one directory at a time without allocating a list.
    // Why:
    // Each directory may hold a `gcloud` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of searchPath.split(separator)) {
    // ```
    for directory in search_path.split(separator) {
        if directory.is_empty() {
            continue;
        }
        // What:
        // `PathBuf::from(directory).join(GCLOUD_PROGRAM_NAME)` builds the candidate program path
        // owned by `candidate`; its sibling `Path` would only borrow it.
        // Why:
        // The candidate is checked and then canonicalized, which needs a path that lives this round.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(directory, 'gcloud');
        // ```
        let candidate: PathBuf = PathBuf::from(directory).join(GCLOUD_PROGRAM_NAME);
        if !is_executable_file(&candidate) {
            continue;
        }
        // What:
        // `let Some(sdk_root) = ... else { continue; }` extracts the found root
        // or moves to the next `PATH` directory when this program's ancestry holds no `.install`.
        // Why:
        // A wrapper or an unrelated `gcloud` name can stand earlier in `PATH`;
        // the real installation further along is still the one whose `properties` file applies.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = sdkRootOfGcloudProgram(candidate);
        // if (root === undefined) continue;
        // ```
        let Some(sdk_root) = sdk_root_of_gcloud_program(&candidate) else {
            continue;
        };
        // What:
        // `.join(SDK_PROPERTIES_FILE_NAME)` appends the file name to the owned SDK root path,
        // and `Some(...)` wraps the owned path as present.
        // Why:
        // `gcloud` reads `<SDK root>/properties` as its installation-wide file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return join(root, 'properties');
        // ```
        return Some(sdk_root.join(SDK_PROPERTIES_FILE_NAME));
    }
    return None;
}

/// What:
/// Finds the SDK root above a `gcloud` program path by walking upward for a folder holding `.install`.
/// `Option<PathBuf>` is the root when one is found;
/// its sibling `Result<PathBuf, Error>` would need a reason,
/// though an absent marker is ordinary,
/// and plain `PathBuf` cannot say "none found".
/// Why:
/// This mirrors `gcloud`'s own `FindDirectoryContaining(..., '.install')`:
/// it resolves symbolic links first,
/// then checks each parent folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sdkRootOfGcloudProgram(program: string): string | undefined
/// ```
pub fn sdk_root_of_gcloud_program(program: &Path) -> Option<PathBuf> {
    // What:
    // `fs::canonicalize` follows every symbolic link and returns the owned real path,
    // as a `Result<PathBuf, io::Error>`.
    // `.ok()` turns that result into an `Option<PathBuf>`, dropping the error,
    // and the `?` passes `None` out of this function when it fails.
    // Why:
    // `/usr/bin/gcloud` is often a symbolic link into the SDK;
    // `gcloud` also resolves its own path with `realpath` before searching upward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let realProgram: string;
    // try { realProgram = realpathSync(program); } catch { return undefined; }
    // ```
    let real_program: PathBuf = fs::canonicalize(program).ok()?;
    // What:
    // `.parent()` borrows the folder holding the program as `Option<&Path>`,
    // and the `?` takes that borrowed folder out or returns `None` when the path has no parent.
    // Why:
    // The search starts at the program's own folder and climbs toward the filesystem root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let directory = dirname(realProgram);
    // if (!directory) return undefined;
    // ```
    let mut directory: &Path = real_program.parent()?;
    // What:
    // `loop` repeats the marker check and climbs one parent each time until `return` or `parent()` is `None`.
    // Why:
    // The SDK root can sit any number of folders above `bin/gcloud`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    //   if (isDirectory(join(directory, '.install'))) return directory;
    //   const parent = dirname(directory);
    //   if (parent === directory) return undefined;
    //   directory = parent;
    // }
    // ```
    loop {
        // What:
        // `.join(SDK_MARKER_FOLDER_NAME).is_dir()` builds the marker path and asks whether it is a folder.
        // Why:
        // A file named `.install` is not the marker directory `gcloud`'s `FindDirectoryContaining` requires.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statSync(join(directory, '.install')).isDirectory()) return directory;
        // ```
        if directory.join(SDK_MARKER_FOLDER_NAME).is_dir() {
            // What:
            // `.to_path_buf()` copies the borrowed directory into an owned `PathBuf`.
            // Why:
            // The caller keeps the SDK root after this borrow ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return directory;
            // ```
            return Some(directory.to_path_buf());
        }
        // What:
        // `.parent()` borrows the folder above as `Option<&Path>`, and the `?` takes it out
        // or ends the search with `None` at the filesystem root.
        // Why:
        // Walking stops when there is no folder above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(directory);
        // if (parent === directory) return undefined;
        // directory = parent;
        // ```
        let parent: &Path = directory.parent()?;
        directory = parent;
    }
}

/// What:
/// Says whether a path is a file someone may execute.
/// Why:
/// A directory or a plain data file named `gcloud` on `PATH` is not the program the shell would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean
/// ```
#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    // What:
    // `fs::metadata(path)` follows links and returns `Result<Metadata, io::Error>`.
    // The `match` keeps the metadata or returns `false` for a missing or unreadable path.
    // Why:
    // A `PATH` entry that does not exist is not a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata;
    // try { metadata = statSync(path); } catch { return false; }
    // ```
    let metadata: fs::Metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(_) => return false,
    };
    if !metadata.is_file() {
        return false;
    }
    // What:
    // `.permissions().mode()` reads the full Unix mode bits as `u32`;
    // `mode & EXECUTABLE_MODE_MASK` keeps only the execute bits,
    // and `!= 0` asks whether any is set.
    // Why:
    // A program on `PATH` must be executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (metadata.mode & 0o111) !== 0;
    // ```
    let mode: u32 = metadata.permissions().mode();
    return mode & EXECUTABLE_MODE_MASK != 0;
}

/// What:
/// Says whether a path is a file on a system whose files have no Unix execute bits.
/// Why:
/// The Windows branch keeps this module compilable there,
/// where a file's extension decides whether it is a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean
/// ```
#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    return path.is_file();
}
