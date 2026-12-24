//! The gate's own run on a rented machine:
//! PID-namespace controls,
//! base image,
//! compile inside the test image,
//! suite,
//! and Clippy,
//! each with a step line,
//! ending zero only when every step passed.

/// Import the borrowed and owned path siblings:
/// `Path` reads the crate and scratch bases,
/// while `PathBuf` owns the scratch folders the run makes.
use std::path::{
    Path,
    PathBuf,
};

/// Import the question to the test image's Git and the line made of its answer.
use crate::gate_git_release_line::{
    gate_git_line_of,
    git_release_question_of,
};
/// Import the record of a command's status and captured output,
/// which the Git question reads.
use crate::remote_verification_program_command::ProgramCommandOutcome;
/// Import the console trait the program prints its stage lines through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the gate's refusal type the program answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the argument and identity builders the program passes to podman.
use crate::remote_verdict_program_bounds::{
    clippy_toolchain_arguments,
    fixture_root_arguments,
    gate_container_arguments_of,
    gate_image_tag_of,
    gate_run_id_of,
};
/// Import the scratch root path and test image repository name the program uses.
use crate::remote_verdict_script_constants::{
    GATE_SCRATCH_ROOT_PATH,
    NATIVE_TEST_IMAGE_REPOSITORY,
};
/// Import the program operations trait and its answer records that every step runs through.
use crate::remote_verdict_program_operations::{
    BuiltImage,
    ClippyToolchain,
    ProgramCommandRequest,
    ProgramContainerBounds,
    PulledBase,
    RemoteGateProgramOperations,
    SyscallProfile,
};
/// Import the step deadline,
/// the step report and the step runner that prints each stage line.
use crate::remote_verdict_step::{
    RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
    StepReport,
    step_of,
};

/// The folder this program's scratch folders are made in.
pub const GATE_SCRATCH_ROOT: &str = GATE_SCRATCH_ROOT_PATH;

/// The crate's own folder,
/// one level above this crate's manifest directory.
pub fn crate_directory() -> PathBuf {
    let manifest_directory: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(parent) = manifest_directory.parent() else {
        return manifest_directory.to_path_buf();
    };
    return parent.join("cli");
}

/// The folder a call keeps its host-side logs in.
pub fn default_log_dir_of(crate_directory: &Path) -> String {
    return crate_directory
        .join("target")
        .join("rented-machine-logs")
        .to_string_lossy()
        .into_owned();
}

/// One scratch folder of the run's own,
/// named `run-<suffix>` under `base`.
pub fn scratch_folder_of(base: Option<&Path>) -> Result<PathBuf, RemoteVerdictError> {
    let root: PathBuf = match base {
        Some(given) => given.to_path_buf(),
        None => PathBuf::from(GATE_SCRATCH_ROOT),
    };
    std::fs::create_dir_all(&root)
        .map_err(|error| return RemoteVerdictError::plain(error.to_string()))?;
    let directory = tempfile::Builder::new()
        .prefix("run-")
        .tempdir_in(&root)
        .map_err(|error| return RemoteVerdictError::plain(error.to_string()))?;
    return Ok(directory.keep());
}

/// Make a fresh scratch child under one parent with the given prefix.
fn child_scratch_of(
    parent: &Path,
    prefix: &str,
) -> Result<PathBuf, RemoteVerdictError> {
    let directory = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent)
        .map_err(|error| return RemoteVerdictError::plain(error.to_string()))?;
    return Ok(directory.keep());
}

/// The environment one gate program reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateProgramEnvironment {
    /// The value of `GIT_POLICY_NATIVE_IMAGE_TAG`,
    /// absent when unset.
    pub image_tag: Option<String>,
}

/// Whether a container with the disk-weight arguments starts from this image.
fn disk_weight_is_available<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    image: &str,
) -> Result<bool, RemoteVerdictError> {
    let mut args: Vec<String> = vec![
        String::from("run"),
        String::from("--rm"),
        String::from("--network=none"),
    ];
    args.extend(operations.disk_weight_arguments());
    args.push(image.to_string());
    args.push(String::from("true"));
    let status: i32 = operations.run_command(&ProgramCommandRequest {
        program: String::from("podman"),
        args,
        deadline_milliseconds: None,
        capture: true,
        allow_failure: true,
    })?;
    return Ok(status == 0);
}

/// Run one container step and report its length and status.
fn container_step_of<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    name: &str,
    limits: &[String],
    args: &[String],
    console: &mut dyn RemoteGateConsole,
) -> Result<StepReport, RemoteVerdictError> {
    return step_of(
        name,
        || {
            let mut words: Vec<String> = vec![String::from("run")];
            words.extend(limits.iter().cloned());
            words.extend(args.iter().cloned());
            let status: i32 = operations.run_command(&ProgramCommandRequest {
                program: String::from("podman"),
                args: words,
                deadline_milliseconds: Some(RENTED_GATE_STEP_DEADLINE_MILLISECONDS),
                capture: false,
                allow_failure: true,
            })?;
            return Ok(status);
        },
        console,
    );
}

