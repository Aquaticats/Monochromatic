//! What:
//!  Tests of the second machine's production parts on stand-in programs:
//!  the child process of the checks call,
//!  what an interrupt and a kill of the gate end,
//!  the create beside a standing machine,
//!  the scripts and the log follow.
//! Why:
//!  no test rents a machine,
//!  and each way out of the gate has to end what it started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the checks machine beside the gate', () => {});
//! ```

use monochromatic_empty_home as _;

#[path = "remote_verification_machine_support/case_paths.rs"]
mod case_paths;
#[path = "remote_verification_machine_support/scratch.rs"]
mod scratch;

use std::fs;
use std::io::{
    BufRead,
    BufReader,
    Read,
};
use std::os::unix::process::ExitStatusExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
use serde_json::Value;

use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_time_bounds::ENDED_MARK;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_create::make_the_machine_beside;
use git_policy_cli_container_tests::remote_machine_log_follow::{
    PageRead,
    follow_guest_log_with,
};
use git_policy_cli_container_tests::remote_machine_log_pages::FOLLOW_PAGE_BYTES;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use git_policy_cli_container_tests::remote_prepare_gate_scripts::{
    checks_script_beside_a_gate_of,
    gate_script_of,
    gate_script_without_checks_of,
};
use git_policy_cli_container_tests::remote_verdict_checks_machine::{
    ChecksMachineHad,
    ChecksMachineRequest,
    RunningChecks,
    commit_ran_of,
};
use git_policy_cli_container_tests::remote_verdict_checks_process::{
    ANSWER_LOG,
    ChecksCallBounds,
    ChecksProcess,
    HAD_MARKER,
    checks_machine_file_of,
    this_running_program,
    write_checks_machine_file,
};
use git_policy_cli_container_tests::rented_commit_source::RentedFetchedCommit;

use case_paths::CasePaths;
use scratch::scratch_dir;

/// The name of a case's second machine.
const NAME: &str = "zb-r1-checks";

/// Short bounds for a case whose stand-in ends at once or never.
fn bounds(
    had: u64,
    ended: u64,
    stopping: u64,
) -> ChecksCallBounds {
    return ChecksCallBounds {
        had: Duration::from_millis(had),
        ended: Duration::from_millis(ended),
        stopping: Duration::from_millis(stopping),
    };
}

/// A checks call that is a shell script.
fn request(
    log_dir: &Path,
    script: String,
) -> ChecksMachineRequest {
    return ChecksMachineRequest {
        name: String::from(NAME),
        log_dir: log_dir.to_string_lossy().into_owned(),
        words: vec![String::from("-c"), script],
    };
}

fn start(
    log_dir: &Path,
    script: String,
    limits: ChecksCallBounds,
) -> ChecksProcess {
    return ChecksProcess::start(Path::new("/bin/sh"), &request(log_dir, script), limits)
        .expect("the stand-in call starts");
}

fn file_of(
    log_dir: &Path,
    kind: &str,
) -> PathBuf {
    return checks_machine_file_of(&log_dir.to_string_lossy(), NAME, kind);
}

/// A script that says it runs,
/// then waits,
/// and writes a file when it is told to end.
/// Its wait ends by itself after a minute,
/// so a case that fails to end it leaves nothing running.
fn waiting_script(
    log_dir: &Path,
    on_term: &str,
) -> String {
    return format!(
        "trap '{on_term}' TERM; : > '{}'; i=0; while [ $i -lt 600 ]; do i=$((i+1)); /bin/sleep 0.1; done",
        file_of(log_dir, HAD_MARKER).display()
    );
}

#[test]
fn a_call_hands_back_its_status_its_whole_output_and_its_answer() {
    let dir = scratch_dir("checks-call-");
    let script = format!(
        ": > '{}'; echo out; echo err >&2; printf answer > '{}'; exit 1",
        file_of(dir.path(), HAD_MARKER).display(),
        file_of(dir.path(), ANSWER_LOG).display()
    );
    let mut call = start(dir.path(), script, bounds(20_000, 20_000, 5_000));
    assert_eq!(call.wait_until_the_machine_is_had(), ChecksMachineHad::Had);
    let end = call.wait_until_ended();
    assert_eq!(end.status, Some(1));
    assert_eq!(end.output, "out\nerr\n");
    assert_eq!(end.answer.as_deref(), Some("answer"));
}

