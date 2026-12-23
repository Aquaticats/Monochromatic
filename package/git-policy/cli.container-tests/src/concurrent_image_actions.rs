//! What:
//!  The three actions of the concurrent end-to-end image runner:
//!  build the derived base,
//!  build the native suite image and run the suite.
//! Why:
//!  This is the tested Rust equivalent of `package/git-policy/cli/bin/e2e-native-container.ts`,
//!  reusing the derived base image handles,
//!  the end-to-end snapshot and vendor modules,
//!  the shared container limits and the shared program supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // buildBase / buildImage / runSuite in bin/e2e-native-container.ts
//! ```

/// Import borrowed and owned path types.
///
/// What:
///     `Path` borrows one filesystem path and `PathBuf` owns one;
///     its sibling `OsString` does not distinguish directory separators.
/// Why:
///     path resolution and build-context joins produce owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import shared container limits,
/// DiskWeightOptions and argument builders.
///
/// What:
///     `ContainerLimits`,
///     `DiskWeightOptions`,
///     `parallel_jobs`,
///     `build_limit_arguments` and `run_limit_arguments` are the shared engine's limit helpers;
///     their siblings local builders would duplicate the captured Podman spellings.
/// Why:
///     builds and runs use the same memory,
///     CPU and disk-weight arguments as the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildLimitArguments, parallelJobs, runLimitArguments } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight_types::DiskWeightOptions;
/// Import the shared container limits and their flag builders.
///
/// What:
///     `ContainerLimits` is the parsed bounds record,
///     `build_limit_arguments` writes the build-time memory and CPU flags,
///     `parallel_jobs` derives the job count,
///     and `run_limit_arguments` writes the started-container flags;
///     their sibling `DiskWeightOptions` is not named here.
/// Why:
///     the base,
///     image and run actions hand these helpers the same bounds the other runners use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildLimitArguments, parallelJobs, runLimitArguments } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
    parallel_jobs,
    run_limit_arguments,
};

/// Import the parsed invocation types and parser.
///
/// What:
///     `ConcurrentImageInvocation`,
///     `ConcurrentImageActionKind` and `parse_concurrent_image_invocation` are this crate's command parser;
///     their siblings raw argument handling would repeat the option grammar.
/// Why:
///     the callable runner parses typed arguments before dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parse argv and env into action and limits
/// ```
use crate::concurrent_image_arguments::{
    ConcurrentImageActionKind,
    ConcurrentImageInvocation,
    parse_concurrent_image_invocation,
};

/// Import the runner's typed refusal.
///
/// What:
///     `ConcurrentImageError` carries the TypeScript class name and sentence;
///     its sibling `String` would lose the class name.
/// Why:
///     rejected cases compare both name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError | CargoMutantsToolingError | Error
/// ```
use crate::concurrent_image_error::ConcurrentImageError;

/// Import the injected command and vendor layer trait.
///
/// What:
///     `ConcurrentImageLayers` extends `TestBaseLayers` with dependency vendoring;
///     its sibling direct commands would leave tests without an inert seam.
/// Why:
///     production and recorded test commands use the same runner body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TestBaseLayers & { vendorLockedDependencies }
/// ```
use crate::concurrent_image_layers::ConcurrentImageLayers;

/// Import the typed request and native image text helpers.
///
/// What:
///     `ConcurrentImageRequest`,
///     `native_image_containerfile` and `native_image_reference` hold the shared action inputs;
///     their siblings duplicate environment and path reads in each action.
/// Why:
///     all three actions name the same image and read the same request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // request.environment, nativeImage, Containerfile text
/// ```
use crate::concurrent_image_request::{
    ConcurrentImageRequest,
    ConcurrentSuiteConsumer,
    native_image_containerfile,
    native_image_reference,
};

/// Import the derived test base handles.
///
/// What:
///     `ensure_end_to_end_base` and `ensure_test_base` find or build the derived bases;
///     their siblings local pull or tag logic would duplicate the captured behavior.
/// Why:
///     base and image actions reuse the existing derived base handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ensureEndToEndBase, ensureTestBase } from './native-test-base.ts';
/// ```
use crate::gate_checks_test_base::{
    ensure_end_to_end_base,
    ensure_test_base,
};

