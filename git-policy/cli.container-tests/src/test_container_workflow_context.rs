//! What:
//!  Filling the gate's disposable build context with the wrapper snapshot,
//!  dependency stand-ins,
//!  vendored sources and generated Containerfile.
//! Why:
//!  The TypeScript creates the context before the derived base is ensured but copies the snapshot after it;
//!  this module owns that later copy stage and reuses the already ported snapshot,
//!  layered-build and Containerfile helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // copySourceSnapshot -> writeDependencyStubs -> vendorLockedDependencies -> writeFile Containerfile
//! ```

/// Import ordered maps for an explicit child environment.
use std::collections::BTreeMap;
/// Import borrowed path type for the caller's directories.
use std::path::Path;

/// Import the generated Containerfile builder and image path.
use crate::container_image_containerfile::{
    IMAGE_ROOT_DIRECTORY,
    TestContainerfileInput,
    test_containerfile,
};
/// Import the repository settings file name lookup.
use crate::container_image_settings_file::repository_settings_file_name_of;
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
/// Import the gate build constants and identifier record.
use crate::gate_live_build_types::GATE_LIVE_BUILD_VENDOR_MANIFEST;
/// Import the snapshot copy and layered stand-in writers.
use crate::source_snapshot_layered::write_dependency_stubs_with_program_and_environment;
/// Import the copier of the wrapper tree and the three root files the gate tests read.
///
/// What:
///     `copy_source_snapshot` copies the wrapper tree and the repository root files the gate tests read;
///     its sibling a plain directory copy would miss the root entries resolved with `../../../`.
/// Why:
///     the disposable build context holds a snapshot the gate's tests can build from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copySourceSnapshot } from './source-snapshot-test-tree.ts';
/// ```
use crate::source_snapshot_test_tree::copy_source_snapshot;
/// Import the dependency vendoring helper and its option record.
use crate::source_snapshot_vendor::{
    VendorOptions,
    vendor_locked_dependencies_with_program_and_environment,
};
/// Import the workflow refusal type.
use crate::test_container_workflow_error::TestContainerWorkflowError;
/// Import the parallel compile job count helper.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    parallel_jobs,
};

/// What:
///  The caller paths,
///  base ID,
///  limits and Cargo program for one context fill.
/// Why:
///  Every input of the three copy stages and Containerfile write stays in one typed record instead of loose arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContextFill = { repositoryRoot; packageRoot; workingDirectory; cargoProgram; baseImageId; limits };
/// ```
pub struct TestContainerWorkflowContextInput<'a> {
    /// Repository root holding `clippy.toml`,
    /// the settings file and planning data.
    pub repository_root: &'a Path,
    /// Package directory holding the wrapper and linked path crates.
    pub package_root: &'a Path,
    /// Working directory the root-relative snapshot entries resolve against.
    pub working_directory: &'a Path,
    /// Cargo program word or absolute inert stand-in path.
    pub cargo_program: &'a Path,
    /// Content-addressed base image ID written into the Containerfile.
    pub base_image_id: &'a str,
    /// Suite container limits whose CPUs set the compile jobs.
    pub container_limits: &'a ContainerLimits,
}

/// Fill one already-created build context with everything the image needs.
///
/// What:
///  copies the source snapshot,
///  writes dependency stand-ins,
///  vendors locked dependencies,
///  reads the repository settings file name,
///  and writes the generated `Containerfile`.
/// Why:
///  The image build reads only this context,
///  and a failure leaves the context guard to remove the partial tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fillContext(context, input) {
///   await copySourceSnapshot({ context });
///   await writeDependencyStubs({ treeRoot: context, crates });
///   await vendorLockedDependencies({ context, vendorName, configName });
///   await writeFile(join(context, 'Containerfile'), testContainerfile({ base, jobs, settingsFile }));
/// }
/// ```
pub fn fill_test_container_workflow_context(
    context: &Path,
    input: &TestContainerWorkflowContextInput<'_>,
) -> Result<(), TestContainerWorkflowError> {
    return fill_test_container_workflow_context_in_environment(context, input, None);
}

/// Fill one build context with Cargo calls bound to a caller's environment.
///
/// What:
///  copies the source snapshot,
///  writes dependency stand-ins and vendors locked dependencies through the given child environment,
///  then writes the generated Containerfile.
/// Why:
///  the workflow calls this with its local closed PATH so no Cargo query reaches the calling process's tools.
///
pub fn fill_test_container_workflow_context_in_environment(
    context: &Path,
    input: &TestContainerWorkflowContextInput<'_>,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), TestContainerWorkflowError> {
    copy_source_snapshot(
        input.package_root,
        input.repository_root,
        input.working_directory,
        context,
    )?;
    let crates: Vec<String> = wrapper_crates_of(input.package_root);
    write_dependency_stubs_with_program_and_environment(
        context,
        crates.as_slice(),
        input.working_directory,
        input.cargo_program,
        environment,
    )?;
    let vendor_options = VendorOptions {
        manifest: GATE_LIVE_BUILD_VENDOR_MANIFEST.to_string(),
        vendor_name: format!("{IMAGE_ROOT_DIRECTORY}/vendor"),
        config_name: format!("{IMAGE_ROOT_DIRECTORY}/.cargo"),
    };
    vendor_locked_dependencies_with_program_and_environment(
        context,
        &vendor_options,
        input.working_directory,
        input.cargo_program,
        environment,
    )?;
    let settings_file: String = match repository_settings_file_name_of(input.repository_root) {
        Ok(name) => name,
        Err(error) => {
            return Err(TestContainerWorkflowError::Io {
                message: error.to_string(),
            });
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
    let containerfile_path = context.join("Containerfile");
    if let Err(error) = std::fs::write(containerfile_path.as_path(), containerfile_text.as_bytes())
    {
        return Err(TestContainerWorkflowError::Io {
            message: error.to_string(),
        });
    }
    return Ok(());
}