#[test]
fn an_earlier_calls_marker_and_answer_never_answer_for_this_one() {
    let dir = scratch_dir("checks-stale-");
    let log_dir: String = dir.path().to_string_lossy().into_owned();
    write_checks_machine_file(&log_dir, NAME, HAD_MARKER, "").expect("stale marker");
    write_checks_machine_file(&log_dir, NAME, ANSWER_LOG, "stale").expect("stale answer");
    let mut call = start(
        dir.path(),
        String::from("exit 3"),
        bounds(20_000, 20_000, 5_000),
    );
    let had = call.wait_until_the_machine_is_had();
    assert!(matches!(had, ChecksMachineHad::NotHad { .. }), "{had:?}");
    assert_eq!(call.wait_until_ended().answer, None);
}

#[test]
fn a_call_that_makes_no_machine_within_its_bound_is_not_had() {
    let dir = scratch_dir("checks-slow-");
    let mut call = start(
        dir.path(),
        String::from("/bin/sleep 30"),
        bounds(300, 20_000, 5_000),
    );
    let had = call.wait_until_the_machine_is_had();
    assert!(matches!(had, ChecksMachineHad::NotHad { .. }), "{had:?}");
    call.stop();
}

#[test]
fn a_call_past_its_bound_is_told_to_end_and_given_the_time_to() {
    let dir = scratch_dir("checks-overdue-");
    let ended = dir.path().join("ended");
    let script = waiting_script(dir.path(), &format!(": > \"{}\"; exit 7", ended.display()));
    let mut call = start(dir.path(), script, bounds(20_000, 1_000, 20_000));
    assert_eq!(call.wait_until_the_machine_is_had(), ChecksMachineHad::Had);
    let end = call.wait_until_ended();
    assert!(ended.exists(), "the call was told to end");
    assert_eq!(end.status, None);
}

#[test]
fn a_call_that_ignores_being_told_is_killed() {
    let dir = scratch_dir("checks-deaf-");
    let script = waiting_script(dir.path(), "");
    let mut call = start(dir.path(), script, bounds(20_000, 20_000, 500));
    assert_eq!(call.wait_until_the_machine_is_had(), ChecksMachineHad::Had);
    let started = Instant::now();
    call.stop();
    assert!(started.elapsed() < Duration::from_secs(20));
    assert_eq!(call.wait_until_ended().status, None);
}

#[test]
fn a_dropped_call_is_told_to_end() {
    let dir = scratch_dir("checks-dropped-");
    let ended = dir.path().join("ended");
    let script = waiting_script(dir.path(), &format!(": > \"{}\"; exit 0", ended.display()));
    let mut call = start(dir.path(), script, bounds(20_000, 20_000, 20_000));
    assert_eq!(call.wait_until_the_machine_is_had(), ChecksMachineHad::Had);
    drop(call);
    assert!(ended.exists(), "drop told the call to end");
}

