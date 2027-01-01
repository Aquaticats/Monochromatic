//! What:
//!  Building the derived gate base image and reporting its stage.
//! Why:
//!  The derived base is tagged by its inputs,
//!  built only when absent,
//!  and reused on the next call.
//!  Captured from `native-rented-gate-images.ts` and `native-test-base.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ensureTheBase({ pulled })
//! ```

/// What:
/// imports the base tag reader.
/// Why:
/// the derived tag hashes the pulled ID,
/// Containerfile and build arguments.
use crate::container_image_base_image::{
    TestBaseTagInput,
    test_base_tag,
};
/// What:
/// imports base image constants.
/// Why:
/// build arguments,
/// repository name,
/// temp directory and lock path come from here.
use crate::container_image_base_image_constants::{
    BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT,
    BROWSERSLIST_DATA_LOCK_ARGUMENT,
    GATE_REPOSITORY,
    PODMAN_BUILD_TEMP_DIRECTORY,
    RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME,
};
/// What:
/// imports path spelling.
/// Why:
/// paths passed to podman and file reads are rendered as text.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports the shared pacman mirror-retry wrapper path,
/// arguments and mount builder.
/// Why:
/// the derived base build asks that owner's program for the wrapper file it mounts.
use crate::pacman_mirror_retry_wrapper_mount::{
    WRAPPER_PROGRAM_NAME,
    add_shared_wrapper_mount,
    wrapper_program_arguments,
    wrapper_program_path,
};
/// What:
/// imports the bounded command seam.
/// Why:
/// base builds and inspections run through the shared gate command runner.
use crate::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
};
/// What:
/// imports the locked toolchain reader and TestBase.
/// Why:
/// the base records the derived tag and the lock names its compiler.
use crate::remote_prepare_gate_images_base::{
    TestBase,
    locked_rust_toolchain,
};
/// What:
/// imports the gate container limits.
/// Why:
/// the derived base build carries the gate's measured build limits.
use crate::remote_prepare_gate_images_bounds::{
    GateLimits,
    gate_bounds_for_this_run,
};
/// What:
///     `BASE_IMAGE_BUILD_LOG` is the name of the file a failed base image build keeps.
/// Why:
///     The call that copies logs off the machine looks for the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BASE_IMAGE_BUILD_LOG } from './remote_prepare_gate_images_failed_build.ts';
/// ```
use crate::remote_prepare_gate_images_failed_build::BASE_IMAGE_BUILD_LOG;
/// What:
///     `failed_build_message` words a build that did not succeed and keeps everything it printed.
/// Why:
///     The base image build refuses with that message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failedBuildMessage } from './remote_prepare_gate_images_failed_build.ts';
/// ```
use crate::remote_prepare_gate_images_failed_build::failed_build_message;
/// What:
/// imports the pulled base record and local image inspection.
/// Why:
/// the derived base starts from the pulled pair and checks local tags.
use crate::remote_prepare_gate_images_pull::{
    PulledCachyos,
    local_image_ids,
};
/// What:
/// imports the gate step helpers.
/// Why:
/// the base image stage prints its report line under the stage deadline.
use crate::remote_prepare_gate_step::{
    RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
    step_of,
};
/// What:
/// imports the verification refusal type.
/// Why:
/// base build and lock refusals are NativeVerificationError.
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
/// imports container limit types and build arguments.
/// Why:
/// the derived base build size follows the gate limits.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
};
/// What:
/// imports path types.
/// Why:
/// repository root,
/// lock and Containerfile paths are filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `build_derived_image` builds one derived base with the package manager's network.
/// Why:
///  The tag names every input,
///  and the Containerfile copies nothing so the context is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildDerivedImage({ tag, containerfilePath, cachyosImage, limits, buildArguments }): Promise<void>
/// ```
fn build_derived_image(
    runner: &mut dyn GateCommandRunner,
    tag: &str,
    containerfile_path: &str,
    cachyos_image: &str,
    limits: &ContainerLimits,
    build_arguments: &[String],
    repository_root: &Path,
    scratch_base: &Path,
    log_folder: &Path,
) -> Result<(), NativeVerificationError> {
    if let Err(error) = std::fs::create_dir_all(scratch_base) {
        return Err(NativeVerificationError::new(error.to_string()));
    }
    let context = match tempfile::Builder::new()
        .prefix("base-context-")
        .tempdir_in(scratch_base)
    {
        Ok(directory) => directory,
        Err(error) => {
            return Err(NativeVerificationError::new(error.to_string()));
        }
    };
    // What: `wrapper_program` is the shared owner bin that writes the mirror-retry wrapper.
    // Why:  the build mounts that file over `/usr/local/bin/pacman` without this crate copying its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperProgram = wrapperProgramPath(repositoryRoot);
    // ```
    let wrapper_program: PathBuf = wrapper_program_path(repository_root);
    // What: `wrapper_arguments` is the complete argument array of the owner's writer run.
    // Why:  the writer places its wrapper file in the disposable build context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperArguments = wrapperProgramArguments(wrapperProgram, context.path);
    // ```
    let wrapper_arguments: Vec<String> =
        wrapper_program_arguments(wrapper_program.as_path(), context.path());
    // What: `wrapper_request` asks the owner's writer program for the two names of the wrapper.
    // Why:  the context and the owner's names decide the mount word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperRequest = { program: 'node', args: wrapperArguments, deadlineMilliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS, environmentAdditions: [], environmentRemovals: [] };
    // ```
    let wrapper_request: GateCommandRequest<'_> = GateCommandRequest {
        program: WRAPPER_PROGRAM_NAME,
        args: wrapper_arguments.as_slice(),
        deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    };
    // What: `wrapper_outcome` is the bounded writer run and its captured output.
    // Why:  a failed writer run refuses the base image build with its whole output kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperOutcome = runner.runGate(wrapperRequest);
    // ```
    let wrapper_outcome: GateCommandOutcome = runner.run_gate(&wrapper_request);
    if wrapper_outcome.timed_out || wrapper_outcome.problem.is_some() || wrapper_outcome.status != 0
    {
        // What:     wraps the writer failure as this gate's refusal with its kept output.
        // Why:      the build does not start without the wrapper file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(failedBuildMessage(...));
        // ```
        return Err(NativeVerificationError::new(failed_build_message(
            "base image",
            &wrapper_outcome,
            wrapper_request.deadline_milliseconds,
            log_folder,
            BASE_IMAGE_BUILD_LOG,
        )));
    }
    let mut args: Vec<String> = vec![
        String::from("build"),
        String::from("--pull=never"),
        String::from("--build-arg"),
        format!("CACHYOS_IMAGE={cachyos_image}"),
    ];
    for argument in build_arguments {
        args.push(String::from("--build-arg"));
        args.push(argument.clone());
    }
    args.extend(build_limit_arguments(limits));
    args.extend(vec![
        String::from("--tag"),
        tag.to_owned(),
        String::from("--file"),
        containerfile_path.to_owned(),
        path_text(context.path()),
    ]);
    // What: `mounted` places the shared wrapper mount before the tag pair.
    // Why:  the build runs the owner's wrapper ahead of `/usr/bin/pacman` for every package manager step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted = addSharedWrapperMount(args, wrapperOutcome.stdout, context.path);
    // ```
    let mounted: Result<(), String> =
        add_shared_wrapper_mount(&mut args, wrapper_outcome.stdout.as_str(), context.path());
    // What: `Err(message)` returns the refusal naming the malformed writer answer.
    // Why:  a build without the mount would still run pacman and fail on a bad mirror.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mounted.error) throw new NativeVerificationError(mounted.error);
    // ```
    if let Err(message) = mounted {
        return Err(NativeVerificationError::new(message));
    }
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
    if outcome.timed_out || outcome.problem.is_some() || outcome.status != 0 {
        // What:     `Err(...)` is the failure arm of `Result`;
        //           `NativeVerificationError::new` wraps the message as this gate's refusal.
        // Why:      The gate stops here and prints why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(failedBuildMessage(...));
        // ```
        return Err(NativeVerificationError::new(failed_build_message(
            "base image",
            &outcome,
            request.deadline_milliseconds,
            log_folder,
            BASE_IMAGE_BUILD_LOG,
        )));
    }
    return Ok(());
}

