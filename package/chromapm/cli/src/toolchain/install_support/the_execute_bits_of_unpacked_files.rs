//! What:
//! The execute bit of the files an unpacked archive placed:
//! how many levels below the install directory those files are looked for,
//! the one file that is marked executable,
//! and the walk that marks every launcher a row names.
//! Why:
//! Some archives (zip files above all) unpack launchers without their execute bit,
//! so a toolchain installed from one holds programs the shell refuses to run;
//! marking them here is the step that makes such a copy usable,
//! and it happens below the install directory rather than wherever a caller happens to be.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-execute-bits-of-unpacked-files.ts
//! const EXEC_SCAN_MAX_DEPTH = 4;
//! export function makeExecutable(path: string): void;  // throws
//! export function restoreExecBits(root: string, names: string[]): string[]
//! ```

/// Imports `fs` from `std`,
/// the module that sets a file's mode and lists a directory.
use std::fs;
/// Imports `Path` and `PathBuf` from `std::path`,
/// the borrowed root a caller hands in and the owned paths the walk builds.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from the toolchain error module,
/// the failure setting a mode answers with.
use super::super::error::ToolchainError;
/// Imports the file name of a path as text,
/// which is what a row's declared bin name is compared against.
use super::super::util::file_name_text;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// How many levels below the install directory `restore_exec_bits` looks for the launchers.
/// What:
///     Four levels,
/// matching `find_bin_under`,
/// so a program inside a macOS app bundle or JDK home is marked.
/// Why:
///     A deeper archive layout would otherwise be linked by name while its file stayed non-executable.
const EXEC_SCAN_MAX_DEPTH: usize = 4;

/// Marks a file executable (mode 0755 on Unix;
/// nothing to do elsewhere).
pub fn make_executable(path: &Path) -> Result<(), ToolchainError> {
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`.
        use std::os::unix::fs::PermissionsExt;
        if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o755)) {
            return Err(ToolchainError::failure(format!(
                "cannot mark {} executable: {error}",
                shown_in_a_sentence(path)
            )));
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    return Ok(());
}

/// What:
/// Marks the files named in `names` executable anywhere within `EXEC_SCAN_MAX_DEPTH` levels below `root`;
///           returns the names it fixed.
/// Why:
/// Some archives (zip files above all) unpack launchers without their execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function restoreExecBits(root: string, names: string[]): string[]
/// ```
pub fn restore_exec_bits(
    root: &Path,
    names: &[String],
) -> Vec<String> {
    let mut fixed: Vec<String> = Vec::new();
    let mut level: Vec<PathBuf> = vec![root.to_path_buf()];
    for depth in 0..=EXEC_SCAN_MAX_DEPTH {
        let mut next: Vec<PathBuf> = Vec::new();
        for directory in &level {
            let Ok(entries) = fs::read_dir(directory) else {
                continue;
            };
            let mut paths: Vec<PathBuf> = Vec::new();
            for entry in entries.flatten() {
                paths.push(entry.path());
            }
            paths.sort();
            for path in paths {
                let name: String = file_name_text(&path);
                if path.is_dir() {
                    if depth < EXEC_SCAN_MAX_DEPTH {
                        next.push(path);
                    }
                } else if path.is_file() && names.contains(&name) && make_executable(&path).is_ok()
                {
                    fixed.push(name);
                }
            }
        }
        level = next;
    }
    return fixed;
}