/// Run the probe as a gate,
/// send it SIGTERM and answer its status,
/// what it said and what the stand-in programs were asked.
fn interrupted_gate(keep_machine: bool) -> (std::process::ExitStatus, String, String, bool) {
    // The listing names both machines,
    // so each destroy step runs.
    let listing: Value = serde_json::from_str(
        r#"{"answers": {"mvm": [{"stdout": "zb-r1 running\nzb-r1-checks running\n"}]}}"#,
    )
    .expect("the answers are JSON");
    let paths: CasePaths = CasePaths::new("interrupted-gate-", &listing);
    let ended: PathBuf = paths.root.path().join("checks-ended");
    let marker: PathBuf = checks_machine_file_of(&paths.logs.to_string_lossy(), NAME, HAD_MARKER);
    let checks_script: String = format!(
        "trap ': > \"{}\"; exit 0' TERM; : > '{}'; i=0; while [ $i -lt 600 ]; do i=$((i+1)); /bin/sleep 0.1; done",
        ended.display(),
        marker.display()
    );
    let mut command = Command::new(env!("CARGO_BIN_EXE_remote_verification_machine_probe"));
    command.args([
        "interrupt-gate",
        "--name",
        "zb-r1",
        "--backend",
        "libvirt",
        "--log-dir",
        paths.logs.to_string_lossy().as_ref(),
        "--checks-script",
        checks_script.as_str(),
    ]);
    if keep_machine {
        command.arg("--keep-machine");
    }
    command.env_clear();
    command.env("PATH", &paths.bin);
    command.env("HOME", paths.root.path().join("home"));
    command.env("GUEST_EXECUTION_STANDIN_DIR", paths.root.path());
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("probe starts");
    let mut line = String::new();
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout pipe"));
    stdout.read_line(&mut line).expect("probe says it is ready");
    assert_eq!(line, "ready\n");
    let pid = Pid::from_raw(i32::try_from(child.id()).expect("pid fits")).expect("positive");
    kill_process(pid, Signal::TERM).expect("the signal reaches the probe");
    let mut said = String::new();
    child
        .stderr
        .take()
        .expect("stderr pipe")
        .read_to_string(&mut said)
        .expect("stderr reads");
    let status = child.wait().expect("probe ends");
    let calls = fs::read_to_string(paths.root.path().join("standin-calls.jsonl"))
        .expect("the stand-ins were asked");
    return (status, said, calls, ended.exists());
}

/// The stand-in calls that ran the destroy step on one machine.
fn destroys_of(
    calls: &str,
    name: &str,
) -> usize {
    return calls
        .lines()
        .filter(|line| {
            return line.contains("\"destroy\"")
                && line.contains(&format!("\"--name\",\"{name}\""));
        })
        .count();
}

#[test]
fn an_interrupted_gate_destroys_its_machine_ends_the_checks_call_and_destroys_that_machine() {
    let (status, said, calls, checks_ended) = interrupted_gate(false);
    assert_eq!(status.signal(), Some(Signal::TERM.as_raw()), "{said}");
    assert!(checks_ended, "the checks call was told to end: {said}");
    assert_eq!(destroys_of(&calls, "zb-r1"), 1, "{calls}\n{said}");
    assert_eq!(destroys_of(&calls, "zb-r1-checks"), 1, "{calls}\n{said}");
}

#[test]
fn an_interrupted_gate_that_keeps_its_machine_still_ends_the_second_one() {
    let (_status, said, calls, checks_ended) = interrupted_gate(true);
    assert!(checks_ended, "{said}");
    assert_eq!(destroys_of(&calls, "zb-r1"), 0, "{calls}");
    assert_eq!(destroys_of(&calls, "zb-r1-checks"), 1, "{calls}\n{said}");
}

