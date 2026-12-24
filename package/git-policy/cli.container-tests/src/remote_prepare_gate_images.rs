//! What:
//!  Building the rented gate's test image and its public image helpers.
//! Why:
//!  The gate fills a build context,
//!  builds the test image under the gate's build limits,
//!  and inspects its content-addressed ID.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-images.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateBoundsForThisRun(), pullTheBase(), ensureTheBase({ pulled }), writeTheBuildContext(...), buildTheTestImage(...), containerBoundsOf(...)
//! ```

/// What:
/// imports PulledCachyos,
/// TestBase,
/// ensure_the_base,
/// ensure_the_base_with,
/// ensure_test_base.
/// Why:
/// the module keeps each helper it reads named at its boundary.
/// What:
/// re-exports the derived base record from its module.
/// Why:
/// callers read the base stage API through this module.
pub use crate::remote_prepare_gate_images_base::TestBase;
/// What:
/// imports GateSyscallProfile,
/// container_bounds_for_this_process,
/// container_bounds_of,
/// gate.
/// Why:
/// the module keeps each helper it reads named at its boundary.
pub use crate::remote_prepare_gate_images_bounds::{
    GateSyscallProfile,
    container_bounds_for_this_process,
    container_bounds_of,
    gate_bounds_for_this_run,
};
/// What:
/// imports copy_source_snapshot_from,
/// write_the_build_context,
/// write_the_build_context_from.
/// Why:
/// the module keeps each helper it reads named at its boundary.
pub use crate::remote_prepare_gate_images_context::{
    copy_source_snapshot_from,
    write_the_build_context,
    write_the_build_context_from,
};
/// What:
/// re-exports derived base helpers from their module.
/// Why:
/// callers read the base stage API through this module.
pub use crate::remote_prepare_gate_images_derived::{
    ensure_test_base_with,
    ensure_the_base,
    ensure_the_base_with,
};
/// What:
/// re-exports pull helpers from their module.
/// Why:
/// callers read the image API through this module.
pub use crate::remote_prepare_gate_images_pull::{
    PulledCachyos,
    local_image_ids,
    pull_the_base,
    pull_the_base_with,
};

/// What:
/// imports PODMAN_BUILD_TEMP_DIRECTORY,
/// repository_root.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_base_image_constants::{
    PODMAN_BUILD_TEMP_DIRECTORY,
    repository_root,
};
/// What:
/// imports crate::container_image_settings_file::repository_settings_file_name_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_settings_file::repository_settings_file_name_of;
/// What:
/// imports crate::fuzz_options_paths::path_text.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports GateCommandOutcome,
/// GateCommandRequest,
/// GateCommandRunner,
/// PlainGateCommands.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
    PlainGateCommands,
};
/// What:
/// imports crate::remote_prepare_gate_images_bounds::GateLimits.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_images_bounds::GateLimits;
/// What:
///     `TEST_IMAGE_BUILD_LOG` is the name of the file a failed test image build keeps.
/// Why:
///     The call that copies logs off the machine looks for the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TEST_IMAGE_BUILD_LOG } from './remote_prepare_gate_images_failed_build.ts';
/// ```
use crate::remote_prepare_gate_images_failed_build::TEST_IMAGE_BUILD_LOG;
/// What:
///     `failed_build_message` words a build that did not succeed and keeps everything it printed.
/// Why:
///     A failed test image build is answered with that message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failedBuildMessage } from './remote_prepare_gate_images_failed_build.ts';
/// ```
use crate::remote_prepare_gate_images_failed_build::failed_build_message;
/// What:
/// imports RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
/// step_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_step::{
    RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
    step_of,
};
/// What:
/// imports crate::remote_prepare_verification_command::run_verification_command_or_throw.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_command::run_verification_command_or_throw;
/// What:
/// imports crate::remote_prepare_verification_error::NativeVerificationError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_error::NativeVerificationError;
/// What:
///     `RENTED_MACHINE_ROOT` is the folder on a rented machine where the gate's own logs stand.
/// Why:
///     A failed image build keeps everything it printed in this folder,
///     from which the call that rented the machine copies it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RENTED_MACHINE_ROOT } from './remote_verdict_script_constants.ts';
/// ```
use crate::remote_verdict_script_constants::RENTED_MACHINE_ROOT;
/// What:
/// imports crate::rented_options_javascript_text::trim_javascript_whitespace.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// What:
/// imports build_limit_arguments,
/// parallel_jobs.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    build_limit_arguments,
    parallel_jobs,
};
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
///  `BuiltImage` is either the built image's ID or a failed build.
/// Why:
///  The gate stops after a failed compile,
///  and every check after the build uses the ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuiltImage = { kind: 'built'; image: string } | { kind: 'failed'; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuiltImage {
    /// A build that wrote its image.
    Built {
        /// The image's content-addressed ID.
        image: String,
    },
    /// A build that ended nonzero.
    Failed {
        /// What the gate prints about it:
        /// the stage,
        /// the status,
        /// the lines around the first error and where the whole output stands.
        message: String,
    },
}

