//! Assembled gate live test image build,
//! inspection and replaced-image cleanup.
//!
//! What:
//!  Selects the image tag,
//!  reads the image store before the build,
//!  prepares the build context,
//!  runs `podman build`,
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

/// Import the borrowed path type.
///
/// What:
///     `Path` is a borrowed filesystem path,
///     here the build context folder and the repository roots;
///     its sibling `PathBuf` owns a path.
/// Why:
///     `podman_build_arguments` lends the context folder rather than copying its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contextPath: string;
/// ```
use std::path::Path;
/// Import the duration type of the command deadlines.
///
/// What:
///     `Duration` is a length of time in seconds and nanoseconds,
///     not a moment on the clock;
///     its sibling `Instant` marks a moment.
/// Why:
///     the build,
///     inspect and removal requests each carry the caller's milliseconds as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = setTimeout(...);
/// ```
use std::time::Duration;

/// Import the container limit record and its build-flag builder.
///
/// What:
///     `ContainerLimits` is the parsed CPU,
///     memory,
///     process and disk bounds one container runs under,
///     and `build_limit_arguments` writes the memory and CPU flags a build takes;
///     their siblings are the started-container flags and the job count helper.
/// Why:
///     `podman_build_arguments` writes the build command's flags from the build limits through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildLimitArguments } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
};

/// Import the bounded command runner and its request record.
///
/// What:
///     `CommandRequest` is one command's program,
///     arguments,
///     capture choice,
///     environment and deadline,
///     and `run_command` runs it under that bound and answers its outcome;
///     their sibling is the image cleanup module that lists with them.
/// Why:
///     the live build runs `podman build` and `podman image inspect` through them under one ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runBoundedCommand({ program: 'podman', args, capture: true, deadline });
/// ```
use crate::base_image_command_process::{
    CommandRequest,
    run_command,
};
/// Import the path text renderer for printed lines.
///
/// What:
///     `path_text` renders a relative path with forward slashes;
///     its sibling `std::path::Path::display` uses the platform's separator.
/// Why:
///     the build progress line spells the context path the way the captured output did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.relative(root, context).split(path.sep).join('/');
/// ```
use crate::fuzz_options_paths::path_text;
/// Import the build context preparation.
///
/// What:
///     `GateLiveBuildContextInput` is the folders,
///     base image ID,
///     limits and programs one context preparation takes,
///     and `prepare_gate_live_build_context` makes the context,
///     copies the snapshot,
///     vendors and writes the Containerfile;
///     their sibling is the cleanup step that removes the replaced image.
/// Why:
///     the live build prepares its build context through them before it starts the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contextPath = await prepareGateLiveBuildContext({ ... });
/// ```
use crate::gate_live_build_context_preparation::{
    GateLiveBuildContextInput,
    prepare_gate_live_build_context,
};
/// Import the build path's refusal type.
///
/// What:
///     `GateLiveBuildError` is one refusal of the gate live image build path,
///     keeping a Podman command failure,
///     a snapshot failure and a local file failure apart;
///     its sibling `BaseImageCommandError` is the Podman refusal it wraps.
/// Why:
///     the live build answers this error so every failed step reports the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLiveBuildError } from './gate-live-build-error.ts';
/// ```
use crate::gate_live_build_error::GateLiveBuildError;
/// Import the image cleanup step and its inputs.
///
/// What:
///     `GateLiveBuildCleanup` holds everything the removal of the replaced image runs on,
///     `local_gate_live_image_names` lists the local image store,
///     and `remove_replaced_image_bounded` removes one replaced unnamed image under a deadline;
///     their sibling is the listing helper the cleanup module also exports.
/// Why:
///     the live build lists the store before it builds and removes the replaced image after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removeReplacedImageBounded({ before, after, name });
/// ```
use crate::gate_live_build_image_cleanup::{
    GateLiveBuildCleanup,
    local_gate_live_image_names,
    remove_replaced_image_bounded,
};
/// Import the live build's input and outcome records.
///
/// What:
///     `GateLiveBuildInput` is every caller input the live build reads,
///     and `GateLiveBuildOutcome` is what it observes after its commands succeed;
///     their sibling is the context preparation input.
/// Why:
///     the assembled build function takes one input and answers one outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateLiveBuildInput, GateLiveBuildOutcome } from './gate-live-build-types.ts';
/// ```
use crate::gate_live_build_types::{
    GateLiveBuildInput,
    GateLiveBuildOutcome,
};
/// Import the test image repository name and its tag chooser.
///
/// What:
///     `NATIVE_TEST_IMAGE_REPOSITORY` is the repository the gate test image is tagged in,
///     and `gate_image_tag_of` reads the tag from the environment variable or answers the default tag;
///     their siblings are the other gate image tag constants.
/// Why:
///     the live build tags the image with the repository and the tag both come from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const image = `${NATIVE_TEST_IMAGE_REPOSITORY}:${gateImageTagOf(env)}`;
/// ```
use crate::gate_manifest_image_tag::{
    GATE_IMAGE_TAG_VARIABLE,
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_tag_of,
};
/// Import the parsed image name type.
///
/// What:
///     `ImageName` is one image's ID,
///     repository and tag as Podman's listing prints it;
///     its sibling a bare name string would lose the ID the listing pairs with it.
/// Why:
///     the live build reads the store before and after as lists of `ImageName` to choose the replaced image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ImageName } from './gate-scope-image-retention.ts';
/// ```
use crate::gate_scope_image_retention::ImageName;
/// Import the JavaScript-compatible trimming for listing fields.
///
/// What:
///     `trim_javascript_whitespace` removes exactly the code points JavaScript's `String.prototype.trim` removes;
///     its sibling Rust's `str::trim` uses a slightly different set.
/// Why:
///     the inspected image ID and the printed lines trim with it so they compare as Node's did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// Build the exact `podman build` argument array of the gate test image.
pub fn podman_build_arguments(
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
pub fn podman_inspect_arguments(test_image: &str) -> Vec<String> {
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
///  runs `podman build`,
///  inspects the image ID,
///  and removes the replaced image while printing its removal or kept sentence.
/// Why:
///  Every external effect is injected through typed paths and programs,
///  so tests replay exact command ordering and cleanup without real Podman or Cargo.
pub fn run_gate_live_build(
    input: &GateLiveBuildInput<'_>,
    print: &mut dyn FnMut(&str),
    observe_context: &mut dyn FnMut(&Path),
) -> Result<GateLiveBuildOutcome, GateLiveBuildError> {
    let image_tag: String = gate_image_tag_of(
        input
            .tag_environment
            .get(GATE_IMAGE_TAG_VARIABLE)
            .map(String::as_str),
    )
    .to_owned();
    let test_image: String = format!("{NATIVE_TEST_IMAGE_REPOSITORY}:{image_tag}");
    let names_before_build: Vec<ImageName> =
        local_gate_live_image_names(input.podman_program, input.environment)?;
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
    let build_request: CommandRequest<'_> = CommandRequest {
        program: input.podman_program,
        args: build_arguments.as_slice(),
        capture: false,
        allow_failure: false,
        environment: input.environment,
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
        environment: input.environment,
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
