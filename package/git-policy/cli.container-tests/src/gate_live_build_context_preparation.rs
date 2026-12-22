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

use std::path::Path;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    parallel_jobs,
};

use crate::container_image_containerfile::{
    IMAGE_ROOT_DIRECTORY,
    TestContainerfileInput,
    test_containerfile,
    wrapper_crates,
};
use crate::container_image_settings_file::repository_settings_file_name_of;
use crate::gate_live_build_error::{
    GateLiveBuildError,
    GateLiveBuildIoStep,
};
use crate::gate_live_build_types::{
    GATE_LIVE_BUILD_CONTEXT_PREFIX,
    GATE_LIVE_BUILD_VENDOR_MANIFEST,
};
use crate::image_retention_scratch::{
    NativeContext,
    create_native_context_in,
};
use crate::source_snapshot_layered::write_dependency_stubs_with_program;
use crate::source_snapshot_test_tree::copy_source_snapshot;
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
    input: &GateLiveBuildContextInput<'_>,
) -> Result<NativeContext, GateLiveBuildError> {
    let context: NativeContext = match create_native_context_in(
        GATE_LIVE_BUILD_CONTEXT_PREFIX,
        input.context_parent,
    ) {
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
    let crates: Vec<String> = wrapper_crates();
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
    });
    let containerfile_path = context.path().join("Containerfile");
    if let Err(error) = std::fs::write(containerfile_path.as_path(), containerfile_text.as_bytes()) {
        return Err(GateLiveBuildError::io(
            GateLiveBuildIoStep::WriteContainerfile,
            error.to_string(),
        ));
    }
    return Ok(context);
}
