//! What:
//!  The top-level fuzz container campaign:
//!  parse options,
//!  check the nightly compiler,
//!  create the disposable context and evidence folders,
//!  build the instrumented targets and run the selected fuzzers.
//! Why:
//!  This is the Rust equivalent of `package/git-policy/cli.fuzz/bin/container.ts`
//!  using the existing option parser,
//!  wrapper snapshot and shared container limits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const { buildOnly, secondsPerTarget, selectedTargets } = parseOptions(process.argv.slice(2));
//! // ... buildInstrumentedTargets(...); ... fuzzTarget(...);
//! ```

/// Import the existing fuzz option parser and validated options.
use crate::fuzz_options::{
    FuzzOptions,
    parse_options,
};
/// Import the existing image selection and constants.
use crate::fuzz_options_images::{
    FuzzImages,
    images_for_tag,
};
/// Import the environment reader and value lookup.
use crate::fuzz_command_environment::{
    FuzzEnvironment,
    environment_value,
};
/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import the output sink and line helpers.
use crate::fuzz_command_output::{
    FuzzCommandOutput,
    stdout_line,
};
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import command execution.
use crate::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    run_command,
};
/// Import base image resolution and its loader trait.
use crate::fuzz_command_base_image::{
    BaseImageLoader,
    FuzzBaseImage,
    fuzz_base_image,
};
/// Import the nextest snapshot integration point.
use crate::fuzz_command_nextest::NextestSnapshot;
/// Import campaign bounds rendering.
use crate::fuzz_command_bounds::{
    FuzzCommandBounds,
    fuzz_command_bounds,
};
/// Import target compilation orchestration.
use crate::fuzz_command_build::build_instrumented_targets;
/// Import run image building.
use crate::fuzz_command_run_image::build_run_image;
/// Import one target's fuzz run and outcome.
use crate::fuzz_command_run::{
    FuzzOutcome,
    fuzz_target,
};
/// Import manifest rendering.
use crate::fuzz_command_manifest::manifest_json_text;
/// Import recursive copy for the build-only binary copy.
use crate::fuzz_options_copy_entry::copy_tree;
/// Import filesystem calls for scratch,
/// output and evidence folders.
use std::fs;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import temporary directory creation for context and evidence folders.
use tempfile::Builder;

/// What:
///  Map a plain filesystem error into a Node `Error` refusal.
/// Why:
///  Scratch and evidence creation errors are not verification refusals in the TypeScript runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
fn plain_error(error: std::io::Error) -> FuzzCommandError {
    return FuzzCommandError::Named {
        name: String::from("Error"),
        message: error.to_string(),
    };
}

/// What:
///  Create the campaign's persisted evidence directory below `target/verification`.
/// Why:
///  The evidence path stays after the run while the build context is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidence = await mkdtemp(join(outputRoot, 'campaign-'));
/// ```
fn create_evidence_directory(source: &Path) -> Result<PathBuf, FuzzCommandError> {
    let output_root: PathBuf = source.join("target/verification");
    fs::create_dir_all(&output_root).map_err(plain_error)?;
    let evidence = Builder::new()
        .prefix("campaign-")
        .tempdir_in(&output_root)
        .map_err(plain_error)?;
    return Ok(evidence.keep());
}

