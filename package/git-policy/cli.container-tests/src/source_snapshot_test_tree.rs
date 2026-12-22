//! What:
//!  The gate source snapshot port with its root settings and placement files.
//! Why:
//!  The image needs the wrapper tree plus `clippy.toml`,
//!  the repository settings file and the planning data at the paths the crate resolves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { copySourceSnapshot } from './native-test-snapshot.ts';
//! ```

/// What:
///  `IMAGE_ROOT_DIRECTORY` is the stage directory mirroring `/work`.
/// Why:
///  The planning data lands below that directory,
///  which the Containerfile copies to `/work`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { imageRootDirectory } from './native-layered-build.ts';
/// ```
use crate::container_image_containerfile::IMAGE_ROOT_DIRECTORY;
/// What:
///  `repository_settings_file_name_of` picks the repository settings file name.
/// Why:
///  The current name wins,
///  the earlier name is used when only it exists,
///  and a missing pair falls back to the current name for the copy to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { repositorySettingsFileName } from './native-test-settings-file.ts';
/// ```
use crate::container_image_settings_file::repository_settings_file_name_of;
/// What:
///  `resolve_lexically` follows Node's `path.resolve` without filesystem lookup.
/// Why:
///  The root files resolve against the working directory with three parent steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // resolve('../../../clippy.toml');
/// ```
use crate::fuzz_options_paths::resolve_lexically;
/// What:
///  `SourceSnapshotError` carries the copy and settings lookup refusals.
/// Why:
///  Every failure reaches the caller with the captured error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::source_snapshot_error::SourceSnapshotError;
/// What:
///  `SnapshotEntry` and `copy_wrapper_snapshot` copy the wrapper tree with extra entries.
/// Why:
///  The source snapshot adds its three root files to the shared wrapper list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { copyWrapperSnapshot } from './native-wrapper-snapshot.ts';
/// ```
use crate::source_snapshot_wrapper::{
    SnapshotEntry,
    copy_wrapper_snapshot,
};
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The function accepts the package,
///  repository,
///  working and context directories without owning them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  The planning data file the placement controls read at run time.
/// Why:
///  It stands below the repository root and must land below `image-root`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planningDataName = 'doc/planning/cli-git-source-layout-groups.json';
/// ```
pub const PLANNING_DATA_NAME: &str = "doc/planning/cli-git-source-layout-groups.json";

/// What:
///  Copy the wrapper tree plus the three repository root files the gate tests read.
/// Why:
///  Root entries resolve with `../../../` from the package working directory,
///  while the settings name resolves from the repository root,
///  matching the captured TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copySourceSnapshot({ context }): Promise<void> {
///   const settingsFile = await repositorySettingsFileName();
///   await copyWrapperSnapshot({ context, additionalEntries: [
///     { from: resolve('../../../clippy.toml'), to: join(context, 'clippy.toml') },
///     { from: resolve('../../../', settingsFile), to: join(context, settingsFile) },
///     { from: resolve('../../../', planningDataName), to: join(context, imageRootDirectory, planningDataName) },
///   ] });
/// }
/// ```
pub fn copy_source_snapshot(
    package_root: &Path,
    repository_root: &Path,
    working_directory: &Path,
    context: &Path,
) -> Result<(), SourceSnapshotError> {
    // Resolve the settings file name from the repository root.
    let settings_file: String = match repository_settings_file_name_of(repository_root) {
        Ok(name) => name,
        Err(error) => {
            return Err(SourceSnapshotError::Io {
                message: error.to_string(),
            });
        }
    };
    // Resolve the three root files relative to the package working directory.
    let root_step: &Path = Path::new("../../../");
    let additional_entries: [SnapshotEntry; 3] = [
        SnapshotEntry {
            from: resolve_lexically(working_directory, &root_step.join("clippy.toml")),
            to: context.join("clippy.toml"),
        },
        SnapshotEntry {
            from: resolve_lexically(working_directory, &root_step.join(&settings_file)),
            to: context.join(&settings_file),
        },
        SnapshotEntry {
            from: resolve_lexically(working_directory, &root_step.join(PLANNING_DATA_NAME)),
            to: context.join(IMAGE_ROOT_DIRECTORY).join(PLANNING_DATA_NAME),
        },
    ];
    return copy_wrapper_snapshot(package_root, context, &additional_entries);
}
