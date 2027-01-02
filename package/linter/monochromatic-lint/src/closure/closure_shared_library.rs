//! What:
//!  The rule's own library in the shared closure cache:
//!  the hash of the files of its package that go into its build,
//!  the folder named by that hash under the compiler,
//!  and the cargo build that produces the library once for all worktrees.
//! Why:
//!  `cargo dylint --path <library>` built the rule's library under a folder derived from the worktree's own path,
//!  so every worktree compiled it again.
//!  Building it here into `<cache>/…/<toolchain>/library-<hash>/` and passing `cargo dylint --lib-path <file>`
//!  lets every worktree on that compiler and source state reuse one build.
//!  The path holds the hash,
//!  so a changed rule can never be answered by the old build,
//!  and Cargo's own lock in the folder makes a second builder wait for the first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SharedRun = { targetFolder: Path; libraryPath: Path; locks: File };
//! function prepareSharedRun(root: Path, cargo: Path, library: Path, toolchain: string, search: string, now: Date): SharedRun;
//! ```

/// Import the shared folder lease.
use crate::closure::closure_shared::choose_target_folder;
/// Import the library build and copy.
use crate::closure::closure_shared_build::ensure_library;
/// Import the source hash and folder path.
use crate::closure::closure_shared_hash::{
    library_content_hash,
    library_folder_of,
};
/// Import the borrowed operating-system PATH text,
///  the file type the run holds,
///  the native path types,
///  and the clock reading the folder check takes.
use std::{
    ffi::OsStr,
    fs::File,
    path::{
        Path,
        PathBuf,
    },
    time::SystemTime,
};

/// What:
///  One run's shared target folder and built library,
///  with the holds that keep them.
/// Why:
///  The lease keeps another run out of the target folder while this run's cargo works,
///  and keeps cleanup from removing this compiler's folder;
///  the library path is what `cargo dylint --lib-path` loads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedRun = { targetFolder: Path; libraryPath: Path; inUse: File; runLock: File };
/// ```
pub(crate) struct SharedRun {
    /// The numbered folder Cargo uses as its target and build folder.
    pub target_folder: PathBuf,
    /// The rule library's file,
    ///  whose name holds the compiler,
    ///  under the folder named by the hash of its sources.
    pub library_path: PathBuf,
    /// The held shared lock on the compiler's in-use lock file.
    _in_use: File,
    /// The held exclusive lock on the numbered folder's lock file.
    _run_lock: File,
}

/// What:
///  Prepare one run's shared target folder and built library.
/// Why:
///  The target folder is leased before the library is built,
///  so the in-use lock keeps cleanup away while the library build runs,
///  and a failure at the shared place leaves the caller to work as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareSharedRun(root: Path, cargo: Path, library: Path, toolchain: string, search: string, now: Date): SharedRun;
/// ```
pub(crate) fn prepare_shared_run(
    root: &Path,
    cargo: &Path,
    library: &Path,
    toolchain: &str,
    search: &OsStr,
    now: SystemTime,
) -> Result<SharedRun, String> {
    let lease = choose_target_folder(root, toolchain, now)?;
    let hash: String = library_content_hash(library)?;
    let folder: PathBuf = library_folder_of(root, toolchain, hash.as_str());
    let library_path: PathBuf =
        ensure_library(cargo, library, toolchain, folder.as_path(), search)?;
    return Ok(SharedRun {
        target_folder: lease.folder,
        library_path,
        _in_use: lease.in_use,
        _run_lock: lease.run_lock,
    });
}

/// Shared library build controls stay outside release artifacts.
#[cfg(test)]
#[path = "closure_shared_library_tests.rs"]
mod tests;
