//! What:
//!  Read-only process and cgroup file access behind one trait.
//! Why:
//!  The TypeScript readers call `node:fs/promises` with an injectable process root and
//!  tests sometimes inject a failing read.
//!  One trait lets production read the real filesystem and lets tests read disposable fake trees
//!  or return controlled errors without touching host state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { readFile, readlink, readdir } from 'node:fs/promises';
//! ```

/// Import the typed failure shared by all readers.
use crate::claim_identity_errors::SystemError;
/// Import filesystem calls for the production implementation.
use std::fs;
/// Import borrowed paths.
use std::path::Path;

/// What:
///  The read-only filesystem calls the claim identity modules make.
/// Why:
///  Production uses the real filesystem while tests substitute disposable fake procedures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcFiles = {
///   readFile(path: string, encoding: 'utf8'): Promise<string>;
///   readlink(path: string): Promise<string>;
///   readdir(path: string): Promise<string[]>;
/// };
/// ```
pub trait ProcFiles {
    /// What:
    ///  Reads one file as UTF-8 text.
    /// Why:
    ///  Stat,
    ///  status,
    ///  cgroup and boot files are small text documents.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readFile(path, 'utf8');
    /// ```
    fn read_text(
        &self,
        path: &Path,
    ) -> Result<String, SystemError>;

    /// What:
    ///  Reads the target text of one symbolic link.
    /// Why:
    ///  A process's namespace is the text of its `ns/pid` link.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readlink(path);
    /// ```
    fn read_link(
        &self,
        path: &Path,
    ) -> Result<String, SystemError>;

    /// What:
    ///  Lists entry names of one directory.
    /// Why:
    ///  Foreign owner scans and claim generation listings read directory names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readdir(path);
    /// ```
    fn read_dir(
        &self,
        path: &Path,
    ) -> Result<Vec<String>, SystemError>;
}

/// What:
///  The production reader that calls the operating system.
/// Why:
///  Default entry points read `/proc` and `/sys/fs/cgroup` through this unit value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const systemProcFiles = { readFile, readlink, readdir };
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemProcFiles;

/// What:
///  The shared production reader value.
/// Why:
///  Defaults need a constant reference without constructing a fresh unit value at each call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const systemProcFiles = { readFile, readlink, readdir };
/// ```
pub const SYSTEM_PROC_FILES: SystemProcFiles = SystemProcFiles;

/// What:
///  Converts a Rust path name to the lossy text Node returns.
/// Why:
///  The TypeScript readers manipulate path names as strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(name);
/// ```
fn path_text(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// What:
///  Implements the production reader with standard filesystem calls.
/// Why:
///  The claim modules read only files and links,
///  never write them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readlink, readdir } from 'node:fs/promises';
/// ```
impl ProcFiles for SystemProcFiles {
    /// What:
    ///  Reads the path's bytes and replaces invalid UTF-8 as Node does.
    /// Why:
    ///  A torn record with invalid bytes must reach the record parser as text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readFile(path, 'utf8');
    /// ```
    fn read_text(
        &self,
        path: &Path,
    ) -> Result<String, SystemError> {
        let bytes: Result<Vec<u8>, std::io::Error> = fs::read(path);
        return match bytes {
            Ok(found) => Ok(String::from_utf8_lossy(found.as_slice()).into_owned()),
            Err(error) => Err(SystemError::from_io(&error)),
        };
    }

    /// What:
    ///  Reads a symbolic link target as text.
    /// Why:
    ///  A process namespace link holds text such as `pid:[4026531836]`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readlink(path);
    /// ```
    fn read_link(
        &self,
        path: &Path,
    ) -> Result<String, SystemError> {
        let target: Result<std::path::PathBuf, std::io::Error> = fs::read_link(path);
        return match target {
            Ok(found) => Ok(path_text(found.as_path())),
            Err(error) => Err(SystemError::from_io(&error)),
        };
    }

    /// What:
    ///  Lists directory entry names as lossy text.
    /// Why:
    ///  Generation names and process ids are parsed from those names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readdir(path);
    /// ```
    fn read_dir(
        &self,
        path: &Path,
    ) -> Result<Vec<String>, SystemError> {
        let entries: Result<fs::ReadDir, std::io::Error> = fs::read_dir(path);
        let listing: fs::ReadDir = match entries {
            Ok(found) => found,
            Err(error) => return Err(SystemError::from_io(&error)),
        };
        let mut names: Vec<String> = Vec::<String>::new();
        for entry in listing {
            let item: Result<fs::DirEntry, std::io::Error> = entry;
            let found: fs::DirEntry = match item {
                Ok(value) => value,
                Err(error) => return Err(SystemError::from_io(&error)),
            };
            let name: std::ffi::OsString = found.file_name();
            names.push(path_text(Path::new(name.as_os_str())));
        }
        return Ok(names);
    }
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_proc_files_tests.rs"]
mod tests;
