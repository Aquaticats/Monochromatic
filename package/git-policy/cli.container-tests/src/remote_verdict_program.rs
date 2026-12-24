//! The gate's own run on a rented machine:
//! PID-namespace controls,
//! base image,
//! compile inside the test image,
//! suite,
//! and Clippy,
//! each with a step line,
//! ending zero only when every step passed.
//! The controls run while the image is built,
//! and Clippy beside the suite where the machine holds both.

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
/// Import the deadline every container of the gate is given.
use crate::remote_verdict_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
/// Import the stages that run on threads of their own and the printer of an ended one.
use crate::remote_verdict_stages::{
    CLIPPY_STAGE,
    COMPILE_STAGE,
    CONTROLS_STAGE,
    EndedStage,
    RunningStages,
    SUITE_STAGE,
    never_began_line_of,
    print_ended_stage,
};
/// Import the question whether the two containers fit the machine at once.
use crate::remote_verdict_memory::both_containers_fit;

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

/// The request of one container of the gate.
fn container_request_of(args: Vec<String>) -> ProgramCommandRequest {
    return ProgramCommandRequest {
        program: String::from("podman"),
        args,
        deadline_milliseconds: Some(RENTED_GATE_STEP_DEADLINE_MILLISECONDS),
        capture: false,
        allow_failure: true,
    };
}

/// The line naming the toolchain Clippy runs.
fn clippy_toolchain_line_of(toolchain: &ClippyToolchain) -> String {
    return format!(
        "The Clippy step runs the repository's locked Rust toolchain {}",
        toolchain.toolchain
    );
}

/// The words after Clippy's container bounds:
/// the mounted toolchain,
/// the image and the command.
fn clippy_words_of(
    image: &str,
    toolchain: &ClippyToolchain,
) -> Vec<String> {
    let mut words: Vec<String> = clippy_toolchain_arguments(toolchain.sysroot.as_str());
    words.extend([
        String::from(image),
        String::from("/toolchain/bin/cargo"),
        String::from("clippy"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--all-targets"),
        String::from("--"),
        String::from("-D"),
        String::from("warnings"),
    ]);
    return words;
}

/// What the two containers are started from.
struct PreparedImage {
    /// The ID of the built test image.
    image: String,
    /// The folder of this run's evidence,
    /// whose name is the run's ID.
    evidence: PathBuf,
    /// The bounds of the two containers.
    bounds: ProgramContainerBounds,
}

/// Why no container can be started,
/// by how far the preparation came.
enum NotPrepared {
    /// A step before the image build refused.
    BeforeTheBuild(RemoteVerdictError),
    /// The build ran and ended nonzero,
    /// and printed its own stage line.
    BuildFailed,
    /// The build refused without an image.
    BuildRefused(RemoteVerdictError),
    /// A step after the image build refused.
    AfterTheBuild(RemoteVerdictError),
}

/// Everything between the start of the gate and its first container:
/// the base image,
/// the test image,
/// the Git it holds and the containers' bounds.
fn prepared_image_of<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    environment: &GateProgramEnvironment,
    scratch_base: &Path,
    console: &mut dyn RemoteGateConsole,
) -> Result<PreparedImage, NotPrepared> {
    // What: `map_err(NotPrepared::BeforeTheBuild)` wraps a refusal in the variant naming where it happened,
    //       and `?` returns it.
    // Why:  the caller says which stages never began from that variant.
    let scratch: PathBuf =
        scratch_folder_of(Some(scratch_base)).map_err(NotPrepared::BeforeTheBuild)?;
    let evidence: PathBuf = child_scratch_of(scratch.as_path(), "evidence-")
        .map_err(NotPrepared::BeforeTheBuild)?;
    let test_image: String = format!(
        "{NATIVE_TEST_IMAGE_REPOSITORY}:{}",
        gate_image_tag_of(environment.image_tag.as_deref())
    );
    let pulled: PulledBase = operations
        .pull_the_base()
        .map_err(NotPrepared::BeforeTheBuild)?;
    console.stdout_line(
        format!(
            "The CachyOS base for this machine's CPU is {}",
            pulled.cachyos_image
        )
        .as_str(),
    );
    let syscall_profile: SyscallProfile = operations
        .syscall_profile(evidence.as_path())
        .map_err(NotPrepared::BeforeTheBuild)?;
    for line in &syscall_profile.lines {
        console.stdout_line(line.as_str());
    }
    let base: String = operations
        .ensure_the_base(&pulled)
        .map_err(NotPrepared::BeforeTheBuild)?;
    let context: PathBuf = child_scratch_of(scratch.as_path(), "context-")
        .map_err(NotPrepared::BeforeTheBuild)?;
    let built: BuiltImage = operations
        .build_the_test_image(base.as_str(), context.as_path(), test_image.as_str())
        .map_err(NotPrepared::BuildRefused)?;
    let image: String = match built {
        BuiltImage::Built {
            image,
        } => image,
        BuiltImage::Failed => return Err(NotPrepared::BuildFailed),
    };
    // What: `?` after `map_err` returns the refusal of an image whose Git did not answer.
    // Why:  the line stands in the log before the image's first test is started.
    //
    // In TS you'd write (pseudocode):
    // console.log(gateGitLineOf({ image, answer: await ask(gitReleaseQuestionOf(image)) }));
    let answer: ProgramCommandOutcome = operations
        .run_command_for_answer(&ProgramCommandRequest {
            program: String::from("podman"),
            args: git_release_question_of(image.as_str()),
            deadline_milliseconds: None,
            capture: true,
            allow_failure: true,
        })
        .map_err(NotPrepared::AfterTheBuild)?;
    let git_line: String = gate_git_line_of(
        image.as_str(),
        answer.status,
        answer.stdout.as_str(),
        answer.stderr.as_str(),
    )
    .map_err(|sentence| return NotPrepared::AfterTheBuild(RemoteVerdictError::verification(sentence)))?;
    console.stdout_line(git_line.as_str());
    let disk_weight_available: bool = disk_weight_is_available(operations, image.as_str())
        .map_err(NotPrepared::AfterTheBuild)?;
    if !disk_weight_available {
        console.stdout_line(
            "this machine's kernel has no cgroup io.weight support (CONFIG_BLK_CGROUP_IOCOST), so the gate containers run without the disk weight bound",
        );
    }
    let bounds: ProgramContainerBounds =
        operations.container_bounds(disk_weight_available, &syscall_profile);
    return Ok(PreparedImage {
        image,
        evidence,
        bounds,
    });
}

