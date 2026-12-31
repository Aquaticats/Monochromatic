//! Everything a rented gate does between its start and its first container,
//! and the end of a gate that could not get that far.

/// Import the borrowed and owned path siblings:
/// `Path` reads the scratch base,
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
/// Import the shared optional-value reader of the image tag.
use crate::gate_manifest_image_tag::gate_image_tag_of_value;
/// Import the console trait the preparation prints its lines through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the gate's refusal type a failed step answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the environment record and the scratch folder makers of the program.
use crate::remote_verdict_program::{
    GateProgramEnvironment,
    child_scratch_of,
    scratch_folder_of,
};
/// Import the program operations trait and its answer records.
use crate::remote_verdict_program_operations::{
    BuiltImage,
    ProgramCommandRequest,
    ProgramContainerBounds,
    PulledBase,
    RemoteGateProgramOperations,
    SyscallProfile,
};
/// Import the test image's repository name.
use crate::remote_verdict_script_constants::NATIVE_TEST_IMAGE_REPOSITORY;
/// Import the running stages,
/// their names and their printers.
use crate::remote_verdict_stages::{
    BASE_IMAGE_STAGE,
    CLIPPY_STAGE,
    COMPILE_STAGE,
    RunningStages,
    SUITE_STAGE,
    never_began_line_of,
    print_ended_stage,
};
/// Import the record of a command's status and captured output,
/// which the Git question reads.
use crate::remote_verification_program_command::ProgramCommandOutcome;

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

/// What the two containers are started from.
pub(crate) struct PreparedImage {
    /// The ID of the built test image.
    pub(crate) image: String,
    /// The folder of this run's evidence,
    /// whose name is the run's ID.
    pub(crate) evidence: PathBuf,
    /// The bounds of the two containers.
    pub(crate) bounds: ProgramContainerBounds,
}

/// Why no container can be started,
/// by how far the preparation came.
pub(crate) enum NotPrepared {
    /// A step before the derived base image refused.
    BeforeTheBase(
        /// The refusal.
        RemoteVerdictError,
    ),
    /// The derived base image was asked for and the answer was a refusal.
    BaseRefused(
        /// The refusal.
        RemoteVerdictError,
    ),
    /// A step between the base image and the image build refused.
    BeforeTheBuild(
        /// The refusal.
        RemoteVerdictError,
    ),
    /// The build ran and ended nonzero,
    /// and printed its own stage line.
    BuildFailed(
        /// What the build says about its failure.
        String,
    ),
    /// The build refused without an image.
    BuildRefused(
        /// The refusal.
        RemoteVerdictError,
    ),
    /// A step after the image build refused.
    AfterTheBuild(
        /// The refusal.
        RemoteVerdictError,
    ),
}

