//! What:
//! The launcher file itself:
//! the hard link (or copy) of the newest installed `chromapm` that a tree's exposed links point at,
//! placed with a rename,
//! and the record written beside it.
//! Why:
//! The source may be a symbolic link:
//! a release archive's install leaves a link beside the folder it unpacked into,
//! and a hard link of a symbolic link is another symbolic link,
//! whose relative target then resolves beside the launcher instead of beside the version directory.
//! So the file the link resolves to is what a launcher must be.
//! The record names the metadata of the program the launcher was made from and of the file it became,
//! so an install whose launchers already stand copies and renames none.
//! One copy for a folder serves its other launchers as hard links.
//! A launcher folder under a repository whose link to the 860 drive dangles is never made:
//! the plain message of the repository link check comes before any write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function isSameFile(first: string, second: string): boolean
//! export function ensureLauncher(scope: Scope, toolId: string, name: string, real: string): string
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports what this module uses from `super::super::launcher_source`.
use super::super::launcher_source::{
    launcher_source,
    running_program,
};
/// Imports what this module uses from `super::super::repository_link_cause`.
use super::super::repository_link_cause::{
    CHECK_DEADLINE,
    LinkVerdict,
    repository_link_verdict,
};
/// Imports `Scope` from `super::super::scope`.
use super::super::scope::Scope;
/// Imports the file-name helper.
use super::super::util::file_name_text;
/// Imports the one atomic write the launcher and the lock share.
use super::super::util::write_atomically;
/// Imports the file's own identity read from its sibling module.
use super::a_file_identity::identity_of;
/// Imports what this module uses from the launcher module.
use super::{
    FileIdentity,
    LaunchRecord,
    RECORD_SUFFIX,
    parse_record,
    record_path,
    render_record,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// Whether both paths name the same ordinary file (the same device and inode),
/// which a rename between two links of one file would silently leave as two names.
#[cfg(unix)]
fn is_same_file(
    first: &Path,
    second: &Path,
) -> bool {
    /// Imports `MetadataExt` from `std::os::unix::fs`.
    use std::os::unix::fs::MetadataExt;
    return match (fs::symlink_metadata(first), fs::symlink_metadata(second)) {
        (Ok(left), Ok(right)) => left.dev() == right.dev() && left.ino() == right.ino(),
        _ => false,
    };
}

/// Without inodes every placement replaces the target.
#[cfg(not(unix))]
fn is_same_file(
    _first: &Path,
    _second: &Path,
) -> bool {
    return false;
}

/// What:
/// A launcher in `launcher_dir` other than `target`
/// whose record says it was made from `source`
/// and whose file still matches the placed identity in that record.
/// Why:
/// A second launcher of the same folder can be a hard link to the first instead of another copy of the program.
fn a_sibling_launcher(
    source: &FileIdentity,
    launcher_dir: &Path,
    target: &Path,
) -> Option<PathBuf> {
    let entries = fs::read_dir(launcher_dir).ok()?;
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path == target {
            continue;
        }
        let name: String = file_name_text(&path);
        if name.starts_with('.') || name.ends_with(RECORD_SUFFIX) {
            continue;
        }
        if !matches!(fs::metadata(&path), Ok(metadata) if metadata.is_file()) {
            continue;
        }
        let Ok(text) = fs::read_to_string(record_path(&path)) else {
            continue;
        };
        let Some(record) = parse_record(&text) else {
            continue;
        };
        if record.source != Some(*source) || record.placed != identity_of(&path) {
            continue;
        }
        return Some(path);
    }
    return None;
}

