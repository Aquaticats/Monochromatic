//! What:
//!  Building,
//!  inspecting and cleaning up the gate's test image from one prepared context.
//! Why:
//!  The TypeScript runs `podman build`,
//!  reads the image ID from `podman image inspect` and removes the untagged image the build replaced;
//!  these steps share the already ported bounded command runner and retention cleanup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommand(podman build ...) -> runCommand(podman image inspect ...) -> removeReplacedImage(...)
//! ```

/// Import the ordered environment map type.
use std::collections::BTreeMap;
/// Import path types for the build context.
use std::path::Path;

/// Import the bounded command runner and its request record.
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
    run_command,
};
/// Import the gate live build cleanup and image name records.
use crate::gate_live_build_error::GateLiveBuildError;
/// Import the cleanup record and the bounded image removal.
///
/// What:
///     `GateLiveBuildCleanup` is what the build step must remove when it finishes,
///     and `remove_replaced_image_bounded` removes a replaced image under a deadline;
///     their sibling an unbounded removal would hang the workflow on a busy image.
/// Why:
///     the workflow builds the gate image and removes the one it replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeReplacedImageBounded, type GateLiveBuildCleanup } from './gate-live-build-image-cleanup.ts';
/// ```
use crate::gate_live_build_image_cleanup::{
    GateLiveBuildCleanup,
    remove_replaced_image_bounded,
};
/// Import the image name record.
///
/// What:
///     `ImageName` is a validated container image name;
///     its sibling a bare `String` would accept a name Podman refuses.
/// Why:
///     the image the workflow builds is named and removed by this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ImageName } from './gate-scope-image-retention.ts';
/// ```
use crate::gate_scope_image_retention::ImageName;
/// Import the image listing deadline constant.
use crate::image_retention_image_names::PODMAN_LISTING_DEADLINE_MILLISECONDS;
/// Import the workflow refusal type.
use crate::test_container_workflow_error::TestContainerWorkflowError;
/// Import JavaScript-compatible whitespace trimming for the inspected ID.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import the shared container limit record and build bounds builder.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
};

/// What:
///  The inputs of one test image build,
///  inspect and cleanup pass.
/// Why:
///  Every program,
///  path,
///  tag,
///  limit and prior image listing stays in one borrowed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestImageBuild = { testImage; contextPath; buildLimits; beforeImages; podmanProgram; environment };
/// ```
pub struct TestContainerWorkflowImageInput<'a> {
    /// Repository-colon-tag name of the image being built.
    pub test_image: &'a str,
    /// Prepared disposable build context directory.
    pub context_path: &'a Path,
    /// Bounds the image build runs under.
    pub build_limits: &'a ContainerLimits,
    /// Image names read before the build,
    /// for replaced-image cleanup.
    pub before_images: &'a [ImageName],
    /// Podman program word or absolute inert stand-in path.
    pub podman_program: &'a str,
    /// Complete child environment for both commands.
    pub environment: &'a BTreeMap<String, String>,
}

/// What:
///  The built image ID and the cleanup line the build printed.
/// Why:
///  The manifest and checks use the exact inspected image ID,
///  and the cleanup sentence belongs in the workflow stdout order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestImageBuildOutcome = { image: string; printedLines: string[] };
/// ```
pub struct TestContainerWorkflowImageOutcome {
    /// Trimmed standard output of the image ID inspection.
    pub image: String,
    /// Lines the replaced-image cleanup printed,
    /// in order.
    pub printed_lines: Vec<String>,
}

/// Build the gate test image,
/// inspect its ID and remove the image it replaced.
///
/// What:
///  runs `podman build` with no network and the build limits,
///  inspects the image for its ID,
///  then runs the shared bounded replaced-image cleanup.
/// Why:
///  The suite and Clippy steps must start from the exact built image ID,
///  and the replaced untagged image must not accumulate on the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildTestImage(input) {
///   await runCommand({ command: 'podman', args: ['build', '--network=none', '--http-proxy=false', '--pull=never', ...buildLimitArguments(buildLimits), '--tag', testImage, contextPath] });
///   const inspected = await runCommand({ command: 'podman', args: ['image', 'inspect', testImage, '--format', '{{.Id}}'], capture: true });
///   await removeReplacedImage({ before: beforeImages, name: testImage });
///   return { image: inspected.stdout.trim(), printedLines };
/// }
/// ```
pub fn build_test_container_workflow_image(
    input: &TestContainerWorkflowImageInput<'_>
) -> Result<TestContainerWorkflowImageOutcome, TestContainerWorkflowError> {
    let mut build_arguments: Vec<String> = vec![
        String::from("build"),
        String::from("--network=none"),
        String::from("--http-proxy=false"),
        String::from("--pull=never"),
    ];
    build_arguments.extend(build_limit_arguments(input.build_limits));
    build_arguments.push(String::from("--tag"));
    build_arguments.push(input.test_image.to_string());
    build_arguments.push(input.context_path.to_string_lossy().into_owned());
    let build_request = CommandRequest {
        program: input.podman_program,
        args: build_arguments.as_slice(),
        capture: false,
        allow_failure: false,
        environment: Some(input.environment),
        deadline: None,
    };
    let _built: CommandOutcome = run_command(&build_request)?;
    let inspect_arguments: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        input.test_image.to_string(),
        String::from("--format"),
        String::from("{{.Id}}"),
    ];
    let inspect_request = CommandRequest {
        program: input.podman_program,
        args: inspect_arguments.as_slice(),
        capture: true,
        allow_failure: false,
        environment: Some(input.environment),
        deadline: None,
    };
    let inspected: CommandOutcome = run_command(&inspect_request)?;
    let image: String = trim_javascript_whitespace(inspected.stdout.as_str()).to_string();
    let cleanup = GateLiveBuildCleanup {
        podman_program: input.podman_program,
        environment: Some(input.environment),
        command_deadline_milliseconds: PODMAN_LISTING_DEADLINE_MILLISECONDS,
        before: input.before_images,
        name: input.test_image,
    };
    let mut printed_lines: Vec<String> = Vec::new();
    remove_replaced_image_bounded(&cleanup, &mut printed_lines)
        .map_err(|error: GateLiveBuildError| return TestContainerWorkflowError::from(error))?;
    return Ok(TestContainerWorkflowImageOutcome {
        image,
        printed_lines,
    });
}
