//! The production side of the rented gate's overlapping stages:
//! a container stage keeps what its program wrote and measures itself,
//! an interrupt ends every stage that runs,
//! two containers run at once only where both bounds fit,
//! and the process controls keep their fixtures in a folder of their own.

use monochromatic_empty_home as _;

use std::io::Write as _;
use std::os::unix::process::{
    CommandExt as _,
    ExitStatusExt as _,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

use git_policy_cli_container_tests::remote_prepare_gate_command::{
    GateCommandRequest,
    GateCommandRunner,
    PlainGateCommands,
};
use git_policy_cli_container_tests::remote_prepare_machine_constants::RENTED_BTRFS_ROOT;
use git_policy_cli_container_tests::remote_prepare_pid_control_words::step_environment_words;
use git_policy_cli_container_tests::remote_verdict_memory::{
    both_containers_fit,
    memory_total_bytes_of,
};
use git_policy_cli_container_tests::remote_verdict_production_program::SystemProgramOperations;
use git_policy_cli_container_tests::remote_verdict_program_bounds::fixture_root_arguments;
use git_policy_cli_container_tests::remote_verdict_program_operations::{
    ProgramCommandRequest,
    RemoteGateProgramOperations,
};
use git_policy_cli_container_tests::remote_verdict_stages::{
    RunningStages,
    StageAnswer,
    StageEnd,
};

/// Names the folder the started stand-ins write their process numbers into,
/// and tells the test binary it is the program that gets interrupted.
const INTERRUPTED_FOLDER_VARIABLE: &str = "GIT_POLICY_STAGE_INTERRUPT_FOLDER";

/// How long anything in the interrupt control is waited for.
const INTERRUPT_DEADLINE: Duration = Duration::from_secs(20);

fn shell_request(
    script: &str,
    argument: &str,
    deadline_milliseconds: i64,
) -> ProgramCommandRequest {
    return ProgramCommandRequest {
        program: String::from("sh"),
        args: vec![
            String::from("-c"),
            String::from(script),
            String::from(argument),
        ],
        deadline_milliseconds: Some(deadline_milliseconds),
        capture: false,
        allow_failure: true,
    };
}

fn run_stage(request: ProgramCommandRequest) -> StageAnswer {
    return (SystemProgramOperations::new().container_job(request))();
}

#[test]
fn a_container_stage_keeps_both_streams_its_status_and_its_own_length() {
    let answer: StageAnswer = run_stage(shell_request(
        "echo a failing test name; echo its message >&2; sleep 0.3; exit 7",
        "stand-in",
        20_000,
    ));
    assert_eq!(answer.end, StageEnd::Status(7));
    assert_eq!(answer.stdout, b"a failing test name\n");
    assert_eq!(answer.stderr, b"its message\n");
    assert!(answer.milliseconds >= 300, "{}", answer.milliseconds);
}

#[test]
fn a_container_stage_past_its_bound_answers_no_status_with_the_reason() {
    let answer: StageAnswer = run_stage(shell_request("exec sleep 30", "stand-in", 100));
    let StageEnd::NoStatus(reason) = answer.end else {
        panic!("a stopped stage answered {:?}", answer.end);
    };
    assert!(
        reason.contains("was still running after 100 ms"),
        "{reason}"
    );
}

/// The script of a stand-in that says its process number and stays.
const STAYING_SCRIPT: &str =
    "echo $$ > \"$0.partial\" && mv \"$0.partial\" \"$0\" && exec sleep 60";

/// The program half of the interrupt control:
/// two container stages and one command as the process controls start theirs,
/// all running when the interrupt arrives.
fn run_three_stages_that_stay(folder: &Path) {
    let mut stages: RunningStages = RunningStages::new();
    for name in ["suite", "clippy"] {
        let written: String = folder.join(name).to_string_lossy().into_owned();
        let job = SystemProgramOperations::new().container_job(shell_request(
            STAYING_SCRIPT,
            written.as_str(),
            60_000,
        ));
        stages.start(name, job);
    }
    let args: Vec<String> = vec![
        String::from("-c"),
        String::from(STAYING_SCRIPT),
        folder.join("controls").to_string_lossy().into_owned(),
    ];
    let _ran = PlainGateCommands::new().run_gate(&GateCommandRequest {
        program: "sh",
        args: args.as_slice(),
        deadline_milliseconds: 60_000,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    });
    while stages.next_ended().is_some() {}
}

/// Whether the process still runs:
/// an ended one that nobody has waited for does not.
fn still_runs(process: &str) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{process}/stat")) else {
        return false;
    };
    let Some((_name, rest)) = stat.rsplit_once(") ") else {
        return false;
    };
    return !rest.starts_with('Z');
}