/// Import the pull helper and its pulled-source type.
///
/// What:
///     `pull_cachyos_latest` resolves and pulls the CachyOS latest tag once;
///     `PulledCachyos` is its result record;
///     their siblings separate resolve and inspect helpers would repeat both commands.
/// Why:
///     the image action serves both bases from one pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { pullCachyosLatest } from './native-test-base.ts';
/// ```
use crate::gate_checks_test_base_image::{
    PulledCachyos,
    pull_cachyos_latest,
};

/// Import the run command status checker.
///
/// What:
///     `run_command_checked` runs one request and turns a nonzero exit into the captured refusal sentence;
///     its sibling calling the layer directly would repeat that sentence rule.
/// Why:
///     image builds and suite runs share the exact failure wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runCommand({ command: 'podman', args, capture: false })
/// ```
use crate::gate_checks_test_base_layers::{
    TestBaseCommandRequest,
    run_command_checked,
};

/// Import the output sink and line helpers.
///
/// What:
///     `FuzzCommandOutput`,
///     `stdout_line` and `stderr_line` write lines to the caller's output sinks;
///     their siblings `println!` would bypass captured test streams.
/// Why:
///     printed labels and warnings reach production stdio and test buffers alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.warn(line);
/// ```
use crate::fuzz_command_output::{
    FuzzCommandOutput,
    stderr_line,
    stdout_line,
};

/// Import path spelling helpers matching Node's resolve and string spelling.
///
/// What:
///     `resolve_lexically` follows Node's `path.resolve` without filesystem lookup,
///     and `path_text` renders a path with forward slashes;
///     their siblings `Path::join` would leave relative or unnormalized forms.
/// Why:
///     the run action builds absolute read-only volume arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve('e2e'); resolve('../../caught-value/core');
/// ```
use crate::fuzz_options_paths::{
    path_text,
    resolve_lexically,
};

/// Import the snapshot copy function.
///
/// What:
///     `copy_end_to_end_snapshot` copies the wrapper path crates and files into a context;
///     its sibling `copy_wrapper_snapshot` would allow entries the end-to-end image does not need.
/// Why:
///     the image action reuses the captured end-to-end snapshot module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await copyEndToEndSnapshot({ context: context.path });
/// ```
use crate::source_snapshot_wrapper::copy_end_to_end_snapshot;

/// Prefix of the disposable native image build context.
///
/// What:
///  names the generated context folder `cli-git-e2e-native-*`.
/// Why:
///  the context is removed on drop and distinguishable in logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'cli-git-e2e-native-'
/// ```
const IMAGE_CONTEXT_PREFIX: &str = "cli-git-e2e-native-";
/// Environment variables selecting suite seed,
/// scenarios and Git versions.
///
/// What:
///  names the three values forwarded into the suite container.
/// Why:
///  the mise task forwards `--seed`,
///  `--scenario` and `--git` through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usage_seed; usage_scenario; usage_git
/// ```
pub const USAGE_SEED_VARIABLE: &str = "usage_seed";
/// What:
///  `USAGE_SCENARIO_VARIABLE` is the variable name the mise task forwards the `--scenario` value through.
/// Why:
///  the runner reads the suite scenario from this variable,
///  so the spelling lives in one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE_SCENARIO_VARIABLE = 'usage_scenario';
/// ```
pub const USAGE_SCENARIO_VARIABLE: &str = "usage_scenario";
/// What:
///  `USAGE_GIT_VARIABLE` is the variable name the mise task forwards the `--git` value through.
/// Why:
///  the runner reads the Git versions to test from this variable,
///  so the spelling lives in one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE_GIT_VARIABLE = 'usage_git';
/// ```
pub const USAGE_GIT_VARIABLE: &str = "usage_git";

