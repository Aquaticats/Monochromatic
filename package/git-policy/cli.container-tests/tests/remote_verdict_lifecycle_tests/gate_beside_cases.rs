//! What:
//!  Tests of the gate whose package checks run on a machine of their own,
//!  on the stand-in machine and the stand-in checks call.
//! Why:
//!  no test rents a machine;
//!  each way the second machine can fail has to leave the gate red and both machines ended.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the gate with a second machine', () => {});
//! ```

use std::path::PathBuf;

use git_policy_cli_container_tests::remote_ready_program_build::ReadyProgram;
use git_policy_cli_container_tests::remote_verdict_checks_machine::{
    ChecksCallEnd,
    ChecksMachineHad,
    take_beside_gate_words,
};
use git_policy_cli_container_tests::remote_verdict_checks_process::{
    ANSWER_LOG,
    HAD_MARKER,
    checks_machine_file_of,
};
use git_policy_cli_container_tests::remote_verdict_gate::remote_gate_main;
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};
use git_policy_cli_container_tests::rented_options_command_line::rented_gate_options_of;
use tempfile::TempDir;

use crate::remote_verdict_gate_fixtures::{
    call_of,
    checks_log_of,
    gate_log_of,
    machine_with_files,
    push_source,
};
use crate::remote_verdict_support::{
    FakeChecks,
    FakeMachine,
    RecordingConsole,
    scratch_dir,
};

/// The commit both machines of a case are held to.
const COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// Another commit than that one.
const OTHER_COMMIT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// The remote a case's commit is fetched from.
const REMOTE: &str = "https://example.invalid/repo.git";

fn fetched() -> Option<RentedCommitSource> {
    return Some(RentedCommitSource::Fetch {
        fetched: RentedFetchedCommit {
            commit: String::from(COMMIT),
            remote_url: String::from(REMOTE),
        },
    });
}

fn answer_of(
    commit: &str,
    statuses: [i32; 2],
) -> String {
    return format!(
        "1796091000 CHECKS-COMMIT: {commit}\n{}",
        checks_log_of(statuses)
    );
}

fn second_machine(
    status: Option<i32>,
    answer: Option<String>,
) -> FakeChecks {
    return FakeChecks {
        had: ChecksMachineHad::Had,
        end: ChecksCallEnd {
            status,
            output: String::from("the checks' own output\n"),
            answer,
        },
    };
}

struct Ran {
    status: Result<i32, String>,
    console: RecordingConsole,
    _scratch: TempDir,
    log_dir: PathBuf,
}

impl Ran {
    fn said(&self) -> String {
        return [
            self.console.stdout.join("\n"),
            self.console.stderr.join("\n"),
        ]
        .join("\n");
    }
}

fn run(
    machine: &FakeMachine,
    argv: &[&str],
    source: Option<RentedCommitSource>,
) -> Ran {
    let scratch: TempDir = scratch_dir("gate-beside");
    let log_dir: PathBuf = scratch.path().join("logs");
    let mut words: Vec<&str> = vec!["--prefix", "zb-", "--backend", "libvirt"];
    words.extend_from_slice(argv);
    let call = call_of(&words, scratch.path().join("root"), log_dir.clone(), source);
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status =
        remote_gate_main(machine, &call, &mut console).map_err(|error| return error.to_string());
    return Ran {
        status,
        console,
        _scratch: scratch,
        log_dir,
    };
}

fn gate_machine(checks: Result<FakeChecks, String>) -> FakeMachine {
    let mut machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    machine.checks = checks;
    return machine;
}

fn destroyed(machine: &FakeMachine) -> Vec<String> {
    return machine
        .calls
        .borrow()
        .gate_machine_destroys
        .iter()
        .map(|(chosen, _)| return chosen.name.clone())
        .collect();
}

fn script_kinds(machine: &FakeMachine) -> Vec<&'static str> {
    return machine
        .calls
        .borrow()
        .scripts
        .iter()
        .map(|call| return call.kind)
        .collect();
}

