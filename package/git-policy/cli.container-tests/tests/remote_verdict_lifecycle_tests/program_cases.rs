//! Gate program lifecycle tests against the inert recording program backend.

use std::path::PathBuf;

use git_policy_cli_container_tests::container_image_containerfile::RUN_ARGUMENTS;
use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;
use git_policy_cli_container_tests::remote_verdict_program::{
    GateProgramEnvironment,
    run_the_gate_program,
};
use git_policy_cli_container_tests::remote_verdict_program_bounds::{
    clippy_toolchain_arguments,
    fixture_root_arguments,
    gate_container_arguments_of,
    suite_pwsh_arguments,
};
use git_policy_cli_container_tests::remote_verdict_program_operations::{
    BuiltImage,
    ProgramCommandRequest,
};
use git_policy_cli_container_tests::remote_verification_program_command::ProgramCommandOutcome;

use crate::remote_verdict_support::{
    FakeProgram,
    RecordingConsole,
    scratch_dir,
};

fn step_clock() -> Vec<i64> {
    return vec![1_000, 2_000, 3_000, 4_000, 5_000, 6_000];
}

fn run_program(
    program: &FakeProgram,
    scratch_path: &std::path::Path,
) -> (i32, RecordingConsole) {
    let environment = GateProgramEnvironment {
        image_tag: Some(String::from("custom-tag")),
        suite_partition: None,
        suite_test_list_file: None,
        run_pid_namespace_controls: true,
        run_suite: true,
        run_clippy: true,
    };
    let crate_directory: PathBuf = scratch_dir("program-crate").path().join("cli");
    let mut console = RecordingConsole::new(step_clock(), 0);
    let status: i32 = run_the_gate_program(
        program,
        &environment,
        crate_directory.as_path(),
        scratch_path,
        &mut console,
    )
    .expect("program returns");
    return (status, console);
}

