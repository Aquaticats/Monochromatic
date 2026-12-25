//! Build context preparation for the gate live test image.
//!
//! What:
//!  Creates the disposable context,
//!  copies the wrapper snapshot,
//!  writes the dependency stand-ins,
//!  vendors locked dependencies
//!  and writes the generated Containerfile.
//! Why:
//!  The recorded TypeScript leaves exactly these files for the image build
//!  and removes the context on both success and failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // createNativeContext -> copySourceSnapshot -> writeDependencyStubs
//! // -> vendorLockedDependencies -> writeFile Containerfile
//! ```

/// Import the borrowed path type.
///
/// What:
///     `Path` is a borrowed filesystem path,
///     here the repository,
///     package and working folders;
///     its sibling `PathBuf` owns a path.
/// Why:
///     the preparation takes its three folders as borrowed paths from the caller's input record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryRoot: string;
/// ```
use std::path::Path;

/// Import the container limits and their job-count helper.
///
/// What:
///     `ContainerLimits` is the parsed CPU,
///     memory,
///     process and disk bounds one container runs under,
///     and `parallel_jobs` derives how many Cargo jobs fit those limits;
///     their siblings are the flag builders the image build uses.
/// Why:
///     the Containerfile the context holds states the job count the build gets from `parallel_jobs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parallelJobs } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    parallel_jobs,
};

/// Import the test Containerfile generator.
///
/// What:
///     `IMAGE_ROOT_DIRECTORY` is the directory under a stage's tree root that mirrors the image's `/work`,
///     `TestContainerfileInput` is the base image,
///     job count and settings file name the file is made from,
///     and `test_containerfile` renders the file's text;
///     their sibling is the rule for the image run's argument list.
/// Why:
///     the context preparation writes the generated Containerfile after it copies the snapshot and vendors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { testContainerfile } from './native-test-containerfile.ts';
/// ```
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
/// Import the repository settings file name finder.
///
/// What:
///     `repository_settings_file_name_of` answers which settings file name the repository root holds
///     (the current name or the earlier one) or refuses with its operating-system error.
/// Why:
///     the copy step brings that file into the context under the name the snapshot names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await repositorySettingsFileNameOf(root);
/// ```
use crate::container_image_settings_file::repository_settings_file_name_of;
/// Import the build path's refusal type and its local step names.
///
/// What:
///     `GateLiveBuildError` is one refusal of the gate live image build path,
///     and `GateLiveBuildIoStep` names which local file step refused;
///     their siblings are the error type's conversion helpers.
/// Why:
///     each local step of the preparation reports a failure as `GateLiveBuildError::io` with its step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLiveBuildError } from './gate-live-build-error.ts';
/// ```
use crate::gate_live_build_error::{
    GateLiveBuildError,
    GateLiveBuildIoStep,
};
/// Import the build context prefix and vendor manifest constants.
///
/// What:
///     `GATE_LIVE_BUILD_CONTEXT_PREFIX` is the prefix the disposable build context folder is named with,
///     and `GATE_LIVE_BUILD_VENDOR_MANIFEST` is the manifest under the context whose locked dependencies are vendored;
///     their siblings are the build type records in the same module.
/// Why:
///     the context is made under the prefix and the vendoring step reads the manifest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLiveBuildContextPrefix, gateLiveBuildVendorManifest } from './gate-live-build-types.ts';
/// ```
use crate::gate_live_build_types::{
    GATE_LIVE_BUILD_CONTEXT_PREFIX,
    GATE_LIVE_BUILD_VENDOR_MANIFEST,
};
/// Import the disposable context record and its folder maker.
///
/// What:
///     `NativeContext` owns one disposable folder and removes it when dropped,
///     and `create_native_context_in` makes a fresh folder under a given parent with a prefix;
///     their siblings are the cleanup helpers for image folders.
/// Why:
///     the preparation makes its build context under the session's scratch folder
///     and lets it go away when the value is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using context = await createNativeContextIn({ base, prefix });
/// ```
use crate::image_retention_scratch::{
    NativeContext,
    create_native_context_in,
};
/// Import the dependency stand-in writer.
///
/// What:
///     `write_dependency_stubs_with_program` writes one stand-in manifest per dependency crate into a tree
///     so a Cargo metadata query answers without the network.
/// Why:
///     the preparation writes the stand-ins before it vendors the locked dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeDependencyStubs({ treeRoot, crates });
/// ```
use crate::source_snapshot_layered::write_dependency_stubs_with_program;
/// Import the source snapshot copy step.
///
/// What:
///     `copy_source_snapshot` copies the wrapper's sources,
///     the settings file and the planning data into the build context.
/// Why:
///     the context must hold every file the image build reads before the Containerfile is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copySourceSnapshot({ context, repositoryRoot, settingsFile });
/// ```
use crate::source_snapshot_test_tree::copy_source_snapshot;
/// Import the vendoring step and its options.
///
/// What:
///     `VendorOptions` names the manifest,
///     vendor folder and config file the vendoring writes,
///     and `vendor_locked_dependencies_with_program` vendors the locked dependencies into the context;
///     their siblings are the snapshot copy step above.
/// Why:
///     the context preparation vendors the locked dependencies so the image build needs no network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await vendorLockedDependencies({ context, manifest, vendorName });
/// ```
use crate::source_snapshot_vendor::{
    VendorOptions,
    vendor_locked_dependencies_with_program,
};

