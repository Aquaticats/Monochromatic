//! What:
//!  The one function a caller of this crate uses:
//!  from the manifest of a package in the source checkout and the manifest of the same package in
//!  the destination,
//!  it copies the package's workspace build folder,
//!  cleans it and publishes it,
//!  and says what came of it.
//! Why:
//!  `cargo-shadow` calls one copy before a package's first build,
//!  and the Git program's service calls the same copy for a new worktree,
//!  so both use one door and neither reaches the other's records,
//!  service or tool runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CopyOutcome =
//!   | { kind: 'filled'; entries: number; bytes: number }
//!   | { kind: 'already-there' }
//!   | { kind: 'nothing-to-copy' }
//!   | { kind: 'failed'; reason: string; sourceMissing: boolean };
//! function copyBuildFolder(source: SourcePackageManifest, destination: DestinationPackageManifest, fill: Fill): CopyOutcome;
//! ```

/// Import the runner,
/// the write,
/// the encoder and the copy a filling runs with.
use crate::copying_a_build_folder::build_folder_filling::Fill;
/// Import the filling work and the answers it hands back.
use crate::copying_a_build_folder::build_folder_filling::{
    FillFailure,
    Filled,
    FillingRequest,
    FillingStats,
    fill_one_with_stats_classified,
};
/// Import the owned filesystem paths a manifest names.
use std::path::PathBuf;

/// What:
///  What the manifest of a package in the source checkout says about its workspace's build folder.
/// Why:
///  The source build folder is where the dependency builds worth keeping stand,
///  and the package's manifest and its workspace give that one directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourcePackageManifest = { buildDirectory: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourcePackageManifest {
    /// The workspace build directory of the package in the source checkout.
    pub build_directory: PathBuf,
}

/// What:
///  What the manifest of the same package in the destination says about its workspace's build folder.
/// Why:
///  The clean runs in the package's workspace root,
///  removes the workspace's member packages from the copy,
///  and publishes under the destination's build directory,
///  or cleans the state the add moved aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DestinationPackageManifest = { workspaceRoot: string; buildDirectory: string; members: string[]; stagedIn?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DestinationPackageManifest {
    /// The package's workspace root in the destination,
    /// where the clean runs.
    pub workspace_root: PathBuf,
    /// The destination workspace's build directory.
    pub build_directory: PathBuf,
    /// The package names of the workspace,
    /// which the clean removes from the copy.
    pub members: Vec<String>,
    /// Where the add moved the destination's own copied build state,
    /// or nothing when the filling clones the source's build folder.
    pub staged_in: Option<PathBuf>,
}

/// What:
///  What one call of the door came to.
/// Why:
///  A caller reports a filled copy,
///  keeps a folder a build already made,
///  learns that there was nothing to copy,
///  or reads why the copy failed and whether its source was absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopyOutcome =
///   | { kind: 'filled'; entries: number; bytes: number }
///   | { kind: 'already-there' }
///   | { kind: 'nothing-to-copy' }
///   | { kind: 'failed'; reason: string; sourceMissing: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CopyOutcome {
    /// The copy was published under the destination's build directory name.
    Filled(
        /// The counts of the clone the published copy holds,
        /// all zero when the add staged the state itself.
        FillingStats,
    ),
    /// The destination already held a build folder,
    /// which was kept.
    AlreadyThere(
        /// The counts of the clone this filling made,
        /// all zero when the folder was there before it cloned.
        FillingStats,
    ),
    /// There was no staged state or source build folder to copy.
    NothingToCopy,
    /// The copy could not be made,
    /// and the failure says why and whether the source was absent.
    Failed(
        /// Why the copy failed,
        /// and whether the source build directory was absent.
        FillFailure,
    ),
}

/// What:
///  Copy one package's workspace build folder from the source checkout into the destination,
///  clean it and publish it,
///  or say what was already there or what failed.
/// Why:
///   It is the crate's one door:
///  `cargo-shadow` calls it before a package's first build,
///  and the wrapper's service calls it with the manifests its record already read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyBuildFolder(source: SourcePackageManifest, destination: DestinationPackageManifest, fill: Fill): CopyOutcome;
/// ```
pub fn copy_build_folder(
    source: &SourcePackageManifest,
    destination: &DestinationPackageManifest,
    fill: &Fill,
) -> CopyOutcome {
    let staged_missing: bool = destination
        .staged_in
        .as_ref()
        .is_some_and(|path| return !path.exists());
    let request: FillingRequest = FillingRequest {
        root: destination.workspace_root.clone(),
        from: Some(source.build_directory.clone()),
        to: destination.build_directory.clone(),
        members: destination.members.clone(),
        staged_in: destination.staged_in.clone(),
    };
    return match fill_one_with_stats_classified(fill, &request) {
        Ok((Filled::Published, stats)) => CopyOutcome::Filled(stats),
        Ok((Filled::Kept, stats)) => {
            if staged_missing {
                CopyOutcome::NothingToCopy
            } else {
                CopyOutcome::AlreadyThere(stats)
            }
        }
        Err(failure) => CopyOutcome::Failed(failure),
    };
}

/// The door's controls stay out of the release library.
#[cfg(test)]
#[path = "the_crate_door_tests.rs"]
mod tests;