/// Ensure the end-to-end base image exists and print its built or found line.
///
/// What:
///  runs `ensure_end_to_end_base` with no pre-pulled source and prints elapsed rounded seconds.
/// Why:
///  the `base` subcommand only ensures that derived image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildBase() { const base = await ensureEndToEndBase({ limits }); console.log(`${base.built ? 'built' : 'found'} ${base.tag} in ${Math.round(...)} s`); }
/// ```
fn build_base<L: ConcurrentImageLayers + ?Sized>(
    limits: &ContainerLimits,
    request: &ConcurrentImageRequest<'_>,
    layers: &L,
    output: &mut dyn FuzzCommandOutput,
) -> Result<(), ConcurrentImageError> {
    let started_milliseconds: u64 = request.clock.now_milliseconds();
    let base = {
        let mut warn = |line: &str| {
            stderr_line(output, line);
        };
        ensure_end_to_end_base(limits, None, request.locations, layers, &mut warn)?
    };
    let ended_milliseconds: u64 = request.clock.now_milliseconds();
    let elapsed_milliseconds: f64 = ended_milliseconds.saturating_sub(started_milliseconds) as f64;
    let rounded_seconds: f64 = (elapsed_milliseconds / 1_000.0).round();
    let word: &str = match base.built {
        true => "built",
        false => "found",
    };
    let line: String = format!("{word} {} in {rounded_seconds} s", base.tag);
    stdout_line(output, line.as_str());
    return Ok(());
}

/// Pull once,
/// ensure both bases,
/// fill the build context and build the native image.
///
/// What:
///  reuses the snapshot and vendor modules,
///  writes the two-stage Containerfile and runs `podman build` through the layer.
/// Why:
///  the `image` subcommand produces the suite executable image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildImage() { ... }
/// ```
fn build_image<L: ConcurrentImageLayers + ?Sized>(
    limits: &ContainerLimits,
    request: &ConcurrentImageRequest<'_>,
    layers: &L,
    output: &mut dyn FuzzCommandOutput,
) -> Result<(), ConcurrentImageError> {
    let pulled: PulledCachyos = {
        let mut warn = |line: &str| {
            stderr_line(output, line);
        };
        pull_cachyos_latest(request.locations, layers, &mut warn)?
    };
    let compile_base = {
        let mut warn = |line: &str| {
            stderr_line(output, line);
        };
        ensure_test_base(
            limits,
            Some(&pulled),
            request.locations,
            layers,
            &mut warn,
        )?
    };
    let end_to_end_base = {
        let mut warn = |line: &str| {
            stderr_line(output, line);
        };
        ensure_end_to_end_base(
            limits,
            Some(&pulled),
            request.locations,
            layers,
            &mut warn,
        )?
    };
    let context = layers.create_build_context(IMAGE_CONTEXT_PREFIX)?;
    let package_root: PathBuf = request.locations.repository_root.join("package");
    let compiled = matches!(request.consumer, ConcurrentSuiteConsumer::RustEntry { .. });
    let extra_manifest = if compiled {
        crate::concurrent_image_programs::copy_compiled_suite_sources(&package_root, context.path())?;
        Some(crate::concurrent_image_programs::SUITE_MANIFEST)
    } else {
        copy_end_to_end_snapshot(package_root.as_path(), context.path())?;
        None
    };
    layers.vendor_dependencies(context.path(), request.working_directory, extra_manifest)?;
    let jobs: u64 = parallel_jobs(limits);
    let containerfile_text: String =
        native_image_containerfile(&compile_base.id, &end_to_end_base.id, jobs, compiled);
    let containerfile_path: PathBuf = context.path().join("Containerfile");
    if let Err(error) = std::fs::write(containerfile_path.as_path(), containerfile_text) {
        return Err(ConcurrentImageError::io(error.to_string()));
    }
    let native_image: String = native_image_reference(request.environment);
    let mut arguments: Vec<String> = vec![
        String::from("build"),
        String::from("--network=none"),
        String::from("--http-proxy=false"),
        String::from("--pull=never"),
    ];
    arguments.extend(build_limit_arguments(limits));
    arguments.push(String::from("--tag"));
    arguments.push(native_image.clone());
    arguments.push(path_text(context.path()));
    let command = TestBaseCommandRequest {
        program: String::from("podman"),
        args: arguments,
        capture: false,
        environment: None,
        deadline_milliseconds: None,
    };
    let _built = run_command_checked(layers, &command, false)?;
    stdout_line(output, format!("built {native_image}").as_str());
    return Ok(());
}