/// What:
///  `ensure_derived_image` reuses a matching local tag or builds and inspects the base.
/// Why:
///  An unchanged pulled image,
///  Containerfile and arguments build nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureDerivedImage({ repository, containerfilePath, source, limits, buildArguments }): Promise<TestBase>
/// ```
fn ensure_derived_image(
    runner: &mut dyn GateCommandRunner,
    repository: &str,
    containerfile_path: &str,
    source: &PulledCachyos,
    limits: &ContainerLimits,
    build_arguments: &[String],
    repository_root: &Path,
    scratch_base: &Path,
    log_folder: &Path,
) -> Result<TestBase, NativeVerificationError> {
    let containerfile_text: String = match std::fs::read_to_string(containerfile_path) {
        Ok(value) => value,
        Err(error) => return Err(NativeVerificationError::new(error.to_string())),
    };
    let arguments_text: String = build_arguments.join("\n");
    let tag: String = test_base_tag(&TestBaseTagInput {
        repository,
        cachyos_image_id: source.cachyos_image_id.as_str(),
        containerfile_text: containerfile_text.as_str(),
        build_arguments_text: arguments_text.as_str(),
    });
    let existing: Vec<String> = local_image_ids(runner, tag.as_str());
    if let Some(id) = existing.first() {
        return Ok(TestBase {
            id: id.clone(),
            tag,
            built: false,
            cachyos_image: source.cachyos_image.clone(),
            cachyos_image_id: source.cachyos_image_id.clone(),
        });
    }
    build_derived_image(
        runner,
        tag.as_str(),
        containerfile_path,
        source.cachyos_image.as_str(),
        limits,
        build_arguments,
        repository_root,
        scratch_base,
        log_folder,
    )?;
    let built_ids: Vec<String> = local_image_ids(runner, tag.as_str());
    let id: String = match built_ids.first() {
        Some(value) => value.clone(),
        None => {
            return Err(NativeVerificationError::new(format!(
                "The build of {tag} finished but the host holds no such image."
            )));
        }
    };
    return Ok(TestBase {
        id,
        tag,
        built: true,
        cachyos_image: source.cachyos_image.clone(),
        cachyos_image_id: source.cachyos_image_id.clone(),
    });
}