fn position(
    machine: &FakeMachine,
    step: &str,
) -> usize {
    return machine
        .calls
        .borrow()
        .order
        .iter()
        .position(|done| return done == step)
        .unwrap_or_else(|| panic!("{step} never ran"));
}

#[test]
fn a_green_gate_runs_its_checks_on_a_second_machine_and_ends_both() {
    let machine = gate_machine(Ok(second_machine(Some(0), Some(answer_of(COMMIT, [0, 0])))));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(0), "{}", ran.said());
    assert_eq!(script_kinds(&machine), vec!["gate-without-checks"]);
    assert_eq!(destroyed(&machine), vec!["zb-r1", "zb-r1-checks"]);
    assert!(position(&machine, "start-checks") < position(&machine, "prepare-machine"));
    assert!(position(&machine, "checks-had") < position(&machine, "gate-script-without-checks"));
    assert!(position(&machine, "destroy-gate-machine") < position(&machine, "checks-ended"));
    let calls = machine.calls.borrow();
    assert_eq!(
        calls.checks_ended_on_interrupt,
        vec![(String::from("zb-r1-checks"), Some(4321))]
    );
    assert_eq!(calls.destroys_on_interrupt, vec![false]);
    assert!(
        !calls.host_commands.iter().any(|request| {
            return request
                .args
                .iter()
                .any(|word| return word.ends_with("rented-checks.log"));
        }),
        "the gate machine holds no checks log to copy"
    );
    assert!(
        ran.said()
            .contains("checks machine: the checks' own output")
    );
    assert!(ran.said().contains("check test.unit: exit 0"));
}

#[test]
fn a_built_program_is_copied_before_the_gate_waits_for_the_checks_machine() {
    let mut machine = gate_machine(Ok(second_machine(Some(0), Some(answer_of(COMMIT, [0, 0])))));
    machine.program = ReadyProgram::Built {
        path: PathBuf::from("/made-up/program"),
        build_seconds: 3,
    };
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(0), "{}", ran.said());
    assert!(
        position(&machine, "program-built") < position(&machine, "checks-had"),
        "the copy ended before the wait for the checks machine"
    );
    let calls = machine.calls.borrow();
    let push = calls
        .order
        .iter()
        .position(|done| return done == "host-command")
        .expect("the program is pushed");
    let had = calls
        .order
        .iter()
        .position(|done| return done == "checks-had")
        .expect("the checks machine is waited for");
    assert!(push < had, "{:?}", calls.order);
}

#[test]
fn the_checks_call_is_asked_for_with_the_gates_own_words_and_commit() {
    let machine = gate_machine(Ok(second_machine(Some(0), Some(answer_of(COMMIT, [0, 0])))));
    let _ran = run(
        &machine,
        &[
            "--keep-machine",
            "--checks-deadline-seconds",
            "900",
            "zb-r1",
        ],
        fetched(),
    );
    let calls = machine.calls.borrow();
    let request = &calls.checks_requests[0];
    assert_eq!(request.name, "zb-r1-checks");
    let (rest, beside) = take_beside_gate_words(&request.words).expect("the words are whole");
    let gate = beside.expect("the call runs beside a gate");
    assert_eq!(
        (gate.gate_machine.as_str(), gate.commit.as_str()),
        ("zb-r1", COMMIT)
    );
    assert_eq!(gate.remote_url, REMOTE);
    let options = rented_gate_options_of(&rest).expect("the step's words are accepted");
    assert_eq!(options.name, "zb-r1-checks");
    assert_eq!(options.checks_deadline_seconds, 900.0);
    assert!(
        !options.keep_machine,
        "the second machine ends with its checks"
    );
    assert_eq!(calls.destroys_on_interrupt, vec![true]);
}