#[test]
fn program_success_runs_every_stage_and_prints_stage_lines() {
    let scratch = scratch_dir("program-success");
    let program = FakeProgram::default();
    program.command_statuses.borrow_mut().extend([0, 0, 0]);
    let (status, console) = run_program(&program, scratch.path());
    assert_eq!(status, 0);
    let calls = program.calls.borrow();
    assert_eq!(
        calls.order,
        vec![
            String::from("pid-controls-job"),
            String::from("pull-base"),
            String::from("syscall-profile"),
            String::from("ensure-base"),
            String::from("build-image"),
            String::from("container-bounds"),
            String::from("git-question"),
            String::from("disk-weight-arguments"),
            String::from("run-command"),
            String::from("container-bounds"),
            String::from("clippy-toolchain"),
            String::from("suite-job"),
            String::from("clippy-job"),
        ]
    );
    let evidence: PathBuf = calls.syscall_evidence[0].clone();
    assert!(evidence.starts_with(scratch.path()));
    let run_id: String = basename_posix(evidence.to_string_lossy().as_ref());
    assert_eq!(calls.built_inputs[0].0, "sha256:base-id");
    assert_eq!(
        calls.built_inputs[0].2,
        "localhost/git-policy-native-test:custom-tag"
    );
    assert!(calls.built_inputs[0].1.starts_with(scratch.path()));
    // The Git question's bounds come first, without the weight, and the two containers' bounds after the probe.
    assert_eq!(calls.bounds.len(), 2);
    assert!(!calls.bounds[0].0);
    assert!(calls.bounds[1].0);
    assert_eq!(calls.bounds[1].1.arguments, program.profile.arguments);
    assert_eq!(calls.commands.len(), 3);
    let probe: &ProgramCommandRequest = &calls.commands[0];
    let mut probe_args: Vec<String> = vec![
        String::from("run"),
        String::from("--rm"),
        String::from("--network=none"),
    ];
    probe_args.extend(program.disk_weights.iter().cloned());
    probe_args.push(String::from("sha256:image-id"));
    probe_args.push(String::from("true"));
    assert_eq!(probe.args, probe_args);
    assert_eq!(probe.deadline_milliseconds, None);
    assert!(probe.capture);
    assert!(probe.allow_failure);
    let mut suite_args: Vec<String> = vec![String::from("run")];
    suite_args.extend(gate_container_arguments_of(run_id.as_str(), "suite"));
    suite_args.extend(program.bounds.suite.iter().cloned());
    suite_args.extend(fixture_root_arguments());
    suite_args.extend(suite_pwsh_arguments());
    suite_args.push(String::from("sha256:image-id"));
    assert_eq!(calls.commands[1].args, suite_args);
    assert_eq!(calls.commands[1].deadline_milliseconds, Some(7_200_000));
    assert!(!calls.commands[1].capture);
    let mut clippy_args: Vec<String> = vec![String::from("run")];
    clippy_args.extend(gate_container_arguments_of(run_id.as_str(), "clippy"));
    clippy_args.extend(program.bounds.clippy.iter().cloned());
    clippy_args.extend(clippy_toolchain_arguments("/sysroot"));
    clippy_args.extend([
        String::from("sha256:image-id"),
        String::from("/toolchain/bin/cargo"),
        String::from("clippy"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--all-targets"),
        String::from("--"),
        String::from("-D"),
        String::from("warnings"),
    ]);
    assert_eq!(calls.commands[2].args, clippy_args);
    assert_eq!(calls.clippy_crates.len(), 1);
    assert!(console.stdout.contains(&String::from(
        "The CachyOS base for this machine's CPU is docker.io/cachyos/cachyos-v4:latest"
    )));
    assert!(
        console
            .stdout
            .contains(&String::from("seccomp profile line"))
    );
    assert!(console.stdout.contains(&String::from(
        "The Clippy step runs the repository's locked Rust toolchain nightly-2026-11-16"
    )));
    let questions = program.git_questions.borrow();
    assert_eq!(questions.len(), 1);
    // The question's container starts under the suite's bounds.
    let mut question_args: Vec<String> = vec![String::from("run")];
    question_args.extend(program.bounds.suite.iter().cloned());
    question_args.extend([
        String::from("sha256:image-id"),
        String::from("git"),
        String::from("--version"),
    ]);
    assert_eq!(questions[0].args, question_args);
    assert!(questions[0].capture);
    assert!(questions[0].allow_failure);
    // The second release is the wrapper's MINIMUM_GIT_VERSION.
    let git_line_at = console
        .stdout
        .iter()
        .position(|line| return line == "GATE-GIT=2.56.1 MINIMUM_GIT_VERSION=2.56.0")
        .expect("the gate names the image's Git");
    let first_test_at = console
        .stdout
        .iter()
        .position(|line| return line.starts_with("stage pid-namespace controls:"))
        .expect("the controls' stage line");
    assert!(git_line_at < first_test_at);
    assert!(
        console
            .stdout
            .contains(&String::from("stage pid-namespace controls: 1 s, status 0"))
    );
    assert!(
        console
            .stdout
            .contains(&String::from("stage suite: 1 s, status 0"))
    );
    assert!(
        console
            .stdout
            .contains(&String::from("stage clippy: 1 s, status 0"))
    );
}

#[test]
fn a_red_pid_namespace_control_makes_the_gate_red_and_the_containers_still_run() {
    let scratch = scratch_dir("program-pid-fail");
    let program = FakeProgram {
        pid_status: 1,
        ..Default::default()
    };
    let (status, console) = run_program(&program, scratch.path());
    assert_eq!(status, 1);
    assert!(
        console
            .stdout
            .contains(&String::from("stage pid-namespace controls: 1 s, status 1"))
    );
    assert!(
        console
            .stdout
            .contains(&String::from("stage suite: 1 s, status 0"))
    );
    assert!(
        console
            .stdout
            .contains(&String::from("stage clippy: 1 s, status 0"))
    );
    assert!(console.stdout.contains(&String::from(
        "the four PID-namespace controls did not all pass, so this gate is not green"
    )));
}

#[test]
fn release_check_gate_program_with_partition_lists_and_partitions_the_suite() {
    let scratch = scratch_dir("program-partition");
    let program = FakeProgram::default();
    let list_path = scratch.path().join("rented-gate-test-list.txt");
    let list_text: String = list_path.to_string_lossy().into_owned();
    let environment = GateProgramEnvironment {
        image_tag: Some(String::from("custom-tag")),
        suite_partition: Some(String::from("hash:1/4")),
        suite_test_list_file: Some(list_text.clone()),
        run_pid_namespace_controls: true,
        run_suite: true,
        run_clippy: true,
    };
    let crate_directory: PathBuf = scratch_dir("program-partition-crate").path().join("cli");
    let mut console = RecordingConsole::new(step_clock(), 0);
    let status: i32 = run_the_gate_program(
        &program,
        &environment,
        crate_directory.as_path(),
        scratch.path(),
        &mut console,
    )
    .expect("program returns");
    assert_eq!(status, 0);
    let listed: String = std::fs::read_to_string(list_path.as_path()).expect("list file");
    assert_eq!(listed, "alpha::one\nbeta::two\n");
    let calls = program.calls.borrow();
    let suite: &ProgramCommandRequest = calls
        .commands
        .iter()
        .find(|request| {
            return request
                .args
                .iter()
                .any(|word| return word.ends_with("-suite"));
        })
        .expect("suite command");
    let image_at: usize = suite
        .args
        .iter()
        .position(|word| return word == "sha256:image-id")
        .expect("the image argument");
    let command_words: Vec<&str> = suite.args[image_at + 1..]
        .iter()
        .map(String::as_str)
        .collect();
    let mut expected: Vec<&str> = RUN_ARGUMENTS.to_vec();
    expected.extend(["--partition", "hash:1/4"]);
    assert_eq!(command_words, expected);
}

/// What:
///  a share skips the PID-namespace controls and Clippy,
///  and the beside job skips the suite.
/// Why:
///  those stages run once in the whole release check,
///  not once in every share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(calls.order).not.toContain('pid-controls-job');
///
/// ```
#[test]
fn release_check_gate_program_runs_only_the_stages_its_job_owes() {
    let scratch = scratch_dir("program-share-stages");
    let share = FakeProgram::default();
    let environment = GateProgramEnvironment {
        image_tag: Some(String::from("custom-tag")),
        suite_partition: None,
        suite_test_list_file: None,
        run_pid_namespace_controls: false,
        run_suite: true,
        run_clippy: false,
    };
    let crate_directory: PathBuf = scratch_dir("program-share-crate").path().join("cli");
    let mut console = RecordingConsole::new(step_clock(), 0);
    let status: i32 = run_the_gate_program(
        &share,
        &environment,
        crate_directory.as_path(),
        scratch.path(),
        &mut console,
    )
    .expect("program returns");
    assert_eq!(status, 0);
    let calls = share.calls.borrow();
    assert!(!calls.order.contains(&String::from("pid-controls-job")));
    assert!(!calls.order.contains(&String::from("clippy-toolchain")));
    assert!(!calls.order.contains(&String::from("clippy-job")));
    assert!(calls.order.contains(&String::from("suite-job")));
    assert!(
        !console
            .stdout
            .iter()
            .any(|line| return line.starts_with("stage pid-namespace controls:"))
    );
    assert!(
        !console
            .stdout
            .iter()
            .any(|line| return line.starts_with("stage clippy:"))
    );
    assert!(
        console
            .stdout
            .iter()
            .any(|line| return line.starts_with("stage suite:"))
    );
}

/// What:
///  the beside job runs the PID-namespace controls and Clippy and skips the suite.
/// Why:
///  no share repeats these two stages,
///  and the beside job builds no suite container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(calls.order).toContain('pid-controls-job');
/// expect(calls.order).toContain('clippy-job');
/// expect(calls.order).not.toContain('suite-job');
/// ```
#[test]
fn release_check_gate_program_without_suite_runs_controls_and_clippy() {
    let scratch = scratch_dir("program-beside-stages");
    let beside = FakeProgram::default();
    let environment = GateProgramEnvironment {
        image_tag: Some(String::from("custom-tag")),
        suite_partition: None,
        suite_test_list_file: None,
        run_pid_namespace_controls: true,
        run_suite: false,
        run_clippy: true,
    };
    let crate_directory: PathBuf = scratch_dir("program-beside-crate").path().join("cli");
    let mut console = RecordingConsole::new(step_clock(), 0);
    let status: i32 = run_the_gate_program(
        &beside,
        &environment,
        crate_directory.as_path(),
        scratch.path(),
        &mut console,
    )
    .expect("program returns");
    assert_eq!(status, 0);
    let calls = beside.calls.borrow();
    assert!(calls.order.contains(&String::from("pid-controls-job")));
    assert!(calls.order.contains(&String::from("clippy-job")));
    assert!(!calls.order.contains(&String::from("suite-job")));
    assert!(
        console
            .stdout
            .iter()
            .any(|line| return line.starts_with("stage pid-namespace controls:"))
    );
    assert!(
        console
            .stdout
            .iter()
            .any(|line| return line.starts_with("stage clippy:"))
    );
    assert!(
        !console
            .stdout
            .iter()
            .any(|line| return line.starts_with("stage suite:"))
    );
}

#[test]
fn program_stops_after_a_failed_image_build() {
    let scratch = scratch_dir("program-build-fail");
    let program = FakeProgram {
        built: BuiltImage::Failed {
            message: String::from("the build's own words"),
        },
        ..Default::default()
    };
    let (status, console) = run_program(&program, scratch.path());
    assert_eq!(status, 1);
    let calls = program.calls.borrow();
    assert_eq!(calls.order.last().map(String::as_str), Some("build-image"));
    assert!(calls.commands.is_empty());
    assert!(
        console
            .stdout
            .contains(&String::from("stage pid-namespace controls: 1 s, status 0"))
    );
    assert!(
        console.stdout.contains(&String::from(
            "stage compile: left no test image, so this gate is not green: the build's own words"
        )),
        "{:?}",
        console.stdout
    );
    for name in ["suite", "clippy"] {
        let line: String = format!(
            "stage {name}: never began, so this gate is not green: the test image was not built"
        );
        assert!(console.stdout.contains(&line), "{:?}", console.stdout);
    }
}

#[test]
fn program_drops_disk_weight_when_the_probe_fails_and_reports_it() {
    let scratch = scratch_dir("program-no-disk-weight");
    let program = FakeProgram::default();
    program.command_statuses.borrow_mut().extend([1, 0, 0]);
    let (status, console) = run_program(&program, scratch.path());
    assert_eq!(status, 0);
    assert!(console.stdout.contains(&String::from(
        "this machine's kernel has no cgroup io.weight support (CONFIG_BLK_CGROUP_IOCOST), so the gate containers run without the disk weight bound"
    )));
    let calls = program.calls.borrow();
    // The first bounds are the Git question's, asked for without the weight before anything knows whether it is taken.
    assert_eq!(calls.bounds.len(), 2);
    assert!(!calls.bounds[0].0);
    assert!(!calls.bounds[1].0);
}

#[test]
fn program_ends_one_when_clippy_fails() {
    let scratch = scratch_dir("program-clippy-fail");
    let program = FakeProgram::default();
    program.command_statuses.borrow_mut().extend([0, 0, 1]);
    let (status, console) = run_program(&program, scratch.path());
    assert_eq!(status, 1);
    assert!(
        console
            .stdout
            .contains(&String::from("stage clippy: 1 s, status 1"))
    );
}

#[test]
fn program_starts_no_test_when_the_image_does_not_say_its_git() {
    let scratch = scratch_dir("program-git-unknown");
    let program = FakeProgram {
        // A stand-in: no engine's words are claimed.
        git_answer: ProgramCommandOutcome {
            status: Some(127),
            signal: None,
            stdout: String::new(),
            stderr: String::from("stand-in: no git here\n"),
        },
        ..Default::default()
    };
    let environment = GateProgramEnvironment {
        image_tag: None,
        suite_partition: None,
        suite_test_list_file: None,
        run_pid_namespace_controls: true,
        run_suite: true,
        run_clippy: true,
    };
    let mut console = RecordingConsole::new(step_clock(), 0);
    let refusal = run_the_gate_program(
        &program,
        &environment,
        scratch_dir("program-git-unknown-crate").path(),
        scratch.path(),
        &mut console,
    )
    .expect_err("the gate refuses");
    let sentence: String = refusal.to_string();
    assert!(
        sentence.contains("The test image sha256:image-id did not say which Git release it holds, so no test in that image is started"),
        "{sentence}"
    );
    assert!(sentence.contains("status 127"), "{sentence}");
    let calls = program.calls.borrow();
    assert_eq!(calls.order.last().map(String::as_str), Some("git-question"));
    assert!(calls.commands.is_empty());
}