/// Run Clippy in a container from the repository's locked toolchain.
fn clippy_step_of<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    crate_directory: &Path,
    image: &str,
    limits: &[String],
    console: &mut dyn RemoteGateConsole,
) -> Result<StepReport, RemoteVerdictError> {
    let toolchain: ClippyToolchain = operations.gate_clippy_toolchain(crate_directory)?;
    console.stdout_line(
        format!(
            "The Clippy step runs the repository's locked Rust toolchain {}",
            toolchain.toolchain
        )
        .as_str(),
    );
    let mut clippy_limits: Vec<String> = limits.to_vec();
    clippy_limits.extend(clippy_toolchain_arguments(toolchain.sysroot.as_str()));
    let args: Vec<String> = vec![
        image.to_string(),
        String::from("/toolchain/bin/cargo"),
        String::from("clippy"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--all-targets"),
        String::from("--"),
        String::from("-D"),
        String::from("warnings"),
    ];
    return container_step_of(
        operations,
        "clippy",
        clippy_limits.as_slice(),
        args.as_slice(),
        console,
    );
}

/// The gate's whole run on this machine,
/// from the base image to Clippy's status.
pub fn run_the_gate_program<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    environment: &GateProgramEnvironment,
    crate_directory: &Path,
    scratch_base: &Path,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    let scratch: PathBuf = scratch_folder_of(Some(scratch_base))?;
    let evidence: PathBuf = child_scratch_of(scratch.as_path(), "evidence-")?;
    let test_image: String = format!(
        "{NATIVE_TEST_IMAGE_REPOSITORY}:{}",
        gate_image_tag_of(environment.image_tag.as_deref())
    );
    let pulled: PulledBase = operations.pull_the_base()?;
    console.stdout_line(
        format!(
            "The CachyOS base for this machine's CPU is {}",
            pulled.cachyos_image
        )
        .as_str(),
    );
    let syscall_profile: SyscallProfile = operations.syscall_profile(evidence.as_path())?;
    for line in &syscall_profile.lines {
        console.stdout_line(line.as_str());
    }
    let base: String = operations.ensure_the_base(&pulled)?;
    let context: PathBuf = child_scratch_of(scratch.as_path(), "context-")?;
    let built: BuiltImage =
        operations.build_the_test_image(base.as_str(), context.as_path(), test_image.as_str())?;
    let image: String = match built {
        BuiltImage::Built {
            image,
        } => image,
        BuiltImage::Failed => return Ok(1),
    };
    // What: `?` after `map_err` returns the refusal of an image whose Git did not answer.
    // Why:  the line stands in the log before the first test, and the PID-namespace controls are tests.
    //
    // In TS you'd write (pseudocode):
    // console.log(gateGitLineOf({ image, answer: await ask(gitReleaseQuestionOf(image)) }));
    let answer: ProgramCommandOutcome =
        operations.run_command_for_answer(&ProgramCommandRequest {
            program: String::from("podman"),
            args: git_release_question_of(image.as_str()),
            deadline_milliseconds: None,
            capture: true,
            allow_failure: true,
        })?;
    let git_line: String = gate_git_line_of(
        image.as_str(),
        answer.status,
        answer.stdout.as_str(),
        answer.stderr.as_str(),
    )
    .map_err(RemoteVerdictError::verification)?;
    console.stdout_line(git_line.as_str());
    let controls: StepReport = step_of(
        "pid-namespace controls",
        || return operations.pid_namespace_controls(),
        console,
    )?;
    if controls.status != 0 {
        console.stdout_line(
            "the four PID-namespace controls did not all pass, so the gate fails before its suite container starts",
        );
        return Ok(1);
    }
    let disk_weight_available: bool = disk_weight_is_available(operations, image.as_str())?;
    if !disk_weight_available {
        console.stdout_line(
            "this machine's kernel has no cgroup io.weight support (CONFIG_BLK_CGROUP_IOCOST), so the gate containers run without the disk weight bound",
        );
    }
    let bounds: ProgramContainerBounds =
        operations.container_bounds(disk_weight_available, &syscall_profile);
    let run_id: String = gate_run_id_of(evidence.as_path());
    let mut suite_limits: Vec<String> = gate_container_arguments_of(run_id.as_str(), "suite");
    suite_limits.extend(bounds.suite.iter().cloned());
    let mut suite_args: Vec<String> = fixture_root_arguments();
    suite_args.push(image.clone());
    let suite: StepReport = container_step_of(
        operations,
        "suite",
        suite_limits.as_slice(),
        suite_args.as_slice(),
        console,
    )?;
    let mut clippy_limits: Vec<String> = gate_container_arguments_of(run_id.as_str(), "clippy");
    clippy_limits.extend(bounds.clippy.iter().cloned());
    let clippy: StepReport =
        clippy_step_of(operations, crate_directory, image.as_str(), clippy_limits.as_slice(), console)?;
    return Ok(if suite.status == 0 && clippy.status == 0 {
        0
    } else {
        1
    });
}