#[test]
fn a_killed_gate_leaves_its_checks_call_to_destroy_its_machine() {
    // The call creates its machine without a listing of its own,
    // and the create takes long enough for the gate to be killed in it.
    // Every listing after that names both machines, as a provider's does.
    let answers: Value = serde_json::from_str(
        r#"{"answers": {
            "mvm": [{"stdout": "zb-r1 running\nzb-r1-checks running\n"}],
            "node": [{"sleep_ms": 3000}, {}]
        }}"#,
    )
    .expect("the answers are JSON");
    let paths: CasePaths = CasePaths::new("killed-gate-", &answers);
    let calls_path: PathBuf = paths.root.path().join("standin-calls.jsonl");
    // A shell stands in for the gate: it starts the real checks call and waits for it.
    let mut command = Command::new("/bin/sh");
    command.args([
        "-c",
        "\"$0\" \"$@\" & wait",
        env!("CARGO_BIN_EXE_run_remote_gate"),
        "--prefix",
        "zb-",
        "--backend",
        "libvirt",
        "--beside-gate",
        "zb-r1",
        "--commit",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "--remote-url",
        "https://example.invalid/repo.git",
        "checks",
        "zb-r1-checks",
    ]);
    command.env_clear();
    command.env("PATH", &paths.bin);
    command.env("HOME", paths.root.path().join("home"));
    command.env("GUEST_EXECUTION_STANDIN_DIR", paths.root.path());
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut gate = command.spawn().expect("the stand-in gate starts");
    let creating = Instant::now();
    while !fs::read_to_string(&calls_path)
        .unwrap_or_default()
        .contains("\"create\"")
    {
        assert!(
            creating.elapsed() < Duration::from_secs(20),
            "no create was asked for"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    gate.kill().expect("the stand-in gate is killed");
    let _ended = gate.wait();
    let killed = Instant::now();
    loop {
        let calls = fs::read_to_string(&calls_path).unwrap_or_default();
        if destroys_of(&calls, "zb-r1-checks") == 1 {
            assert_eq!(destroys_of(&calls, "zb-r1"), 0, "{calls}");
            return;
        }
        assert!(
            killed.elapsed() < Duration::from_secs(30),
            "no destroy followed: {calls}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// A runner whose listing names the given machines.
struct Listing {
    names: &'static str,
    asked: Vec<String>,
}

impl RemoteMachineProgramRunner for Listing {
    fn run_command(
        &mut self,
        program: &str,
        _args: &[String],
        _timeout: i64,
    ) -> CommandOutcome {
        self.asked.push(program.to_owned());
        return CommandOutcome {
            status: 0,
            stdout: String::from(self.names),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }
}

fn create_beside(
    listed: &'static str,
    beside: Option<&str>,
) -> (bool, Vec<String>) {
    let backend = resolve_guest_backend(Some("libvirt"), None).expect("backend");
    let chosen = GuestFacts {
        name: String::from(NAME),
        log_dir: String::from("/nonexistent"),
    };
    let mut runner = Listing {
        names: listed,
        asked: Vec::new(),
    };
    let made = make_the_machine_beside(
        &mut runner,
        &chosen,
        &backend,
        Some(&[]),
        beside,
        &mut |_line| {},
    );
    return (made.is_ok(), runner.asked);
}

#[test]
fn a_checks_machine_is_made_beside_the_named_gate_machine_and_beside_no_other() {
    let (made, asked) = create_beside("zb-r1 running\n", Some("zb-r1"));
    assert!(made);
    assert_eq!(asked, vec!["mvm", "node"], "it was created");
    assert!(!create_beside("zb-r1 running\n", None).0);
    assert!(!create_beside("zb-r1 running\nzb-r9 running\n", Some("zb-r1")).0);
}

#[test]
fn a_gate_script_without_checks_is_the_gate_script_less_its_check_lines() {
    let with = gate_script_of("subject.tar.gz", 900, None);
    let without = gate_script_without_checks_of("subject.tar.gz", None);
    assert!(with.contains("( set -o pipefail"));
    assert!(!without.contains("( set -o pipefail"));
    assert!(!without.contains("rented-checks.log"), "{without}");
    for line in without.lines() {
        assert!(with.contains(line), "{line}");
    }
    assert!(without.contains("run_remote_verification_program"));
    assert!(without.ends_with("exit \"$gate_status\"\n"));
}

/// A local build replaced the program's file while a gate ran,
/// and the gate could not start itself for the second machine.
/// The test copies its own program,
/// and the copy deletes its file before it starts itself.
#[test]
fn a_program_whose_file_was_replaced_still_starts_itself() {
    const THE_COPY: &str = "CHECKS_CALL_OF_A_PROGRAM_WITHOUT_ITS_FILE";
    if let Some(own_file) = std::env::var_os(THE_COPY) {
        std::fs::remove_file(own_file).expect("the copy's file goes");
        let started = std::process::Command::new(this_running_program().expect("the program"))
            .arg("--list")
            .env_remove(THE_COPY)
            .output()
            .expect("a program without its file starts itself");
        assert!(started.status.success());
        return;
    }
    let folder = scratch_dir("checks-call-without-its-file-");
    let copy: PathBuf = folder.path().join("the-copy");
    std::fs::copy(std::env::current_exe().expect("this test program"), &copy).expect("a copy");
    let ran = std::process::Command::new(&copy)
        .args([
            "--exact",
            "a_program_whose_file_was_replaced_still_starts_itself",
        ])
        .env(THE_COPY, &copy)
        .output()
        .expect("the copy runs");
    assert!(!copy.exists(), "the copy ran and deleted its file");
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(ran.stdout.as_slice())
    );
}

/// The gate program runs as root and makes its build contexts in a folder where a check run by the account makes its own.
/// In the gates of 2026-12-24 root came first and the account could not write there.
#[test]
fn the_account_makes_the_folder_of_the_build_contexts_before_the_program_of_root_runs() {
    let account: String =
        git_policy_cli_container_tests::remote_prepare_gate_script_words::line_as_the_account("");
    let folder: &str =
        git_policy_cli_container_tests::image_retention_scratch::NATIVE_SCRATCH_RELATIVE_PATH;
    for script in [
        gate_script_of("subject.tar.gz", 900, None),
        gate_script_without_checks_of("subject.tar.gz", None),
    ] {
        let lines: Vec<&str> = script.lines().collect();
        let made: usize = lines
            .iter()
            .position(|line| return line.ends_with(folder))
            .expect("the folder is made");
        assert!(lines[made].contains(account.trim_end()), "{}", lines[made]);
        let first_of_root: usize = lines
            .iter()
            .position(|line| {
                return line.contains("run_remote_verification_program")
                    && !line.contains(account.trim_end());
            })
            .expect("the gate program");
        assert!(made < first_of_root);
        if let Some(checks) = lines
            .iter()
            .position(|line| return line.contains("( set -o pipefail"))
        {
            assert!(made < checks);
        }
    }
}

#[test]
fn the_checks_beside_a_gate_get_what_the_gates_script_gave_them_and_name_their_commit() {
    let commit = "c".repeat(40);
    let fetched = RentedFetchedCommit {
        commit: commit.clone(),
        remote_url: String::from("https://example.invalid/repo.git"),
    };
    let script = checks_script_beside_a_gate_of("subject.tar.gz", 900, Some(&fetched));
    let gate = gate_script_of("subject.tar.gz", 900, Some(&fetched));
    for start_of_line in ["export CARGO_HOME=", "export RUSTUP_HOME=", "ulimit -n "] {
        let line = gate
            .lines()
            .find(|line| return line.starts_with(start_of_line))
            .expect("the gate script has it");
        assert!(script.lines().any(|other| return other == line), "{line}");
    }
    assert!(script.contains("cli.fuzz/Cargo.toml"));
    let line = script
        .lines()
        .find(|line| return line.contains("CHECKS-COMMIT:"))
        .expect("the script names its commit");
    let emptied = script
        .find("rented-checks.log\nchecks_process")
        .expect("the log is emptied");
    assert!(
        emptied < script.find(line).expect("line stands"),
        "named after the log is emptied"
    );
    // The line itself,
    // run with a stand-in Git,
    // writes what the gate reads.
    let dir = scratch_dir("commit-line-");
    let log = dir.path().join("checks.log");
    let run = format!(
        "runuser() {{ shift 3; \"$@\"; }}; git() {{ echo {commit}; }}; {}",
        line.replace(
            "/home/ubuntu/git-policy-cli-rented/rented-checks.log",
            &log.to_string_lossy()
        )
    );
    let status = Command::new("bash")
        .args(["-c", &run])
        .status()
        .expect("bash runs");
    assert!(status.success());
    let written = fs::read_to_string(&log).expect("the line wrote");
    assert_eq!(commit_ran_of(&written), Some(commit.as_str()));
}

#[test]
fn a_full_page_of_the_log_is_followed_by_the_next_at_once() {
    let full = format!(
        "{}\n",
        "a".repeat(usize::try_from(FOLLOW_PAGE_BYTES).expect("fits"))
    );
    let mut pages = vec![full, String::from("short\n"), format!("{ENDED_MARK}0\n")].into_iter();
    let mut waits: usize = 0;
    let status = follow_guest_log_with(
        "mvm-zh-r1",
        "log",
        1_000_000,
        &mut |_text| {},
        false,
        &mut |_from| return PageRead::of_text(pages.next().expect("a page")),
        &mut || return 0,
        &mut |_milliseconds| waits += 1,
    );
    assert_eq!(status, Ok(0));
    assert_eq!(waits, 1, "only the short page is waited after");
}