/// Start the suite container in the native image.
///
/// What:
///  builds the captured read-only volume arguments,
///  container limits and environment values and appends the selected consumer command.
/// Why:
///  the `run` subcommand replays the suite through the native wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runSuite() { ... }
/// ```
fn run_suite<L: ConcurrentImageLayers + ?Sized>(
    limits: &ContainerLimits,
    request: &ConcurrentImageRequest<'_>,
    layers: &L,
    _output: &mut dyn FuzzCommandOutput,
) -> Result<(), ConcurrentImageError> {
    let mut disk_options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(request.environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let mut arguments: Vec<String> = vec![String::from("run")];
    // All three seed runs in the self-contained image passed with the shared process limit.
    // The captured TypeScript command still describes the original invocation.
    let compiled = matches!(request.consumer, ConcurrentSuiteConsumer::RustEntry { .. });
    arguments.extend(run_limit_arguments(limits, compiled, &mut disk_options));
    arguments.extend([
        String::from("--rm"),
        String::from("--network=none"),
        String::from("--env"),
        String::from("E2E_WRAPPER=native"),
    ]);
    let seed: String = request
        .environment
        .get(USAGE_SEED_VARIABLE)
        .cloned()
        .unwrap_or_default();
    let scenarios: String = request
        .environment
        .get(USAGE_SCENARIO_VARIABLE)
        .cloned()
        .unwrap_or_default();
    let versions: String = request
        .environment
        .get(USAGE_GIT_VARIABLE)
        .cloned()
        .unwrap_or_default();
    arguments.extend([
        String::from("--env"),
        format!("E2E_SEED={seed}"),
        String::from("--env"),
        format!("E2E_SCENARIOS={scenarios}"),
        String::from("--env"),
        format!("E2E_GIT_VERSIONS={versions}"),
    ]);
    match request.consumer {
        ConcurrentSuiteConsumer::TypeScriptEntry => {
            let e2e = resolve_lexically(request.working_directory, Path::new("e2e"));
            let caught = resolve_lexically(request.working_directory, Path::new("../../caught-value/core"));
            arguments.extend([
                String::from("--volume"),
                format!("{}:/fixture/e2e:ro,z", path_text(&e2e)),
                String::from("--volume"),
                format!("{}:/fixture/caught-value:ro,z", path_text(&caught)),
            ]);
        }
        ConcurrentSuiteConsumer::RustEntry { .. } => {
            // Killing a service can orphan Git processes. Podman's init reaps them throughout the run.
            arguments.push(String::from("--init"));
        }
    }
    arguments.push(native_image_reference(request.environment));
    arguments.extend(request.consumer.command_arguments());
    let command = TestBaseCommandRequest {
        program: String::from("podman"),
        args: arguments,
        capture: false,
        environment: None,
        deadline_milliseconds: None,
    };
    let _ran = run_command_checked(layers, &command, false)?;
    return Ok(());
}

/// Run one validated action through the injected layers.
///
/// What:
///  dispatches on the closed action kind and writes reports to `output`.
/// Why:
///  library callers that already parsed arguments can execute one action directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actions = { base: buildBase, image: buildImage, run: runSuite };
/// await actions[action]();
/// ```
pub fn run_concurrent_image<L: ConcurrentImageLayers + ?Sized>(
    invocation: &ConcurrentImageInvocation,
    request: &ConcurrentImageRequest<'_>,
    layers: &L,
    output: &mut dyn FuzzCommandOutput,
) -> Result<(), ConcurrentImageError> {
    return match invocation.action {
        ConcurrentImageActionKind::Base => build_base(&invocation.limits, request, layers, output),
        ConcurrentImageActionKind::Image => build_image(&invocation.limits, request, layers, output),
        ConcurrentImageActionKind::Run => run_suite(&invocation.limits, request, layers, output),
    };
}

/// Parse raw arguments and environment and run the selected action.
///
/// What:
///  the callable entry point the CLI binary starts with.
/// Why:
///  tests and a future Rust command can call one typed function without process globals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseInvocation(process.argv.slice(2), process.env);
/// await action();
/// ```
pub fn run_concurrent_image_from_arguments<L: ConcurrentImageLayers + ?Sized>(
    arguments: &[String],
    request: &ConcurrentImageRequest<'_>,
    layers: &L,
    output: &mut dyn FuzzCommandOutput,
) -> Result<(), ConcurrentImageError> {
    let invocation: ConcurrentImageInvocation =
        parse_concurrent_image_invocation(arguments, request.environment)?;
    return run_concurrent_image(&invocation, request, layers, output);
}
