//! What:
//!  Prove the generator controls,
//!  compile the instrumented targets in one container and copy every binary out.
//! Why:
//!  No fuzzing result is trusted before nextest and Clippy run inside the build image,
//!  and the compile container is force-removed after its binaries are copied or its build fails.
//!  Captured from `package/git-policy/cli.fuzz/bin/fuzz-build.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // proveGeneratorControls(compilerMount); compileTargets({ context, evidence, compilerMount });
//! ```

/// Import the campaign's rendered container bounds.
use crate::fuzz_command_bounds::FuzzCommandBounds;
/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import container creation and removal plus command execution.
use crate::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    create_container,
    remove_container,
    run_command,
};
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import the build codegen unit count and the pair of image names.
use crate::fuzz_options_images::{
    BUILD_CODEGEN_UNITS,
    FuzzImages,
};
/// Import the registered target table.
use crate::fuzz_options_targets::TARGETS;
/// Import filesystem creation for the copied binary folder and state file.
use std::fs;
/// Import borrowed path type.
use std::path::Path;

/// What:
///  Build the read-only compiler mount options shared by build containers.
/// Why:
///  Compiler files keep their host labels and a build container needs the shared Rust toolchain read-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['--security-opt', 'label=disable', '--volume', `${compiler}:/toolchain:ro`];
/// ```
pub fn compiler_mount_arguments(compiler: &str) -> Vec<String> {
    return vec![
        String::from("--security-opt"),
        String::from("label=disable"),
        String::from("--volume"),
        format!("{compiler}:/toolchain:ro"),
    ];
}

/// What:
///  Run nextest and Clippy in the build image before any target compiles.
/// Why:
///  The generator controls and lint must pass inside the image before fuzzing is trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix = ['run', '--rm', ...buildLimits, ...compilerMount, buildImage, 'cargo'];
/// await runCommand({ command: 'podman', args: [...prefix, 'nextest', 'run', '--lib', '--offline', '--locked'] });
/// await runCommand({ command: 'podman', args: [...prefix, 'clippy', '--lib', '--offline', '--locked', '--no-deps', '--', '-D', 'warnings'] });
/// ```
pub fn prove_generator_controls(
    runtime: &mut FuzzCommandRuntime<'_>,
    compiler: &str,
    bounds: &FuzzCommandBounds,
    images: &FuzzImages,
) -> Result<(), FuzzCommandError> {
    let mut base_arguments: Vec<String> = vec![String::from("run"), String::from("--rm")];
    base_arguments.extend(bounds.build_limits.clone());
    base_arguments.extend(compiler_mount_arguments(compiler));
    base_arguments.push(images.build_image.clone());
    base_arguments.push(String::from("cargo"));
    let mut nextest_arguments: Vec<String> = base_arguments.clone();
    nextest_arguments.extend([
        String::from("nextest"),
        String::from("run"),
        String::from("--lib"),
        String::from("--offline"),
        String::from("--locked"),
    ]);
    let _nextest = run_command(
        runtime,
        "podman",
        nextest_arguments.as_slice(),
        CaptureMode::Forward,
        false,
        NO_DEADLINE,
    )?;
    let mut clippy_arguments: Vec<String> = base_arguments;
    clippy_arguments.extend([
        String::from("clippy"),
        String::from("--lib"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--no-deps"),
        String::from("--"),
        String::from("-D"),
        String::from("warnings"),
    ]);
    let _clippy = run_command(
        runtime,
        "podman",
        clippy_arguments.as_slice(),
        CaptureMode::Forward,
        false,
        NO_DEADLINE,
    )?;
    return Ok(());
}

/// What:
///  Run the instrumented build inside one already-created container and copy the binaries out.
/// Why:
///  The state file is retained whether or not the build passes,
///  while a failed build reports its exit status after the state is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const built = await runCommand({ command: 'podman', args: ['start', '--attach', container.id], allowFailure: true });
/// const state = await runCommand({ command: 'podman', args: ['inspect', '--format', '{{json .State}}', container.id], capture: true });
/// await writeFile(join(evidence, 'build-state.json'), state.stdout);
/// if (built.status !== 0) throw new NativeVerificationError(...);
/// await mkdir(join(context, 'bin'), { recursive: true });
/// await Promise.all(targets.map((target) => runCommand({ command: 'podman', args: ['cp', `${container.id}:/work/build/x86_64-unknown-linux-gnu/release/${target.name}`, join(context, 'bin', target.name)] })));
/// ```
fn compile_in_created_container(
    runtime: &mut FuzzCommandRuntime<'_>,
    container_id: &str,
    context: &Path,
    evidence: &Path,
) -> Result<(), FuzzCommandError> {
    let start_arguments: Vec<String> = vec![
        String::from("start"),
        String::from("--attach"),
        String::from(container_id),
    ];
    let built = run_command(
        runtime,
        "podman",
        start_arguments.as_slice(),
        CaptureMode::Forward,
        true,
        NO_DEADLINE,
    )?;
    let inspect_arguments: Vec<String> = vec![
        String::from("inspect"),
        String::from("--format"),
        String::from("{{json .State}}"),
        String::from(container_id),
    ];
    let state = run_command(
        runtime,
        "podman",
        inspect_arguments.as_slice(),
        CaptureMode::Capture,
        false,
        NO_DEADLINE,
    )?;
    let state_path = evidence.join("build-state.json");
    if let Err(error) = fs::write(&state_path, state.stdout.as_bytes()) {
        return Err(FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        });
    }
    if built.status != Some(0) {
        let status_text: String = match built.status {
            Some(code) => code.to_string(),
            None => String::from("without a status"),
        };
        return Err(FuzzCommandError::native(format!(
            "Instrumented build exited {status_text}; container state retained in {}.",
            evidence.to_string_lossy()
        )));
    }
    let bin_directory: std::path::PathBuf = context.join("bin");
    if let Err(error) = fs::create_dir_all(&bin_directory) {
        return Err(FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        });
    }
    for target in TARGETS {
        let source: String = format!(
            "{container_id}:/work/build/x86_64-unknown-linux-gnu/release/{}",
            target.name
        );
        let destination: String = bin_directory
            .join(target.name)
            .to_string_lossy()
            .into_owned();
        let arguments: Vec<String> = vec![String::from("cp"), source, destination];
        let _copied = run_command(
            runtime,
            "podman",
            arguments.as_slice(),
            CaptureMode::Forward,
            false,
            NO_DEADLINE,
        )?;
    }
    return Ok(());
}