/// What:
/// Makes the launcher for binary `name` of a repository-published tool in this tree and returns its path.
/// The record is written after its launcher from the identities the placed file has.
/// Why:
/// The tree's exposed links and postinstall links point here instead of at the real binary,
/// and the launcher is a copy of the newest installed `chromapm`
/// (`launcher_source`),
/// never of whichever copy happened to run `install`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ensureLauncher(scope: Scope, tool: LockedTool, name: string, real: string): string
/// ```
pub fn ensure_launcher(
    scope: &Scope,
    tool_id: &str,
    name: &str,
    real: &Path,
) -> Result<PathBuf, ToolchainError> {
    let source: PathBuf = launcher_source(scope, running_program()?, cfg!(target_os = "linux"))?;
    return ensure_launcher_from(scope, tool_id, name, real, &source);
}

/// Makes the launcher from `source`,
/// the program that was already found for this scope.
/// Why:
/// Tests hand in a small stand-in source file on another file system without starting a program.
fn ensure_launcher_from(
    scope: &Scope,
    tool_id: &str,
    name: &str,
    real: &Path,
    source: &Path,
) -> Result<PathBuf, ToolchainError> {
    // A launcher folder under a repository whose link to the 860 drive does not resolve is never made:
    // the plain message of the repository link check comes before any write.
    if let LinkVerdict::NotReady {
        message,
    } = repository_link_verdict(&scope.home, &scope.launcher_dir, CHECK_DEADLINE)
    {
        return Err(ToolchainError::failure(message));
    }
    if let Err(error) = fs::create_dir_all(&scope.launcher_dir) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&scope.launcher_dir)
        )));
    }
    let launcher: PathBuf = scope.launcher_dir.join(name);
    let record_at: PathBuf = record_path(&launcher);
    // A link on the way to the program is followed: the launcher must be the program's own file.
    let source_file: PathBuf = fs::canonicalize(source).unwrap_or(source.to_path_buf());
    let source_identity: Option<FileIdentity> = identity_of(&source_file);
    let placed_before: Option<FileIdentity> = identity_of(&launcher);
    let mut record = LaunchRecord {
        tool_id: tool_id.to_string(),
        lock_file: scope.lock_file.clone(),
        real: real.to_path_buf(),
        scope: scope.kind,
        source: source_identity,
        placed: placed_before,
    };
    if source_identity.is_some()
        && placed_before.is_some()
        && fs::read(&record_at).ok().as_deref() == Some(render_record(&record).as_bytes())
    {
        return Ok(launcher);
    }
    if !is_same_file(&source_file, &launcher) {
        let temporary: PathBuf = launcher.with_file_name(format!(
            ".{}.{}.bin",
            file_name_text(&launcher),
            std::process::id()
        ));
        // Best effort: a leftover from a killed run is replaced; absence is the normal case.
        let _ = fs::remove_file(&temporary);
        let mut linked: bool = fs::hard_link(&source_file, &temporary).is_ok();
        if !linked
            && let Some(identity) = source_identity
            && let Some(sibling) = a_sibling_launcher(&identity, &scope.launcher_dir, &launcher)
            && fs::hard_link(&sibling, &temporary).is_ok()
        {
            linked = true;
        }
        if !linked {
            if let Err(error) = fs::copy(&source_file, &temporary) {
                return Err(ToolchainError::failure(format!(
                    "cannot copy {} to {}: {error}",
                    shown_in_a_sentence(source),
                    shown_in_a_sentence(&temporary)
                )));
            }
            #[cfg(all(test, unix))]
            self::tests::count_a_copy();
        }
        if let Err(error) = fs::rename(&temporary, &launcher) {
            return Err(ToolchainError::failure(format!(
                "cannot place {}: {error}",
                shown_in_a_sentence(&launcher)
            )));
        }
        #[cfg(all(test, unix))]
        self::tests::count_a_rename();
    }
    record.placed = identity_of(&launcher);
    let record_text: String = render_record(&record);
    if fs::read(&record_at).ok().as_deref() != Some(record_text.as_bytes()) {
        write_atomically(&record_at, record_text.as_bytes())?;
    }
    return Ok(launcher);
}

/// The controls of launcher placement over two file systems.
#[cfg(all(test, unix))]
#[path = "making_the_launcher_tests.rs"]
mod tests;