/// What:
///  `build_the_test_image_with` builds the image through an injected command runner.
/// Why:
///  Tests supply recorded podman answers while context files are written in a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildTheTestImage({ base, context, testImage }): Promise<BuiltImage>
/// ```
pub fn build_the_test_image_with(
    runner: &mut dyn GateCommandRunner,
    repository_root_path: &Path,
    base: &str,
    context: &Path,
    test_image: &str,
    log_folder: &Path,
    write_line: impl FnMut(&str),
) -> Result<BuiltImage, NativeVerificationError> {
    let bounds: GateLimits = gate_bounds_for_this_run();
    // What:     `Option<String>` holds `Some(message)` or `None`;  `mut` lets the step set it.
    // Why:      The step below answers only a status, and a failed build also has words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failure: string | undefined;
    // ```
    let mut failure: Option<String> = None;
    step_of(
        "compile",
        || {
            let settings_file: String = match repository_settings_file_name_of(repository_root_path)
            {
                Ok(name) => name,
                Err(error) => {
                    return Err(NativeVerificationError::new(error.to_string()));
                }
            };
            write_the_build_context_from(
                runner,
                repository_root_path,
                context,
                base,
                parallel_jobs(&bounds.limits),
                settings_file.as_str(),
            )?;
            let mut args: Vec<String> = vec![
                String::from("build"),
                String::from("--network=none"),
                String::from("--http-proxy=false"),
                String::from("--pull=never"),
            ];
            args.extend(build_limit_arguments(&bounds.build_limits));
            args.extend(vec![
                String::from("--tag"),
                test_image.to_owned(),
                path_text(context),
            ]);
            let additions: Vec<(String, String)> = vec![(
                String::from("TMPDIR"),
                String::from(PODMAN_BUILD_TEMP_DIRECTORY),
            )];
            let request: GateCommandRequest<'_> = GateCommandRequest {
                program: "podman",
                args: args.as_slice(),
                deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
                working_directory: None,
                environment_additions: additions.as_slice(),
                environment_removals: &[],
            };
            let outcome: GateCommandOutcome = runner.run_gate(&request);
            let status: i32 =
                if outcome.timed_out || outcome.problem.is_some() || outcome.status == -1 {
                    1
                } else {
                    outcome.status
                };
            if status != 0 {
                // `Some(...)` puts the message into the holder declared before the step.
                failure = Some(failed_build_message(
                    "compile",
                    &outcome,
                    request.deadline_milliseconds,
                    log_folder,
                    TEST_IMAGE_BUILD_LOG,
                ));
            }
            return Ok(status);
        },
        write_line,
    )?;
    // The stage's line is printed; a failed build ends here with what it says.
    if let Some(message) = failure {
        return Ok(BuiltImage::Failed {
            message,
        });
    }
    let inspect_args: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        test_image.to_owned(),
        String::from("--format"),
        String::from("{{.Id}}"),
    ];
    let inspect_request: GateCommandRequest<'_> = GateCommandRequest {
        program: "podman",
        args: inspect_args.as_slice(),
        deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    };
    let inspected = run_verification_command_or_throw(runner, &inspect_request)?;
    let image: String = trim_javascript_whitespace(inspected.stdout.as_str()).to_owned();
    if image.is_empty() {
        return Err(NativeVerificationError::new(format!(
            "the build of {test_image} finished but the machine holds no such image"
        )));
    }
    return Ok(BuiltImage::Built {
        image,
    });
}

/// What:
///  `build_the_test_image` builds the image with the production plain command runner.
/// Why:
///  A rented gate's build step calls this entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildTheTestImage({ base, context, testImage });
/// ```
pub fn build_the_test_image(
    base: &str,
    context: &Path,
    test_image: &str,
) -> Result<BuiltImage, NativeVerificationError> {
    let mut runner: PlainGateCommands = PlainGateCommands::new();
    let root: PathBuf = repository_root();
    return build_the_test_image_with(
        &mut runner,
        root.as_path(),
        base,
        context,
        test_image,
        Path::new(RENTED_MACHINE_ROOT),
        |line: &str| {
            println!("{line}");
        },
    );
}
