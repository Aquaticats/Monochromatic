//! What:
//! The one file an install leaves in its store when the install step ends,
//! the path that file lives at for a scope,
//! and the two writes this tool makes to it:
//! one that leaves it and one that takes it away.
//! Why:
//! The owner chose on 2026-12-04 that a path unit starts the cleanup pass when an install leaves a marker file in
//! the store
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! the section "The owner's answer on what starts `mpm-shadow`'s cleanup pass",
//! lines 8308 to 8329:
//! "`install` writes the marker file when it ends,
//! and starts nothing.
//! ... The pass removes the file first,
//! then cleans.").
//! The name and the path stand here and nowhere else,
//! because a unit file's `PathExists=` and the install that leaves the file have to spell one name,
//! and a name written twice drifts.
//! A caller imports this module and never builds the path itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-marker-an-install-leaves.ts
//! export const MARKER_FILE_NAME = 'an-install-finished';
//! export function markerFile(scope: Scope): string
//! export function leaveTheMarker(scope: Scope): string  // throws
//! export function removeTheMarker(scope: Scope): string | undefined  // throws
//! ```

/// Imports `fs` from `std`,
/// the file-system module both writes go through,
/// whose sibling for a file read is `fs::read`.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// the closed set of the system's own reasons a call failed,
/// whose sibling `std::io::Error` carries one of them beside the system's words.
use std::io::ErrorKind;
/// Imports the owning path type,
/// which outlives the call that made it,
/// whose borrowed sibling is `Path`.
use std::path::PathBuf;

/// Imports `ToolchainError` from `super::error`,
/// the one failure type every toolchain command answers with.
use super::error::ToolchainError;
/// Imports the scope whose store holds the marker.
use super::scope::Scope;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The name of the file an install leaves in its store,
/// and the file name the path unit watches for.
/// Why:
/// The owner's answer names this file in its own words
/// ("`PathExists=<store>/an-install-finished`"),
/// so the answer's spelling is the one this constant holds,
/// and the unit text and the install that leaves the file read the same constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_FILE_NAME = 'an-install-finished';
/// ```
pub const MARKER_FILE_NAME: &str = "an-install-finished";

/// What:
/// `pub fn marker_file(scope: &Scope) -> PathBuf` answers the file a scope's install leaves in its store.
/// Why:
/// The store is the scope's toolchain root,
/// so a checkout's marker and a machine-wide one sit apart,
/// each in the folder its own pass cleans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerFile(scope: Scope): string { return join(scope.toolchainRoot, MARKER_FILE_NAME) }
/// ```
pub fn marker_file(scope: &Scope) -> PathBuf {
    // What: `.join(...)` builds the child path of the store the scope already computed.
    // Why: `Scope` owns every path a command uses, so no caller builds this one from the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(scope.toolchainRoot, MARKER_FILE_NAME)
    // ```
    return scope.toolchain_root.join(MARKER_FILE_NAME);
}

/// What:
/// `pub fn leave_the_marker(scope: &Scope) -> Result<PathBuf, ToolchainError>` writes the marker and answers the path
/// it wrote.
/// Why:
/// This is the one file write the owner's answer says `install` gains,
/// and a store that cannot take it is a store whose cleanup pass never starts,
/// so the failure says which file and which folder in one sentence rather than passing in silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheMarker(scope: Scope): string { writeFileSync(markerFile(scope), ''); return markerFile(scope) }
/// ```
pub fn leave_the_marker(scope: &Scope) -> Result<PathBuf, ToolchainError> {
    let path: PathBuf = marker_file(scope);
    // What:
    // the store folder, made if this account has none yet.
    // Why:
    // an install of a plan holding no tool installs nothing into the store and so never makes the folder,
    // and the marker is a file inside it;
    // the store is this tool's own folder, so making it is this write's to do rather than a person's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(scope.toolchainRoot, { recursive: true })
    // ```
    if let Err(error) = fs::create_dir_all(&scope.toolchain_root) {
        return Err(ToolchainError::failure(format!(
            "cannot make the store {} the marker would sit in, so no cleanup pass starts on this account until an \
             install can write it: {error}",
            shown_in_a_sentence(&scope.toolchain_root)
        )));
    }
    // What: `OpenOptions::new().create(true).write(true).truncate(true).open(...)` asks the kernel for a file that is
    //  made if it is not there and emptied if it is,
    //  and answers a handle this call drops at once.
    // Why: the marker is a name and not a document, so it holds no bytes;
    //  emptying it means an install that ends during a pass leaves a file whose write the manager sees again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = openSync(path, 'w')
    // ```
    let opened = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&path);
    return match opened {
        Ok(_handle) => Ok(path),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot leave the marker {} in {}, so no cleanup pass starts on this account until an install can \
             write it: {error}",
            shown_in_a_sentence(&path),
            shown_in_a_sentence(&scope.toolchain_root)
        ))),
    };
}

/// What:
/// `pub fn remove_the_marker(scope: &Scope) -> Result<Option<PathBuf>, ToolchainError>` takes the marker away and
/// answers the path it removed,
/// or `None` when there was none.
/// Why:
/// The pass removes the file first and only then cleans
/// (the owner's answer,
/// line 8315),
/// so this is the pass's first act,
/// and a store that cannot lose the file is a store the pass refuses to clean,
/// because a pass that cleaned while the file stood would be started again at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheMarker(scope: Scope): string | undefined { try { unlinkSync(markerFile(scope)); return markerFile(scope) } catch (error) { if (error.code === 'ENOENT') return undefined; throw error } }
/// ```
pub fn remove_the_marker(scope: &Scope) -> Result<Option<PathBuf>, ToolchainError> {
    let path: PathBuf = marker_file(scope);
    // What: `fs::remove_file(...)` asks the kernel to unlink the name and answers a `Result`.
    // Why: one call is the whole of the removal, and its failure is the sentence below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = unlinkSync(path)
    // ```
    let removed = fs::remove_file(&path);
    return match removed {
        Ok(()) => Ok(Some(path)),
        // What: `error.kind() == ErrorKind::NotFound` is the system's own word for a name that is not there.
        // Why: a pass that found no marker was started by a person or by a path unit whose file another pass already
        //  took, and neither state is a failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return undefined
        // ```
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot remove the marker {}, so this pass cleans nothing: {error}",
            shown_in_a_sentence(&path)
        ))),
    };
}
