//! What:
//!  Fill the test image's build context with the source snapshot,
//!  dependency stand-ins,
//!  vendored registry sources and generated Containerfile.
//! Why:
//!  The image has no network,
//!  so every input it compiles is copied or written here before the build.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-images.ts` and `native-test-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writeTheBuildContext({ context, base, jobs })
//! ```

/// What:
/// imports crate::container_image_base_image_constants::repository_root.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_base_image_constants::repository_root;
/// What:
/// imports IMAGE_ROOT_DIRECTORY,
/// TestContainerfileInput,
/// test_containerfile.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_containerfile::{
    IMAGE_ROOT_DIRECTORY,
    TestContainerfileInput,
    test_containerfile,
};
/// Import the reading of the manifests.
/// What:
///  `wrapper_crates_of` lists the wrapper and every crate its manifests reach,
///  the wrapper first.
/// Why:
///  The dependency stand-ins and the Containerfile name exactly the crates the snapshot copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperCratesOf } from './crates-read-from-the-manifests';
/// ```
use crate::crates_read_from_the_manifests::wrapper_crates_of;
/// What:
/// imports crate::container_image_settings_file::repository_settings_file_name_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_settings_file::repository_settings_file_name_of;
/// What:
/// imports crate::fuzz_options_copy_entry::copy_tree.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_copy_entry::copy_tree;
/// What:
/// imports crate::fuzz_options_inputs::SnapshotEntry.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_inputs::SnapshotEntry;
/// What:
/// imports crate::fuzz_options_paths::path_text.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports crate::fuzz_options_snapshot::wrapper_snapshot_entries.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_snapshot::wrapper_snapshot_entries;
/// What:
/// imports GateCommandRunner,
/// PlainGateCommands.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandRunner,
    PlainGateCommands,
};
/// What:
/// imports crate::remote_prepare_gate_images_stubs::write_dependency_stubs_with.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_images_stubs::write_dependency_stubs_with;
/// What:
/// imports crate::remote_prepare_gate_images_vendor::vendor_locked_dependencies_with.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_images_vendor::vendor_locked_dependencies_with;
/// What:
/// imports crate::remote_prepare_verification_error::NativeVerificationError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_error::NativeVerificationError;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::path::PathBuf.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::PathBuf;

/// What:
///  `PLANNING_DATA_NAME` is the placement data path below the repository root.
/// Why:
///  The source-guard controls read it from the image's unpacked tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planningDataName = 'doc/planning/cli-git-source-layout-groups.json';
/// ```
const PLANNING_DATA_NAME: &str = "doc/planning/cli-git-source-layout-groups.json";

/// What:
///  `copy_source_snapshot_from` copies the wrapper crates and root files into a build context.
/// Why:
///  The image compiles the real sources over the stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copySourceSnapshot({ context }): Promise<void>
/// ```
pub fn copy_source_snapshot_from(
    repository_root_path: &Path,
    context: &Path,
) -> Result<(), NativeVerificationError> {
    let settings_file: String = match repository_settings_file_name_of(repository_root_path) {
        Ok(name) => name,
        Err(error) => return Err(NativeVerificationError::new(error.to_string())),
    };
    let package_root: PathBuf = repository_root_path.join("package");
    let mut entries: Vec<SnapshotEntry> = wrapper_snapshot_entries(package_root.as_path(), context);
    entries.push(SnapshotEntry {
        from: repository_root_path.join("clippy.toml"),
        to: context.join("clippy.toml"),
    });
    entries.push(SnapshotEntry {
        from: repository_root_path.join(settings_file.as_str()),
        to: context.join(settings_file.as_str()),
    });
    entries.push(SnapshotEntry {
        from: repository_root_path.join(PLANNING_DATA_NAME),
        to: context.join(IMAGE_ROOT_DIRECTORY).join(PLANNING_DATA_NAME),
    });
    let mut failures: usize = 0;
    for entry in &entries {
        if copy_tree(entry.from.as_path(), entry.to.as_path(), true).is_err() {
            failures += 1;
        }
    }
    if failures > 0 {
        return Err(NativeVerificationError::new(format!(
            "Copying {failures} snapshot entries into {} failed.",
            path_text(context)
        )));
    }
    return Ok(());
}

/// What:
///  `write_the_build_context_from` fills one context and writes its Containerfile.
/// Why:
///  Tests pass a disposable repository and fake Cargo runner while production uses the real tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeTheBuildContext({ context, base, jobs }): Promise<void>
/// ```
pub fn write_the_build_context_from(
    runner: &mut dyn GateCommandRunner,
    repository_root_path: &Path,
    context: &Path,
    base: &str,
    jobs: u64,
    settings_file: &str,
) -> Result<(), NativeVerificationError> {
    copy_source_snapshot_from(repository_root_path, context)?;
    let package_root: PathBuf = repository_root_path.join("package");
    let crates: Vec<String> = wrapper_crates_of(package_root.as_path());
    write_dependency_stubs_with(runner, context, crates.as_slice())?;
    let vendor_name: String = format!("{IMAGE_ROOT_DIRECTORY}/vendor");
    let config_name: String = format!("{IMAGE_ROOT_DIRECTORY}/.cargo");
    vendor_locked_dependencies_with(
        runner,
        context,
        "package/git-policy/cli/Cargo.toml",
        vendor_name.as_str(),
        config_name.as_str(),
    )?;
    let containerfile: String = test_containerfile(&TestContainerfileInput {
        base,
        jobs,
        settings_file,
        // What: `&crates[1..]` borrows every member after the first.
        // Why:  The first is the wrapper, whose layer is written apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pathCrates: crates.slice(1),
        // ```
        path_crates: &crates[1..],
    });
    let containerfile_path: PathBuf = context.join("Containerfile");
    if let Err(error) = std::fs::write(containerfile_path.as_path(), containerfile.as_bytes()) {
        return Err(NativeVerificationError::new(error.to_string()));
    }
    return Ok(());
}

/// What:
///  `write_the_build_context` fills a context from this repository with the real command runner.
/// Why:
///  The gate image build calls this before starting podman build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeTheBuildContext({ context, base, jobs });
/// ```
pub fn write_the_build_context(
    context: &Path,
    base: &str,
    jobs: u64,
) -> Result<(), NativeVerificationError> {
    let root: PathBuf = repository_root();
    let settings_file: String = match repository_settings_file_name_of(root.as_path()) {
        Ok(name) => name,
        Err(error) => return Err(NativeVerificationError::new(error.to_string())),
    };
    let mut runner: PlainGateCommands = PlainGateCommands::new();
    return write_the_build_context_from(
        &mut runner,
        root.as_path(),
        context,
        base,
        jobs,
        settings_file.as_str(),
    );
}