/// Print one ended stage,
/// and after red process controls the sentence saying so.
fn print_gate_stage(
    ended: &EndedStage,
    console: &mut dyn RemoteGateConsole,
) -> bool {
    let passed: bool = print_ended_stage(ended, console);
    if !passed && ended.name == CONTROLS_STAGE {
        console.stdout_line(
            "the four PID-namespace controls did not all pass, so this gate is not green",
        );
    }
    return passed;
}

/// End a gate whose containers cannot be started:
/// wait for what is running,
/// print it,
/// and name every stage that never began.
fn end_without_containers(
    mut stages: RunningStages,
    not_prepared: NotPrepared,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    while let Some(ended) = stages.next_ended() {
        // The gate is red already, so what this stage came to changes no status.
        print_gate_stage(&ended, console);
    }
    // What: a `match` that answers a tuple: the stages that never began, why, and what the program answers.
    // Why:  each way of not being prepared differs in those three alone.
    let (never_began, reason, answered): (&[&str], String, Result<i32, RemoteVerdictError>) =
        match not_prepared {
            NotPrepared::BeforeTheBuild(error) => (
                &[COMPILE_STAGE, SUITE_STAGE, CLIPPY_STAGE],
                format!("the gate was refused before it: {}", error.message()),
                Err(error),
            ),
            NotPrepared::BuildFailed => (
                &[SUITE_STAGE, CLIPPY_STAGE],
                String::from("the test image was not built"),
                Ok(1),
            ),
            NotPrepared::BuildRefused(error) => {
                console.stdout_line(
                    format!(
                        "stage {COMPILE_STAGE}: left no test image, so this gate is not green: {}",
                        error.message()
                    )
                    .as_str(),
                );
                (
                    &[SUITE_STAGE, CLIPPY_STAGE],
                    String::from("the test image was not built"),
                    Err(error),
                )
            }
            NotPrepared::AfterTheBuild(error) => (
                &[SUITE_STAGE, CLIPPY_STAGE],
                format!("the gate was refused before it: {}", error.message()),
                Err(error),
            ),
        };
    for name in never_began {
        console.stdout_line(never_began_line_of(name, reason.as_str()).as_str());
    }
    return answered;
}

