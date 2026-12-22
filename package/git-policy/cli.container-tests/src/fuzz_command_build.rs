//! What:
//!  Copy the inputs,
//!  build the build image,
//!  prove the controls and compile the instrumented binaries into one context.
//! Why:
//!  The fuzz build context holds only package inputs and copied tools,
//!  and every container starts with the same mounted read-only compiler.
//!  Captured from `package/git-policy/cli.fuzz/bin/fuzz-build.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await buildInstrumentedTargets({ source, context, evidence, compiler, base });
//! ```

/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import container file generation and the vendored configuration rewrite.
use crate::fuzz_command_containerfile::{
    build_image_containerfile_text,
    refuse_containerfile,
    vendored_config,
};
/// Import control proof and target compilation.
use crate::fuzz_command_compile::{
    compile_targets,
    prove_generator_controls,
};
/// Import the campaign's rendered container bounds.
use crate::fuzz_command_bounds::FuzzCommandBounds;
/// Import the resolved base image record.
use crate::fuzz_command_base_image::FuzzBaseImage;
/// Import the nextest snapshot integration point.
use crate::fuzz_command_nextest::NextestSnapshot;
/// Import command execution and capture controls.
use crate::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    run_command,
};
/// Import the environment reader for PATH discovery.
use crate::fuzz_command_environment::environment_value;
/// Import existing fuzz input copying and PATH executable discovery.
use crate::fuzz_options_inputs::{
    copy_inputs,
    executable,
};
/// Import the combined wrapper and verification snapshot entry list.
/// What:
///  `fuzz_snapshot_entries` lists wrapper crates and verification reader crates for a fuzz build.
/// Why:
///  The build context compiles the fuzz sidecar's verification dependencies as well as the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fuzzSnapshotEntries } from './fuzz-verification-inputs.ts';
/// ```
use crate::fuzz_verification_inputs::fuzz_snapshot_entries;
/// Import the pair of fuzz image names.
use crate::fuzz_options_images::FuzzImages;
/// Import filesystem calls for context files and the copied helper.
use std::fs;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Map a plain filesystem failure to the TypeScript `Error` class and sentence.
/// Why:
///  Node's uncaught filesystem errors carry class name `Error`,
///  while verification refusals carry `NativeVerificationError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
fn plain_io_error(error: std::io::Error) -> FuzzCommandError {
    return FuzzCommandError::Named {
        name: String::from("Error"),
        message: error.to_string(),
    };
}

/// What:
///  Write the build Containerfile,
///  check it and start the offline build image build.
/// Why:
///  The build image receives the repository-shaped snapshot and the resolver's base argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildImageFrom({ context, base }): Promise<void> { ... }
/// ```
pub fn build_image_from(
    runtime: &mut FuzzCommandRuntime<'_>,
    context: &Path,
    base: &FuzzBaseImage,
    images: &FuzzImages,
    bounds: &FuzzCommandBounds,
) -> Result<(), FuzzCommandError> {
    let text: String = build_image_containerfile_text();
    refuse_containerfile("Containerfile", text.as_str())?;
    let containerfile_path: PathBuf = context.join("Containerfile");
    fs::write(&containerfile_path, text.as_bytes()).map_err(plain_io_error)?;
    let mut arguments: Vec<String> = vec![
        String::from("build"),
        String::from("--network=none"),
        String::from("--http-proxy=false"),
        String::from("--pull=never"),
    ];
    arguments.extend(base.build_arguments.clone());
    arguments.extend(bounds.build_command_limits.clone());
    arguments.extend([
        String::from("--tag"),
        images.build_image.clone(),
        context.to_string_lossy().into_owned(),
    ]);
    let _built = run_command(
        runtime,
        "podman",
        arguments.as_slice(),
        CaptureMode::Forward,
        false,
        NO_DEADLINE,
    )?;
    return Ok(());
}

/// What:
///  Run `cargo vendor`,
///  rewrite its configuration and copy the build inputs.
/// Why:
///  The build image has no network and must resolve only the vendored Cargo sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyInputs({ source, context });
/// await mkdir(join(context, '.cargo'), { recursive: true });
/// await writeFile(join(context, '.cargo/config.toml'), await vendoredConfig(context));
/// await copyFile(await executable('cargo-fuzz'), join(context, 'cargo-fuzz'));
/// ```
fn prepare_context(
    runtime: &mut FuzzCommandRuntime<'_>,
    source: &Path,
    context: &Path,
) -> Result<(), FuzzCommandError> {
    let package_root: PathBuf = match source.parent().and_then(Path::parent) {
        Some(found) => found.to_path_buf(),
        None => {
            return Err(FuzzCommandError::native(format!(
                "The fuzz package folder {} has no package parent.",
                source.to_string_lossy()
            )));
        }
    };
    let entries = fuzz_snapshot_entries(package_root.as_path(), context);
    copy_inputs(source, context, entries.as_slice())?;
    let cargo_folder: PathBuf = context.join(".cargo");
    fs::create_dir_all(&cargo_folder).map_err(plain_io_error)?;
    let vendor_path: PathBuf = context.join("vendor");
    let vendor_text: String = vendor_path.to_string_lossy().into_owned();
    let arguments: Vec<String> = vec![
        String::from("vendor"),
        String::from("--locked"),
        String::from("--offline"),
        String::from("--versioned-dirs"),
        vendor_text,
    ];
    let vendor = run_command(
        runtime,
        "cargo",
        arguments.as_slice(),
        CaptureMode::Capture,
        false,
        NO_DEADLINE,
    )?;
    let config: String = vendored_config(context, vendor.stdout.as_str())?;
    fs::write(cargo_folder.join("config.toml"), config.as_bytes()).map_err(plain_io_error)?;
    let path_value: Option<&str> = environment_value(runtime.environment, "PATH");
    let helper_path: PathBuf = executable(
        "cargo-fuzz",
        path_value,
        runtime.working_directory,
    )?;
    fs::copy(&helper_path, context.join("cargo-fuzz")).map_err(plain_io_error)?;
    return Ok(());
}

/// What:
///  Build the instrumented targets and copy them into `<context>/bin`.
/// Why:
///  Copying the inputs,
///  proving the controls and compiling inside the bounded containers is one campaign step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildInstrumentedTargets({ source, context, evidence, compiler, base }): Promise<void> { ... }
/// ```
pub fn build_instrumented_targets(
    runtime: &mut FuzzCommandRuntime<'_>,
    source: &Path,
    context: &Path,
    evidence: &Path,
    compiler: &str,
    base: &FuzzBaseImage,
    images: &FuzzImages,
    bounds: &FuzzCommandBounds,
    snapshot: &dyn NextestSnapshot,
) -> Result<(), FuzzCommandError> {
    prepare_context(runtime, source, context)?;
    snapshot.copy_nextest(runtime, context)?;
    build_image_from(runtime, context, base, images, bounds)?;
    prove_generator_controls(runtime, compiler, bounds, images)?;
    compile_targets(runtime, context, evidence, compiler, bounds, images)?;
    return Ok(());
}
