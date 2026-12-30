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

/// Import the test image's default nextest command words.
use crate::container_image_containerfile::RUN_ARGUMENTS;
/// Import the console trait the program prints its stage lines through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the gate's refusal type the program answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the question whether the two containers fit the machine at once.
use crate::remote_verdict_memory::both_containers_fit;
/// Import what runs before the first container,
/// and the end of a gate that has none.
use crate::remote_verdict_preparation::{
    PreparedImage,
    end_without_containers,
    prepared_image_of,
};
/// Import the argument and identity builders the program passes to podman.
use crate::remote_verdict_program_bounds::{
    clippy_toolchain_arguments,
    fixture_root_arguments,
    gate_container_arguments_of,
    gate_run_id_of,
    suite_pwsh_arguments,
};
/// Import the program operations trait and its answer records that every step runs through.
use crate::remote_verdict_program_operations::{
    ClippyToolchain,
    ProgramCommandRequest,
    RemoteGateProgramOperations,
};
/// Import the scratch root path the program uses.
use crate::remote_verdict_script_constants::GATE_SCRATCH_ROOT_PATH;
/// Import the stages that run on threads of their own and the printer of an ended one.
use crate::remote_verdict_stages::{
    CLIPPY_STAGE,
    CONTROLS_STAGE,
    RunningStages,
    SUITE_STAGE,
    StageEnd,
    StageJob,
    answer_of,
    never_began_line_of,
    print_ended_stage,
};
/// Import the deadline every container of the gate is given.
use crate::remote_verdict_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
/// Import the suite test list helpers of a share.
use crate::suite_test_list::{
    suite_list_command_words,
    suite_test_names_from_nextest_list_json,
    write_suite_test_list,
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
pub(crate) fn child_scratch_of(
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
    /// The nextest hash partition of this share's suite,
    /// absent when the gate runs the whole suite.
    pub suite_partition: Option<String>,
    /// The file this share writes its image's full test list to,
    /// absent when the gate runs the whole suite.
    pub suite_test_list_file: Option<String>,
    /// Whether the four PID-namespace controls run here.
    pub run_pid_namespace_controls: bool,
    /// Whether the suite stage runs here.
    pub run_suite: bool,
    /// Whether the Clippy stage runs here.
    pub run_clippy: bool,
}

/// A stage job that never starts its container and reports a red stage with the reason.
fn failed_stage_job(message: String) -> StageJob {
    return Box::new(move || {
        return answer_of(move || return (StageEnd::NoStatus(message), Vec::new(), Vec::new()));
    });
}

/// List the tests the prepared image's suite would run,
/// for one share to compare later.
fn list_suite_tests_from_image<Ops: RemoteGateProgramOperations + ?Sized>(
    operations: &Ops,
    bounds: &[String],
    image: &str,
    run_id: &str,
) -> Result<Vec<String>, String> {
    let mut args: Vec<String> = vec![String::from("run")];
    args.extend(gate_container_arguments_of(run_id, "suite-list"));
    args.extend(bounds.iter().cloned());
    args.extend(fixture_root_arguments());
    args.extend(suite_pwsh_arguments());
    args.push(image.to_string());
    args.extend(suite_list_command_words());
    let outcome = match operations.run_command_for_answer(&ProgramCommandRequest {
        program: String::from("podman"),
        args,
        deadline_milliseconds: Some(RENTED_GATE_STEP_DEADLINE_MILLISECONDS),
        capture: true,
        allow_failure: true,
    }) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the test list container could not start: {}",
                error.message()
            ));
        }
    };
    if outcome.status != Some(0) {
        return Err(format!(
            "the test list container ended with status {:?} and said: {}",
            outcome.status,
            outcome.stderr.trim()
        ));
    }
    return suite_test_names_from_nextest_list_json(outcome.stdout.as_str());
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
    if environment.run_pid_namespace_controls {
        stages.start(CONTROLS_STAGE, operations.pid_namespace_controls_job());
    }
    let prepared: PreparedImage =
        match prepared_image_of(operations, environment, scratch_base, console) {
            Ok(prepared) => prepared,
            Err(not_prepared) => {
                return end_without_containers(stages, environment, not_prepared, console);
            }
        };
    let image: &str = prepared.image.as_str();
    let run_id: String = gate_run_id_of(prepared.evidence.as_path());
    let mut passed: bool = true;
    // Clippy's words are read before the suite starts, so that a refusal here costs the suite nothing.
    let mut clippy: Option<(ClippyToolchain, ProgramCommandRequest)> = None;
    if environment.run_clippy {
        match operations.gate_clippy_toolchain(crate_directory) {
            Ok(toolchain) => {
                let mut words: Vec<String> = vec![String::from("run")];
                words.extend(gate_container_arguments_of(run_id.as_str(), CLIPPY_STAGE));
                words.extend(prepared.bounds.clippy.iter().cloned());
                words.extend(clippy_words_of(image, &toolchain));
                clippy = Some((toolchain, container_request_of(words)));
            }
            Err(error) => {
                console.stdout_line(never_began_line_of(CLIPPY_STAGE, error.message()).as_str());
                passed = false;
            }
        }
    }
    let mut suite_job: Option<StageJob> = None;
    if environment.run_suite {
        let mut suite_words: Vec<String> = vec![String::from("run")];
        suite_words.extend(gate_container_arguments_of(run_id.as_str(), SUITE_STAGE));
        suite_words.extend(prepared.bounds.suite.iter().cloned());
        suite_words.extend(fixture_root_arguments());
        suite_words.extend(suite_pwsh_arguments());
        suite_words.push(String::from(image));
        suite_job = Some(match environment.suite_partition.as_deref() {
            None => operations.container_job(container_request_of(suite_words)),
            Some(partition) => {
                let listed: Result<(), String> = match environment.suite_test_list_file.as_deref() {
                    Some(list_file) => match list_suite_tests_from_image(
                        operations,
                        prepared.bounds.suite.as_slice(),
                        image,
                        run_id.as_str(),
                    ) {
                        Ok(names) => write_suite_test_list(list_file, names.as_slice()),
                        Err(message) => Err(message),
                    },
                    None => Err(String::from(
                        "a suite partition needs a test list file to write",
                    )),
                };
                match listed {
                    Ok(()) => {
                        suite_words
                            .extend(RUN_ARGUMENTS.iter().map(|word| return (*word).to_string()));
                        suite_words.push(String::from("--partition"));
                        suite_words.push(partition.to_string());
                        operations.container_job(container_request_of(suite_words))
                    }
                    Err(message) => failed_stage_job(message),
                }
            }
        });
        if let Some(job) = suite_job.take() {
            stages.start(SUITE_STAGE, job);
        }
    }
    let fit: Result<(), String> = both_containers_fit(
        prepared.bounds.suite_memory.as_str(),
        prepared.bounds.clippy_memory.as_str(),
        operations.machine_memory_bytes(),
    );
    // What: `take` moves the value out of `clippy` and leaves `None`, so Clippy is started once.
    // Why:  it starts here beside the suite, or in the loop below once the suite has ended.
    let mut clippy_toolchain: Option<ClippyToolchain> = None;
    if environment.run_suite
        && let Err(sentence) = &fit
    {
        console.stdout_line(sentence.as_str());
    }
    if !environment.run_suite || fit.is_ok() {
        if let Some((toolchain, request)) = clippy.take() {
            clippy_toolchain = Some(toolchain);
            stages.start(CLIPPY_STAGE, operations.container_job(request));
        }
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
        passed &= print_ended_stage(&ended, console);
    }
    let image_kept: bool = operations.image_still_exists(image).map_err(|error| {
        return RemoteVerdictError::verification(format!(
            "the gate could not ask whether its test image outlived its stages: {}",
            error.message()
        ));
    })?;
    if image_kept {
        console.stdout_line(
            "the test image was still there after every stage that used it, so the automatic cleaning removed none of it",
        );
    } else {
        console.stdout_line(
            "the test image was gone after its container stages ran, so this gate is not green",
        );
        passed = false;
    }
    return Ok(if passed { 0 } else { 1 });
}