/// The gate's whole run on this machine,
/// every stage starting as soon as what it needs is there:
///
/// ```text
/// pid-namespace controls (the prepared machine) ────────────────┐
/// base image ─ compile ─┬─ suite (the image, the btrfs folder) ─┼─ status
///                       └─ Clippy (the image, the toolchain) ───┘
/// ```
pub fn run_the_gate_program<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    environment: &GateProgramEnvironment,
    crate_directory: &Path,
    scratch_base: &Path,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    let mut stages: RunningStages = RunningStages::new();
    // The controls read the pushed tree, the machine's registry and Git, and write a build folder and a fixture
    // folder of their own, so they wait for nothing this program does.
    stages.start(CONTROLS_STAGE, operations.pid_namespace_controls_job());
    let prepared: PreparedImage =
        match prepared_image_of(operations, environment, scratch_base, console) {
            Ok(prepared) => prepared,
            Err(not_prepared) => return end_without_containers(stages, not_prepared, console),
        };
    let image: &str = prepared.image.as_str();
    let run_id: String = gate_run_id_of(prepared.evidence.as_path());
    let mut passed: bool = true;
    // Clippy's words are read before the suite starts, so that a refusal here costs the suite nothing.
    let mut clippy: Option<(ClippyToolchain, ProgramCommandRequest)> =
        match operations.gate_clippy_toolchain(crate_directory) {
            Ok(toolchain) => {
                let mut words: Vec<String> = vec![String::from("run")];
                words.extend(gate_container_arguments_of(run_id.as_str(), CLIPPY_STAGE));
                words.extend(prepared.bounds.clippy.iter().cloned());
                words.extend(clippy_words_of(image, &toolchain));
                Some((toolchain, container_request_of(words)))
            }
            Err(error) => {
                console.stdout_line(never_began_line_of(CLIPPY_STAGE, error.message()).as_str());
                passed = false;
                None
            }
        };
    let mut suite_words: Vec<String> = vec![String::from("run")];
    suite_words.extend(gate_container_arguments_of(run_id.as_str(), SUITE_STAGE));
    suite_words.extend(prepared.bounds.suite.iter().cloned());
    suite_words.extend(fixture_root_arguments());
    suite_words.push(String::from(image));
    stages.start(SUITE_STAGE, operations.container_job(container_request_of(suite_words)));
    let fit: Result<(), String> = both_containers_fit(
        prepared.bounds.suite_memory.as_str(),
        prepared.bounds.clippy_memory.as_str(),
        operations.machine_memory_bytes(),
    );
    // What: `take` moves the value out of `clippy` and leaves `None`, so Clippy is started once.
    // Why:  it starts here beside the suite, or in the loop below once the suite has ended.
    let mut clippy_toolchain: Option<ClippyToolchain> = None;
    match &fit {
        Ok(()) => {
            if let Some((toolchain, request)) = clippy.take() {
                clippy_toolchain = Some(toolchain);
                stages.start(CLIPPY_STAGE, operations.container_job(request));
            }
        }
        Err(sentence) => console.stdout_line(sentence.as_str()),
    }
    while let Some(ended) = stages.next_ended() {
        // A Clippy that waited for the suite starts before the suite's output is printed.
        if ended.name == SUITE_STAGE
            && let Some((toolchain, request)) = clippy.take()
        {
            clippy_toolchain = Some(toolchain);
            stages.start(CLIPPY_STAGE, operations.container_job(request));
        }
        if ended.name == CLIPPY_STAGE
            && let Some(toolchain) = &clippy_toolchain
        {
            console.stdout_line(clippy_toolchain_line_of(toolchain).as_str());
        }
        passed &= print_gate_stage(&ended, console);
    }
    return Ok(if passed { 0 } else { 1 });
}