/// Whether the stand-in has become the `sleep` it ends as.
/// Until then it is a shell that waits for its `mv`,
/// and `bash` drops an interrupt that arrives while a command it waits for ends normally,
/// so the `sleep` would start after the interrupt and stay.
fn is_the_sleep(process: &str) -> bool {
    return std::fs::read_to_string(format!("/proc/{process}/comm"))
        .is_ok_and(|name| return name.trim() == "sleep");
}

#[test]
fn an_interrupt_of_the_program_ends_every_running_stage() {
    if let Some(folder) = std::env::var_os(INTERRUPTED_FOLDER_VARIABLE) {
        run_three_stages_that_stay(Path::new(&folder));
        return;
    }
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("stage-interrupt-tests");
    std::fs::create_dir_all(&base).expect("scratch base is made");
    let folder = tempfile::Builder::new()
        .prefix("run-")
        .tempdir_in(base)
        .expect("scratch folder is made");
    let mut program: Child = Command::new(std::env::current_exe().expect("this test binary"))
        .args([
            "an_interrupt_of_the_program_ends_every_running_stage",
            "--exact",
            "--nocapture",
        ])
        .env(INTERRUPTED_FOLDER_VARIABLE, folder.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        // A group of its own, so that the interrupt below reaches the program and its stages alone.
        .process_group(0)
        .spawn()
        .expect("the program half starts");
    let group: rustix::process::Pid = rustix::process::Pid::from_child(&program);
    let deadline: Instant = Instant::now() + INTERRUPT_DEADLINE;
    let mut processes: Vec<String> = Vec::new();
    for name in ["suite", "clippy", "controls"] {
        let written: PathBuf = folder.path().join(name);
        while !written.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        processes.push(
            std::fs::read_to_string(&written)
                .unwrap_or_default()
                .trim()
                .to_string(),
        );
    }
    while !processes.iter().all(|process| return is_the_sleep(process)) && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(10));
    }
    let all_started: bool = processes.iter().all(|process| return is_the_sleep(process));
    let interrupted = rustix::process::kill_process_group(group, rustix::process::Signal::INT);
    let ended = loop {
        if let Some(status) = program.try_wait().expect("the program half is waited for") {
            break Some(status);
        }
        if Instant::now() >= deadline {
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    while processes.iter().any(|process| return still_runs(process)) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let left: Vec<&String> = processes
        .iter()
        .filter(|process| return still_runs(process))
        .collect();
    // Whatever stayed belongs to the group this control started, and ends with it.
    let _killed = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
    let _reaped = program.wait();
    assert!(all_started, "not every stage was running: {processes:?}");
    interrupted.expect("the interrupt is sent");
    assert_eq!(
        ended.and_then(|status| return status.signal()),
        Some(rustix::process::Signal::INT.as_raw())
    );
    assert!(
        left.is_empty(),
        "still running after the interrupt: {left:?}"
    );
    std::io::stdout().flush().expect("stdout");
}

#[test]
fn the_memory_total_is_read_in_bytes_from_the_meminfo_line() {
    let text: &str = "MemTotal:       32617000 kB\nMemFree:         100 kB\n";
    assert_eq!(memory_total_bytes_of(text), Some(32_617_000 * 1024));
    assert_eq!(memory_total_bytes_of("MemFree: 100 kB\n"), None);
    assert_eq!(memory_total_bytes_of("MemTotal: many kB\n"), None);
    assert!(
        SystemProgramOperations::new()
            .machine_memory_bytes()
            .is_some()
    );
}

#[test]
fn two_containers_fit_only_where_the_sum_of_their_bounds_does() {
    const GIB: u64 = 1024 * 1024 * 1024;
    assert_eq!(both_containers_fit("8g", "8g", Some(16 * GIB)), Ok(()));
    let short: String =
        both_containers_fit("8g", "8g", Some(16 * GIB - 1)).expect_err("one byte short");
    assert!(
        short.ends_with("so Clippy runs after the suite and not beside it"),
        "{short}"
    );
    assert!(both_containers_fit("8g", "8g", None).is_err());
    assert!(both_containers_fit("much", "8g", Some(64 * GIB)).is_err());
}

#[test]
fn the_controls_keep_their_fixtures_where_the_suite_makes_none() {
    let named: Vec<String> = step_environment_words()
        .into_iter()
        .filter(|word| return word.starts_with("CLI_GIT_TEST_ROOT="))
        .collect();
    // The suite's container mounts the whole btrfs folder and makes `process-<number>` folders directly in it,
    // numbered by the container's own processes.
    assert!(
        fixture_root_arguments()
            .iter()
            .any(|word| return word.starts_with(format!("{RENTED_BTRFS_ROOT}:").as_str()))
    );
    assert_eq!(
        named,
        [format!(
            "CLI_GIT_TEST_ROOT={RENTED_BTRFS_ROOT}/pid-namespace-controls"
        )]
    );
}