/// Everything between the start of the gate and its first container:
/// the base image,
/// the test image,
/// the Git it holds and the containers' bounds.
pub(crate) fn prepared_image_of<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    environment: &GateProgramEnvironment,
    scratch_base: &Path,
    console: &mut dyn RemoteGateConsole,
) -> Result<PreparedImage, NotPrepared> {
    // What: `map_err(NotPrepared::BeforeTheBase)` wraps a refusal in the variant naming where it happened,
    //       and `?` returns it.
    // Why:  the caller says which stages never began from that variant.
    let scratch: PathBuf =
        scratch_folder_of(Some(scratch_base)).map_err(NotPrepared::BeforeTheBase)?;
    let evidence: PathBuf =
        child_scratch_of(scratch.as_path(), "evidence-").map_err(NotPrepared::BeforeTheBase)?;
    let test_image: String = format!(
        "{NATIVE_TEST_IMAGE_REPOSITORY}:{}",
        gate_image_tag_of_value(environment.image_tag.as_deref())
    );
    let pulled: PulledBase = operations
        .pull_the_base()
        .map_err(NotPrepared::BeforeTheBase)?;
    console.stdout_line(
        format!(
            "The CachyOS base for this machine's CPU is {}",
            pulled.cachyos_image
        )
        .as_str(),
    );
    let syscall_profile: SyscallProfile = operations
        .syscall_profile(evidence.as_path())
        .map_err(NotPrepared::BeforeTheBase)?;
    for line in &syscall_profile.lines {
        console.stdout_line(line.as_str());
    }
    let base: String = operations
        .ensure_the_base(&pulled)
        .map_err(NotPrepared::BaseRefused)?;
    let context: PathBuf =
        child_scratch_of(scratch.as_path(), "context-").map_err(NotPrepared::BeforeTheBuild)?;
    let built: BuiltImage = operations
        .build_the_test_image(base.as_str(), context.as_path(), test_image.as_str())
        .map_err(NotPrepared::BuildRefused)?;
    let image: String = match built {
        BuiltImage::Built {
            image,
        } => image,
        BuiltImage::Failed {
            message,
        } => return Err(NotPrepared::BuildFailed(message)),
    };
    // What: `?` after `map_err` returns the refusal of an image whose Git did not answer.
    // Why:  the line stands in the log before the image's first test is started.
    //
    // In TS you'd write (pseudocode):
    // console.log(gateGitLineOf({ image, answer: await ask(gitReleaseQuestionOf({ image, limits })) }));
    // The Git question's container starts under the suite's memory, processor and process bounds. Whether this machine
    // takes the disk weight is asked only after the image has answered, so the question goes without it.
    let question_bounds: ProgramContainerBounds =
        operations.container_bounds(false, &syscall_profile);
    let answer: ProgramCommandOutcome = operations
        .run_command_for_answer(&ProgramCommandRequest {
            program: String::from("podman"),
            args: git_release_question_of(image.as_str(), question_bounds.suite.as_slice()),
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
    .map_err(|sentence| {
        return NotPrepared::AfterTheBuild(RemoteVerdictError::verification(sentence));
    })?;
    console.stdout_line(git_line.as_str());
    let disk_weight_available: bool =
        disk_weight_is_available(operations, image.as_str()).map_err(NotPrepared::AfterTheBuild)?;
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

/// End a gate whose containers cannot be started:
/// wait for what is running,
/// print it,
/// and name every stage that never began.
pub(crate) fn end_without_containers(
    mut stages: RunningStages,
    environment: &GateProgramEnvironment,
    not_prepared: NotPrepared,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    while let Some(ended) = stages.next_ended() {
        // The gate is red already, so what this stage came to changes no status.
        print_ended_stage(&ended, console);
    }
    // What: a `match` that answers a tuple: the stages that never began, why, and what the program answers.
    // Why:  each way of not being prepared differs in those three alone.
    let (never_began, reason, answered): (&[&str], String, Result<i32, RemoteVerdictError>) =
        match not_prepared {
            NotPrepared::BeforeTheBase(error) => (
                &[BASE_IMAGE_STAGE, COMPILE_STAGE, SUITE_STAGE, CLIPPY_STAGE],
                format!("the gate was refused before it: {}", error.message()),
                Err(error),
            ),
            NotPrepared::BaseRefused(error) => {
                console.stdout_line(
                    format!(
                        "stage {BASE_IMAGE_STAGE}: left no base image, so this gate is not green: {}",
                        error.message()
                    )
                    .as_str(),
                );
                (
                    &[COMPILE_STAGE, SUITE_STAGE, CLIPPY_STAGE],
                    format!("the gate was refused before it: {}", error.message()),
                    Err(error),
                )
            }
            NotPrepared::BeforeTheBuild(error) => (
                &[COMPILE_STAGE, SUITE_STAGE, CLIPPY_STAGE],
                format!("the gate was refused before it: {}", error.message()),
                Err(error),
            ),
            NotPrepared::BuildFailed(message) => {
                console.stdout_line(
                    format!(
                        "stage {COMPILE_STAGE}: left no test image, so this gate is not green: {message}"
                    )
                    .as_str(),
                );
                (
                    &[SUITE_STAGE, CLIPPY_STAGE],
                    String::from("the test image was not built"),
                    Ok(1),
                )
            }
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
    for &name in never_began {
        if name == SUITE_STAGE && !environment.run_suite {
            continue;
        }
        if name == CLIPPY_STAGE && !environment.run_clippy {
            continue;
        }
        console.stdout_line(never_began_line_of(name, reason.as_str()).as_str());
    }
    return answered;
}