/// What:
///  `ensure_test_base_with` ensures the gate's base image under the gate limits.
/// Why:
///  The base tag names the lock's toolchain,
///  browserslist lock and download program as well as the Containerfile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureTestBase({ limits, source }): Promise<TestBase>
/// ```
pub fn ensure_test_base_with(
    runner: &mut dyn GateCommandRunner,
    limits: &ContainerLimits,
    source: &PulledCachyos,
    repository_root: &Path,
    log_folder: &Path,
) -> Result<TestBase, NativeVerificationError> {
    let lock_path: PathBuf = repository_root.join("browserslist-data.lock.json");
    let download_path: PathBuf = repository_root
        .join("package/git-policy/cli/native-test-base/browserslist-data-download.py");
    let lock_text: String = match std::fs::read_to_string(lock_path.as_path()) {
        Ok(value) => value,
        Err(error) => return Err(NativeVerificationError::new(error.to_string())),
    };
    let download_text: String = match std::fs::read_to_string(download_path.as_path()) {
        Ok(value) => value,
        Err(error) => return Err(NativeVerificationError::new(error.to_string())),
    };
    let toolchain: String = locked_rust_toolchain(repository_root)?;
    let build_arguments: Vec<String> = vec![
        format!("{BROWSERSLIST_DATA_LOCK_ARGUMENT}={lock_text}"),
        format!("{BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT}={download_text}"),
        format!("{RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}={toolchain}"),
    ];
    let containerfile: String = path_text(
        repository_root
            .join("package/git-policy/cli/native-test-base.Containerfile")
            .as_path(),
    );
    let scratch_base: PathBuf = repository_root.join("target/remote-prepare-gate-base-context");
    return ensure_derived_image(
        runner,
        GATE_REPOSITORY,
        containerfile.as_str(),
        source,
        limits,
        build_arguments.as_slice(),
        repository_root,
        scratch_base.as_path(),
        log_folder,
    );
}

/// What:
///  `ensure_the_base_with` runs the base step and answers the derived base ID.
/// Why:
///  The rented gate prints the base image stage line and passes the ID to the test image build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureTheBase({ pulled }): Promise<string>
/// ```
pub fn ensure_the_base_with(
    runner: &mut dyn GateCommandRunner,
    pulled: &PulledCachyos,
    repository_root: &Path,
    log_folder: &Path,
    mut write_line: impl FnMut(&str),
) -> Result<String, NativeVerificationError> {
    let bounds: GateLimits = gate_bounds_for_this_run();
    let _stage: crate::remote_prepare_gate_step::StepReport = step_of(
        "base image",
        || {
            let _ =
                ensure_test_base_with(runner, &bounds.limits, pulled, repository_root, log_folder)?;
            return Ok(0);
        },
        &mut write_line,
    )?;
    let base: TestBase =
        ensure_test_base_with(runner, &bounds.limits, pulled, repository_root, log_folder)?;
    return Ok(base.id);
}

/// What:
///  `ensure_the_base` ensures the derived base with the production runner.
/// Why:
///  A rented gate calls this after pulling the base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureTheBase({ pulled }): Promise<string>
/// ```
pub fn ensure_the_base(pulled: &PulledCachyos) -> Result<String, NativeVerificationError> {
    let mut runner = crate::remote_prepare_gate_command::PlainGateCommands::new();
    let root: PathBuf = crate::container_image_base_image_constants::repository_root();
    return ensure_the_base_with(
        &mut runner,
        pulled,
        root.as_path(),
        Path::new(RENTED_MACHINE_ROOT),
        |line: &str| {
            println!("{line}");
        },
    );
}