/// Typed inputs for one gate live build context preparation.
pub struct GateLiveBuildContextInput<'input> {
    /// Repository root holding the settings file and planning data.
    pub repository_root: &'input Path,
    /// Package directory holding the wrapper snapshot crates.
    pub package_root: &'input Path,
    /// Working directory the gate commands resolve root files from.
    pub working_directory: &'input Path,
    /// Parent directory receiving the disposable context child.
    pub context_parent: &'input Path,
    /// Content-addressed base image ID written into the Containerfile.
    pub base_image_id: &'input str,
    /// Suite limits whose CPUs decide the compile jobs.
    pub container_limits: &'input ContainerLimits,
    /// Cargo program word or absolute stand-in path.
    pub cargo_program: &'input Path,
}

/// Prepare one disposable gate image context owned by the returned guard.
///
/// What:
///  Creates the context under the caller's parent,
///  copies the wrapper snapshot and repository root files,
///  writes the dependency stand-ins,
///  vendors the locked dependencies,
///  and writes the Containerfile with the derived base ID.
/// Why:
///  Dropping the returned guard removes the context whether the later build succeeds or fails.
pub fn prepare_gate_live_build_context(
    input: &GateLiveBuildContextInput<'_>
) -> Result<NativeContext, GateLiveBuildError> {
    let context: NativeContext =
        match create_native_context_in(GATE_LIVE_BUILD_CONTEXT_PREFIX, input.context_parent) {
            Ok(created) => created,
            Err(error) => {
                return Err(GateLiveBuildError::io(
                    GateLiveBuildIoStep::CreateBuildContext,
                    error.to_string(),
                ));
            }
        };
    copy_source_snapshot(
        input.package_root,
        input.repository_root,
        input.working_directory,
        context.path(),
    )?;
    let crates: Vec<String> = wrapper_crates_of(input.package_root);
    write_dependency_stubs_with_program(
        context.path(),
        crates.as_slice(),
        input.working_directory,
        input.cargo_program,
    )?;
    let vendor_options: VendorOptions = VendorOptions {
        manifest: String::from(GATE_LIVE_BUILD_VENDOR_MANIFEST),
        vendor_name: format!("{IMAGE_ROOT_DIRECTORY}/vendor"),
        config_name: format!("{IMAGE_ROOT_DIRECTORY}/.cargo"),
    };
    vendor_locked_dependencies_with_program(
        context.path(),
        &vendor_options,
        input.working_directory,
        input.cargo_program,
    )?;
    let settings_file: String = match repository_settings_file_name_of(input.repository_root) {
        Ok(name) => name,
        Err(error) => {
            return Err(GateLiveBuildError::io(
                GateLiveBuildIoStep::RepositorySettingsFile,
                error.to_string(),
            ));
        }
    };
    let containerfile_text: String = test_containerfile(&TestContainerfileInput {
        base: input.base_image_id,
        jobs: parallel_jobs(input.container_limits),
        settings_file: settings_file.as_str(),
        // What: `&crates[1..]` borrows every member after the first, the wrapper.
        // Why:  The wrapper's layer is written apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pathCrates: crates.slice(1),
        // ```
        path_crates: &crates[1..],
    });
    let containerfile_path = context.path().join("Containerfile");
    if let Err(error) = std::fs::write(containerfile_path.as_path(), containerfile_text.as_bytes())
    {
        return Err(GateLiveBuildError::io(
            GateLiveBuildIoStep::WriteContainerfile,
            error.to_string(),
        ));
    }
    return Ok(context);
}
