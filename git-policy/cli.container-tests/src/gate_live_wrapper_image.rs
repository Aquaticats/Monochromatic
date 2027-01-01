//! What:
//!  Preparing the gate image build context and building,
//!  inspecting and cleaning up the test image over the live base layer.
//! Why:
//!  This is the image segment of `test-native-container.ts` in its recorded order,
//!  with the context guard held until the run ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using context = await createNativeContext({ prefix: 'monochromatic-git-policy-cli-test-' });
//! await copySourceSnapshot({ context: context.path });
//! await writeDependencyStubs({ treeRoot: context.path, crates: wrapperCrates });
//! await vendorLockedDependencies({ ... });
//! await writeFile(join(context.path, 'Containerfile'), testContainerfile({ ... }));
//! await runCommand({ command: 'podman', args: ['build', ...] });
//! const inspected = await runCommand({ command: 'podman', args: ['image', 'inspect', ...], capture: true });
//! await removeReplacedImage({ before: namesBeforeBuild, name: testImage });
//! ```

/// Import the container resource limits record that the build context preparation and the podman build arguments both read.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

/// Import the request record and the checked runner the live base layer uses to run podman build and inspect and to fail on a nonzero exit.
use crate::gate_checks_test_base_layers::{
    TestBaseCommandRequest,
    run_command_checked,
};
/// Import the live base layer that executes the podman commands against the real host.
use crate::gate_live_base::LiveBase;
/// Import the build-context input record and its preparer,
/// which copies the source snapshot and writes the dependency stand-ins and Containerfile.
use crate::gate_live_build_context_preparation::{
    GateLiveBuildContextInput,
    prepare_gate_live_build_context,
};
/// Import the cleanup record and bounded remover that delete the image name the fresh build replaced.
use crate::gate_live_build_image_cleanup::{
    GateLiveBuildCleanup,
    remove_replaced_image_bounded,
};
/// Import the two argument builders:
/// one spells the podman build command,
/// the other the image ID inspection.
use crate::gate_live_build_test_image::{
    podman_build_arguments,
    podman_inspect_arguments,
};
/// Import the gate run's configuration record that supplies the programs,
/// environment and working directory this segment runs with.
use crate::gate_live_wrapper_configuration::LiveWrapperConfiguration;
/// Import the gate's refusal type,
/// answered when the context preparation or the image commands fail.
use crate::gate_live_wrapper_error::GateLiveWrapperError;
/// Import the recorded image name type used for the names that existed before the build and must be kept.
use crate::gate_scope_image_retention::ImageName;
/// Import the disposable native build context handle whose guard the caller holds until the run ends.
use crate::image_retention_scratch::NativeContext;
/// Import the shared deadline of one rented gate step so the build and inspect commands are bounded like the other steps.
use crate::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
/// Import the JavaScript-compatible trimmer so the inspected image ID loses the whitespace `podman image inspect` prints.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// Prepare the disposable build context and its repository snapshot for the test image.
pub fn prepare_gate_image_context(
    configuration: &LiveWrapperConfiguration,
    base_image_id: &str,
    container_limits: &ContainerLimits,
) -> Result<NativeContext, GateLiveWrapperError> {
    let package_root = configuration.locations.repository_root.join("package");
    let context_base: std::path::PathBuf = configuration.context_base();
    let input = GateLiveBuildContextInput {
        repository_root: configuration.locations.repository_root.as_path(),
        package_root: package_root.as_path(),
        working_directory: configuration.working_directory.as_path(),
        context_parent: context_base.as_path(),
        base_image_id,
        container_limits,
        cargo_program: configuration.cargo_program.as_path(),
    };
    return match prepare_gate_live_build_context(&input) {
        Ok(context) => Ok(context),
        Err(error) => Err(GateLiveWrapperError::Build(error)),
    };
}

/// Build the test image,
/// inspect its ID and remove the image it replaced.
pub fn build_and_inspect_gate_image(
    configuration: &LiveWrapperConfiguration,
    base_layers: &LiveBase,
    context: &NativeContext,
    build_limits: &ContainerLimits,
    test_image: &str,
    names_before: &[ImageName],
    print_out: &mut dyn FnMut(&str),
) -> Result<String, GateLiveWrapperError> {
    let build_arguments: Vec<String> =
        podman_build_arguments(test_image, build_limits, context.path());
    let build_request = TestBaseCommandRequest {
        program: configuration.podman_program.clone(),
        args: build_arguments,
        capture: false,
        environment: Some(configuration.environment.clone()),
        deadline_milliseconds: Some(RENTED_GATE_STEP_DEADLINE_MILLISECONDS),
    };
    let _built = run_command_checked(base_layers, &build_request, false)?;
    let inspect_arguments: Vec<String> = podman_inspect_arguments(test_image);
    let inspect_request = TestBaseCommandRequest {
        program: configuration.podman_program.clone(),
        args: inspect_arguments,
        capture: true,
        environment: Some(configuration.environment.clone()),
        deadline_milliseconds: Some(RENTED_GATE_STEP_DEADLINE_MILLISECONDS),
    };
    let inspected = run_command_checked(base_layers, &inspect_request, false)?;
    let image: String = trim_javascript_whitespace(inspected.stdout.as_str()).to_owned();
    let cleanup = GateLiveBuildCleanup {
        podman_program: configuration.podman_program.as_str(),
        environment: Some(&configuration.environment),
        command_deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        before: names_before,
        name: test_image,
    };
    let mut printed_lines: Vec<String> = Vec::new();
    remove_replaced_image_bounded(&cleanup, &mut printed_lines)?;
    for line in printed_lines.as_slice() {
        print_out(line.as_str());
    }
    return Ok(image);
}