#[test]
fn a_red_check_on_the_second_machine_makes_the_gate_red() {
    let machine = gate_machine(Ok(second_machine(Some(1), Some(answer_of(COMMIT, [1, 0])))));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(1));
    assert!(
        ran.said()
            .contains("check test.unit: exit 1, so this gate is not green")
    );
}

#[test]
fn a_second_machine_that_went_away_makes_the_gate_red_with_a_sentence() {
    let machine = gate_machine(Ok(second_machine(Some(1), None)));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(1));
    assert!(
        ran.said().contains("never ran to an answer"),
        "{}",
        ran.said()
    );
    assert!(ran.said().contains("may have gone away"));
    assert_eq!(destroyed(&machine), vec!["zb-r1", "zb-r1-checks"]);
}

#[test]
fn checks_of_another_commit_make_the_gate_red_with_a_sentence() {
    let machine = gate_machine(Ok(second_machine(
        Some(0),
        Some(answer_of(OTHER_COMMIT, [0, 0])),
    )));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(1));
    assert!(
        ran.said()
            .contains(&format!("ran on commit {OTHER_COMMIT}")),
        "{}",
        ran.said()
    );
}

#[test]
fn checks_that_name_no_commit_make_the_gate_red() {
    let machine = gate_machine(Ok(second_machine(Some(0), Some(checks_log_of([0, 0])))));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(1));
    assert!(ran.said().contains("names no commit"), "{}", ran.said());
}

#[test]
fn a_checks_call_that_ended_nonzero_is_red_though_every_mark_reads_zero() {
    let machine = gate_machine(Ok(second_machine(Some(1), Some(answer_of(COMMIT, [0, 0])))));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(1));
}

#[test]
fn a_second_machine_that_cannot_be_started_keeps_the_checks_on_the_gate_machine_and_says_so() {
    let machine = gate_machine(Err(String::from("no quota")));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(0), "{}", ran.said());
    assert_eq!(script_kinds(&machine), vec!["gate"]);
    assert!(
        ran.said()
            .contains("cannot be had (no quota), so the checks run beside the containers")
    );
}

#[test]
fn a_second_machine_that_is_never_made_keeps_the_checks_on_the_gate_machine_and_is_swept() {
    let mut plan = second_machine(Some(1), None);
    plan.had = ChecksMachineHad::NotHad {
        reason: String::from("the provider refused"),
    };
    let machine = gate_machine(Ok(plan));
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(0), "{}", ran.said());
    assert_eq!(script_kinds(&machine), vec!["gate"]);
    assert!(ran.said().contains("cannot be had (the provider refused)"));
    assert_eq!(destroyed(&machine), vec!["zb-r1-checks", "zb-r1"]);
    assert!(position(&machine, "checks-stopped") < position(&machine, "gate-script"));
}

#[test]
fn a_call_with_no_commit_to_fetch_asks_for_no_second_machine_and_says_so() {
    let machine = gate_machine(Ok(second_machine(Some(0), None)));
    let ran = run(&machine, &["zb-r1"], push_source());
    assert_eq!(ran.status, Ok(0), "{}", ran.said());
    assert!(machine.calls.borrow().checks_requests.is_empty());
    assert!(ran.said().contains("no second machine"));
}

#[test]
fn a_gate_that_cannot_fetch_its_commit_ends_the_second_machine_before_it_goes_on() {
    let mut machine = gate_machine(Ok(second_machine(Some(0), None)));
    machine.fetch_ok = false;
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(0), "{}", ran.said());
    assert_eq!(script_kinds(&machine), vec!["gate"]);
    assert_eq!(destroyed(&machine), vec!["zb-r1-checks", "zb-r1"]);
    assert!(position(&machine, "checks-stopped") < position(&machine, "gate-script"));
}

#[test]
fn a_gate_that_fails_on_its_machine_ends_both() {
    let mut machine = gate_machine(Ok(second_machine(Some(0), None)));
    machine.prepare_fails = true;
    let ran = run(&machine, &["zb-r1"], fetched());
    assert!(ran.status.is_err());
    assert!(position(&machine, "checks-stopped") < position(&machine, "destroy-gate-machine"));
    assert_eq!(destroyed(&machine), vec!["zb-r1-checks", "zb-r1"]);
}