/// What:
///  Create the compile container,
///  run the instrumented build and always remove the container.
/// Why:
///  A build failure must retain the container state file and still force-remove the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using container = await createContainer({ args: ['create', ...buildLimits, ...compilerMount, buildImage, 'cargo', 'fuzz', 'build', ...] });
/// ...
/// ```
pub fn compile_targets(
    runtime: &mut FuzzCommandRuntime<'_>,
    context: &Path,
    evidence: &Path,
    compiler: &str,
    bounds: &FuzzCommandBounds,
    images: &FuzzImages,
) -> Result<(), FuzzCommandError> {
    let mut arguments: Vec<String> = vec![String::from("create")];
    arguments.extend(bounds.build_limits.clone());
    arguments.extend(compiler_mount_arguments(compiler));
    arguments.extend([
        images.build_image.clone(),
        String::from("cargo"),
        String::from("fuzz"),
        String::from("build"),
        String::from("--fuzz-dir"),
        String::from("."),
        String::from("--sanitizer"),
        String::from("address"),
        String::from("--target"),
        String::from("x86_64-unknown-linux-gnu"),
        String::from("--target-dir"),
        String::from("/work/build"),
        String::from("--codegen-units"),
        BUILD_CODEGEN_UNITS.to_string(),
    ]);
    let container_id: String = create_container(runtime, arguments.as_slice())?;
    let body_result =
        compile_in_created_container(runtime, container_id.as_str(), context, evidence);
    let cleanup_result = remove_container(runtime, container_id.as_str());
    match body_result {
        Err(error) => return Err(error),
        Ok(()) => {
            cleanup_result?;
            return Ok(());
        }
    }
}
