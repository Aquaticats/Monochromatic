//! Assembled gate live test image build, inspection and replaced-image cleanup.
//!
//! What:
//!  Selects the image tag, reads the image store before the build,
//!  prepares the build context, runs `podman build`,
//!  inspects the built image and removes the replaced untagged image.
//! Why:
//!  This is the callable Rust equivalent of the image build path in
//!  `package/git-policy/cli/bin/test-native-container.ts`
//!  with typed caller inputs and isolated command stand-ins for tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const imageTag = gateImageTagOf(process.env);
//! // const namesBeforeBuild = await localImageNames();
//! // ... context, build, inspect, removeReplacedImage ...
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
};

use crate::base_image_command_process::{
    CommandRequest,
    PODMAN_BUILD_TEMP_DIRECTORY,
    TMPDIR_VARIABLE,
    process_environment_with,
    run_command,
};
use crate::fuzz_options_paths::path_text;
use crate::gate_live_build_context_preparation::{
    GateLiveBuildContextInput,
    prepare_gate_live_build_context,
};
use crate::gate_live_build_error::GateLiveBuildError;
use crate::gate_live_build_image_cleanup::{
    GateLiveBuildCleanup,
    remove_replaced_image_bounded,
};
use crate::gate_live_build_types::{
    GateLiveBuildInput,
    GateLiveBuildOutcome,
};
use crate::gate_manifest_image_tag::{
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_tag_of,
};
use crate::image_retention_image_names::{
    ImageName,
    PODMAN_LISTING_DEADLINE_MILLISECONDS,
    PodmanListing,
    local_image_names_with,
};
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// Build the environment additions the image store listing receives.
fn listing_environment_of(
    environment: Option<&BTreeMap<String, String>>
) -> Vec<(String, String)> {
    return match environment {
        Some(given) => given
            .iter()
            .map(|(name, value)| return (name.clone(), value.clone()))
            .collect(),
        None => Vec::new(),
    };
}

/// Build the complete environment for `podman build` with `TMPDIR` on shared memory.
fn podman_build_environment(
    environment: Option<&BTreeMap<String, String>>
) -> BTreeMap<String, String> {
    return match environment {
        Some(given) => {
            let mut built: BTreeMap<String, String> = given.clone();
            built.insert(
                TMPDIR_VARIABLE.to_owned(),
                PODMAN_BUILD_TEMP_DIRECTORY.to_owned(),
            );
            built
        }
        None => process_environment_with(TMPDIR_VARIABLE, PODMAN_BUILD_TEMP_DIRECTORY),
    };
}

/// Build the exact `podman build` argument array of the gate test image.
fn podman_build_arguments(
    test_image: &str,
    build_limits: &ContainerLimits,
    context_path: &Path,
) -> Vec<String> {
    let mut arguments: Vec<String> = vec![
        String::from("build"),
        String::from("--network=none"),
        String::from("--http-proxy=false"),
        String::from("--pull=never"),
    ];
    arguments.extend(build_limit_arguments(build_limits));
    arguments.push(String::from("--tag"));
    arguments.push(test_image.to_owned());
    arguments.push(path_text(context_path));
    return arguments;
}

/// Build the exact `podman image inspect` argument array of the gate test image.
fn podman_inspect_arguments(test_image: &str) -> Vec<String> {
    return vec![
        String::from("image"),
        String::from("inspect"),
        test_image.to_owned(),
        String::from("--format"),
        String::from("{{.Id}}"),
    ];
}

/// Run the assembled gate live build path.
///
/// What:
///  Selects the tag from the caller's tag environment,
///  lists the local store before building,
///  prepares and observes the disposable context,
///  runs `podman build`, inspects the image ID,
///  and removes the replaced image while printing its removal or kept sentence.
/// Why:
///  Every external effect is injected through typed paths and programs,
///  so tests replay exact command ordering and cleanup without real Podman or Cargo.
pub fn run_gate_live_build(
    input: &GateLiveBuildInput<'_>,
    print: &mut dyn FnMut(&str),
    observe_context: &mut dyn FnMut(&Path),
) -> Result<GateLiveBuildOutcome, GateLiveBuildError> {
    let image_tag: String = gate_image_tag_of(input.tag_environment);
    let test_image: String = format!("{NATIVE_TEST_IMAGE_REPOSITORY}:{image_tag}");
    let listing_environment: Vec<(String, String)> = listing_environment_of(input.environment);
    let before_listing: PodmanListing = PodmanListing {
        program: PathBuf::from(input.podman_program),
        environment: listing_environment.clone(),
        deadline: Duration::from_millis(PODMAN_LISTING_DEADLINE_MILLISECONDS),
    };
    let names_before_build: Vec<ImageName> = local_image_names_with(&before_listing)?;
    let context_input: GateLiveBuildContextInput<'_> = GateLiveBuildContextInput {
        repository_root: input.repository_root,
        package_root: input.package_root,
        working_directory: input.working_directory,
        context_parent: input.context_parent,
        base_image_id: input.base_image_id,
        container_limits: input.container_limits,
        cargo_program: input.cargo_program,
    };
    let context = prepare_gate_live_build_context(&context_input)?;
    observe_context(context.path());
    let build_arguments: Vec<String> =
        podman_build_arguments(test_image.as_str(), input.build_limits, context.path());
    let build_environment: BTreeMap<String, String> = podman_build_environment(input.environment);
    let build_request: CommandRequest<'_> = CommandRequest {
        program: input.podman_program,
        args: build_arguments.as_slice(),
        capture: false,
        allow_failure: false,
        environment: Some(&build_environment),
        deadline: Some(Duration::from_millis(input.command_deadline_milliseconds)),
    };
    let _built = run_command(&build_request)?;
    let inspect_arguments: Vec<String> = podman_inspect_arguments(test_image.as_str());
    let inspect_request: CommandRequest<'_> = CommandRequest {
        program: input.podman_program,
        args: inspect_arguments.as_slice(),
        capture: true,
        allow_failure: false,
        environment: input.environment,
        deadline: Some(Duration::from_millis(input.command_deadline_milliseconds)),
    };
    let inspected = run_command(&inspect_request)?;
    let image: String = trim_javascript_whitespace(inspected.stdout.as_str()).to_owned();
    let cleanup: GateLiveBuildCleanup<'_> = GateLiveBuildCleanup {
        podman_program: input.podman_program,
        listing_environment: listing_environment.as_slice(),
        command_environment: input.environment,
        command_deadline_milliseconds: input.command_deadline_milliseconds,
        before: names_before_build.as_slice(),
        name: test_image.as_str(),
    };
    let mut printed_lines: Vec<String> = Vec::new();
    remove_replaced_image_bounded(&cleanup, &mut printed_lines)?;
    for line in printed_lines.as_slice() {
        print(line.as_str());
    }
    return Ok(GateLiveBuildOutcome {
        image_tag,
        test_image,
        image,
        printed_lines,
    });
}