#[test]
fn a_gate_whose_logs_cannot_be_copied_still_waits_for_its_checks_and_ends_their_machine() {
    let mut machine = gate_machine(Ok(second_machine(Some(0), Some(answer_of(COMMIT, [0, 0])))));
    machine.pull_status = Some(1);
    let ran = run(&machine, &["zb-r1"], fetched());
    assert_eq!(ran.status, Ok(1));
    assert_eq!(destroyed(&machine), vec!["zb-r1-checks"]);
}

fn beside_words<'words>() -> Vec<&'words str> {
    return vec![
        "--beside-gate",
        "zb-r1",
        "--commit",
        COMMIT,
        "--remote-url",
        REMOTE,
        "checks",
        "zb-r1-checks",
    ];
}

#[test]
fn a_call_beside_a_gate_makes_its_machine_beside_it_writes_its_answer_whole_and_destroys_it() {
    let machine = gate_machine(Err(String::new()));
    let ran = run(&machine, &beside_words(), None);
    assert_eq!(ran.status, Ok(0), "{}", ran.said());
    assert_eq!(script_kinds(&machine), vec!["checks-beside-a-gate"]);
    let calls = machine.calls.borrow();
    assert_eq!(calls.checks_creates[0].1, "zb-r1");
    assert!(calls.creates.is_empty());
    let log_dir: String = ran.log_dir.to_string_lossy().into_owned();
    assert!(checks_machine_file_of(&log_dir, "zb-r1-checks", HAD_MARKER).exists());
    let answer =
        std::fs::read_to_string(checks_machine_file_of(&log_dir, "zb-r1-checks", ANSWER_LOG))
            .expect("the answer is written");
    assert_eq!(answer, checks_log_of([0, 0]));
    drop(calls);
    assert_eq!(destroyed(&machine), vec!["zb-r1-checks"]);
}

#[test]
fn a_call_beside_a_gate_names_each_step_of_its_machine_with_its_seconds() {
    let mut machine = gate_machine(Err(String::new()));
    machine.pull_files.insert(
        String::from("rented-timeline.log"),
        String::from("1796091000 step-began commit-fetch\n1796091100 step-ended commit-fetch 0\n"),
    );
    let ran = run(&machine, &beside_words(), None);
    assert!(
        ran.console
            .stdout
            .iter()
            .any(|said| return said
                == "step commit-fetch: 100 s, status 0, from second 0 to second 100"),
        "{}",
        ran.said()
    );
}

#[test]
fn a_call_beside_a_gate_destroys_its_machine_though_its_log_cannot_be_copied() {
    let mut machine = gate_machine(Err(String::new()));
    machine.pull_status = Some(1);
    let ran = run(&machine, &beside_words(), None);
    assert_eq!(ran.status, Ok(1));
    assert_eq!(destroyed(&machine), vec!["zb-r1-checks"]);
}

#[test]
fn a_call_beside_a_gate_that_cannot_fetch_the_commit_runs_no_check_and_pushes_nothing() {
    let mut machine = gate_machine(Err(String::new()));
    machine.fetch_ok = false;
    let ran = run(&machine, &beside_words(), None);
    assert!(ran.status.is_err(), "{}", ran.said());
    assert!(machine.calls.borrow().pushes.is_empty());
    assert!(script_kinds(&machine).is_empty());
    assert_eq!(destroyed(&machine), vec!["zb-r1-checks"]);
}

#[test]
fn a_call_beside_a_gate_takes_only_the_machine_named_after_it() {
    let machine = gate_machine(Err(String::new()));
    let mut words = beside_words();
    let _taken = words.pop();
    words.push("zb-r2");
    let ran = run(&machine, &words, None);
    assert!(ran.status.is_err());
    assert!(machine.calls.borrow().order.is_empty());
}