/// What:
///  Run one campaign from parsed options with injected environment,
///  loader,
///  snapshot copier and output sink.
/// Why:
///  Tests replay captured cases through the same code the CLI runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// main campaign flow of bin/container.ts
/// ```
pub fn run_fuzz_command(
    arguments: &[String],
    working_directory: &Path,
    environment: &FuzzEnvironment,
    loader: &dyn BaseImageLoader,
    snapshot: &dyn NextestSnapshot,
    output: &mut dyn FuzzCommandOutput,
) -> Result<(), FuzzCommandError> {
    let source: PathBuf = working_directory.to_path_buf();
    let scratch_base: PathBuf = source.join("node_modules/.monochromatic/git-policy-fuzz");
    fs::create_dir_all(&scratch_base).map_err(plain_error)?;
    let options: FuzzOptions = parse_options(arguments)?;
    let images: FuzzImages = images_for_tag(environment_value(
        environment,
        "GIT_POLICY_NATIVE_IMAGE_TAG",
    ));
    let bounds: FuzzCommandBounds = fuzz_command_bounds(environment);
    let mut runtime = FuzzCommandRuntime {
        environment,
        working_directory,
        output,
    };
    let sysroot_arguments: Vec<String> = vec![
        String::from("--print"),
        String::from("sysroot"),
    ];
    let sysroot_outcome = run_command(
        &mut runtime,
        "rustc",
        sysroot_arguments.as_slice(),
        CaptureMode::Capture,
        false,
        NO_DEADLINE,
    )?;
    let compiler: String = String::from(sysroot_outcome.stdout.trim());
    let version_arguments: Vec<String> = vec![String::from("--version")];
    let version_outcome = run_command(
        &mut runtime,
        "rustc",
        version_arguments.as_slice(),
        CaptureMode::Capture,
        false,
        NO_DEADLINE,
    )?;
    let compiler_version: String = String::from(version_outcome.stdout.trim());
    if !compiler_version.contains("nightly") {
        return Err(FuzzCommandError::native(String::from(
            "Fuzz instrumentation requires the repository-managed nightly Rust toolchain.",
        )));
    }
    let context_temp = Builder::new()
        .prefix("git-policy-cli-fuzz-")
        .tempdir_in(&scratch_base)
        .map_err(plain_error)?;
    let context: PathBuf = context_temp.path().to_path_buf();
    let base: FuzzBaseImage = fuzz_base_image(&mut runtime, "git-policy-cli-fuzz", loader)?;
    let evidence: PathBuf = create_evidence_directory(source.as_path())?;
    build_instrumented_targets(
        &mut runtime,
        source.as_path(),
        context.as_path(),
        evidence.as_path(),
        compiler.as_str(),
        &base,
        &images,
        &bounds,
        snapshot,
    )?;
    let manifest_text: String = manifest_json_text(
        base.image.as_str(),
        base.id.as_str(),
        compiler_version.as_str(),
        options.seconds_per_target,
    )?;
    fs::write(evidence.join("manifest.json"), manifest_text.as_bytes()).map_err(plain_error)?;
    if options.build_only {
        let copied = copy_tree(
            context.join("bin").as_path(),
            evidence.join("bin").as_path(),
            false,
        );
        if let Err(problem) = copied {
            return Err(FuzzCommandError::Named {
                name: String::from("Error"),
                message: problem.message(),
            });
        }
        let line: String = format!(
            "Instrumented binaries: {}",
            evidence.to_string_lossy()
        );
        stdout_line(runtime.output, line.as_str());
    } else {
        build_run_image(
            &mut runtime,
            source.as_path(),
            context.as_path(),
            &base,
            &images,
            &bounds,
        )?;
        let evidence_line: String = format!("Fuzz evidence: {}", evidence.to_string_lossy());
        stdout_line(runtime.output, evidence_line.as_str());
        let mut failed_targets: Vec<String> = Vec::<String>::new();
        for target in &options.selected_targets {
            let outcome: FuzzOutcome = fuzz_target(
                &mut runtime,
                target,
                evidence.as_path(),
                options.seconds_per_target,
                &bounds,
                &images,
            )?;
            if let Some(failure) = outcome.failure {
                failed_targets.push(failure);
            }
        }
        if !failed_targets.is_empty() {
            return Err(FuzzCommandError::native(format!(
                "{}; retained inputs and logs are in {}.",
                failed_targets.join("; "),
                evidence.to_string_lossy()
            )));
        }
    }
    drop(context_temp);
    return Ok(());
}
