//! Compare live-step signal interruption cases with the captured records.

use crate::support;
use git_policy_cli_container_tests::guest_execution_live_steps_process::LONGEST_WAIT_FOR_A_START;
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
    test_kill_process,
};
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::os::unix::process::ExitStatusExt;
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

/// Wait until one path exists,
/// or panic after a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!existsSync(path)) await sleep(20);
/// ```
fn wait_for_path(
    path: &Path,
    what: &str,
) {
    // Poll for the probe's record or stand-in pid file under a ten second deadline.
    // Why: The test sends its signal only once the child is recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await until(() => existsSync(path));
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("{what} did not appear at {}", path.display());
}

/// Wait for one probe to end under a bounded deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = await endedWithin(child, 10_000);
/// ```
fn wait_for_probe(probe: &mut Child) -> std::process::ExitStatus {
    // Poll the probe's status until it ends, killing it on timeout.
    // Why: A broken handler must fail the test instead of hanging it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await endedWithin(child, 10_000);
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    loop {
        match probe.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _killed = probe.kill();
                    panic!("the live-step probe did not end after its signal");
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("the live-step probe wait failed: {error}"),
        }
    }
}

/// Map one captured signal name to its rustix signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.constants.signals[name];
/// ```
fn signal_of_name(name: &str) -> Signal {
    // Pick the named signal from the three watched ones.
    // Why: The fixture names SIGHUP, SIGINT and SIGTERM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return constants.signals[name];
    // ```
    return match name {
        "SIGHUP" => Signal::HUP,
        "SIGINT" => Signal::INT,
        "SIGTERM" => Signal::TERM,
        other => panic!("unknown signal {other}"),
    };
}

/// Build the ending record from one exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ code: status === null ? null : status, signal });
/// ```
fn ending_value(status: std::process::ExitStatus) -> Value {
    // Use the code or the signal name, with the other field null.
    // Why: The captured ending names the signal that ended the driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { code: status.code, signal: status.signal };
    // ```
    if let Some(code) = status.code() {
        return support::object_of(vec![("code", Value::from(code)), ("signal", Value::Null)]);
    }
    let signal_name: Value = match status.signal() {
        Some(raw) if raw == Signal::HUP.as_raw() => Value::String(String::from("SIGHUP")),
        Some(raw) if raw == Signal::INT.as_raw() => Value::String(String::from("SIGINT")),
        Some(raw) if raw == Signal::TERM.as_raw() => Value::String(String::from("SIGTERM")),
        Some(raw) => Value::String(raw.to_string()),
        None => Value::Null,
    };
    return support::object_of(vec![("code", Value::Null), ("signal", signal_name)]);
}

/// Replace recorded pids in stderr with the fixture placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stderr.replaceAll(`(process group ${pid})`, `(process group <pid-1>)`).replaceAll(pid, '<pid-1>');
/// ```
fn normalized_stderr(
    stderr: &str,
    pids: &[u32],
) -> String {
    // Replace each pid and its process-group phrase in order.
    // Why: Host process numbers are the only unstable text in the stop line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, pid] of pids.entries()) text = text.replaceAll(pid, `<pid-${index + 1}>`);
    // ```
    let mut text: String = stderr.to_owned();
    for (index, pid) in pids.iter().enumerate() {
        let placeholder: String = format!("<pid-{}>", index.saturating_add(1));
        text = text.replace(
            format!("(process group {pid})").as_str(),
            format!("(process group {placeholder})").as_str(),
        );
        text = text.replace(pid.to_string().as_str(), placeholder.as_str());
    }
    return text;
}

/// Run one interrupt case against the probe binary and compare its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const driver = spawn(node, [...], { detached: true }); await until(pidFile); process.kill(-driver.pid, signal);
/// ```
fn run_interrupt_case(
    case: &Value,
    prefix: &str,
) -> Value {
    // Build the case folder, stand-ins, probe arguments and signal it once ready.
    // Why: Each case checks the stop line, ending signal, gone groups and log file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = freshCase(); ... spawnProbe(); waitReady(); signalGroup(); waitEnd(); readStderr(); checkGone();
    // ```
    let input: &Value = &case["input"];
    let signal_name: &str = support::field(input, "signal");
    let pids_mode: &str = support::field(input, "pids");
    let scratch: tempfile::TempDir = support::fresh_case(prefix);
    let case_dir: &Path = scratch.path();
    let materialized: Value = support::materialize(input, case_dir);
    let pid_file: PathBuf = case_dir.join("child.pid");
    let record_file: PathBuf = case_dir.join("record.json");
    let mut arguments: Vec<String> = vec![String::from("--mode")];
    let mut pids: Vec<u32> = Vec::new();
    if pids_mode == "none" {
        // Prepare a quick stand-in and the after-ended probe mode.
        // Why: The signal after the step ended must find no live step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeStandIn('stand-in-quick', [{ status: 0 }]); args = ['--mode', 'after-step-ended', ...];
        // ```
        let zero_answers: Value = support::materialize(
            &serde_json::from_str::<Value>("[{\"status\":0}]").expect("zero answer"),
            case_dir,
        );
        support::write_stand_in(case_dir, "stand-in-quick", &zero_answers);
        arguments.extend([
            String::from("after-step-ended"),
            String::from("--log-dir"),
            case_dir.join("logs").to_string_lossy().into_owned(),
            String::from("--log"),
            String::from("step.log"),
            String::from("--program"),
            String::from("stand-in-quick"),
            String::from("--timeout-ms"),
            String::from("7200000"),
            String::from("--record"),
            record_file.to_string_lossy().into_owned(),
        ]);
    } else {
        // Prepare one stand-in sleeper and the matching probe mode.
        // Why: One or two live groups must be stopped by the driver's signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeStandIn('stand-in-sleeper', [answer]); args = ['--mode', mode, ...];
        // ```
        let mut answer: Map<String, Value> = materialized["answer"]
            .as_object()
            .expect("answer object")
            .clone();
        answer.insert(
            String::from("write_pid_to"),
            Value::String(pid_file.to_string_lossy().into_owned()),
        );
        support::write_stand_in(
            case_dir,
            "stand-in-sleeper",
            &Value::Array(vec![Value::Object(answer)]),
        );
        if pids_mode == "one" {
            arguments.extend([
                String::from("one-step"),
                String::from("--log-dir"),
                case_dir.join("logs").to_string_lossy().into_owned(),
                String::from("--log"),
                String::from("step.log"),
                String::from("--program"),
                String::from("stand-in-sleeper"),
                String::from("--argument"),
                String::from("600"),
                String::from("--timeout-ms"),
                String::from("7200000"),
            ]);
        } else {
            arguments.extend([
                String::from("two-steps"),
                String::from("--program"),
                String::from("stand-in-sleeper"),
                String::from("--record"),
                record_file.to_string_lossy().into_owned(),
            ]);
        }
    }
    let mut probe_command: Command =
        Command::new(env!("CARGO_BIN_EXE_guest_execution_live_step_probe"));
    probe_command
        .args(arguments.as_slice())
        .env_clear()
        .envs(support::environment_for(case_dir))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: `setpgid` and error conversion are async-signal-safe; the child touches no parent memory.
    unsafe {
        probe_command.pre_exec(|| {
            rustix::process::setpgid(None, None).map_err(std::io::Error::from)?;
            return Ok(());
        });
    }
    let mut probe: Child = probe_command.spawn().expect("live-step probe starts");
    let probe_pid: u32 = probe.id();
    if pids_mode == "one" {
        wait_for_path(pid_file.as_path(), "the stand-in pid file");
        let text: String = fs::read_to_string(pid_file.as_path()).expect("pid file readable");
        pids.push(text.trim().parse::<u32>().expect("pid is a number"));
    } else if pids_mode == "two" {
        wait_for_path(record_file.as_path(), "the two-step record");
        let text: String = fs::read_to_string(record_file.as_path()).expect("record readable");
        let parsed: Vec<u32> = serde_json::from_str(text.as_str()).expect("record is a pid list");
        pids.extend(parsed);
    } else {
        wait_for_path(record_file.as_path(), "the ended marker");
    }
    for pid in pids.as_slice() {
        let Some(process_id) = Pid::from_raw(*pid as i32) else {
            panic!("the step pid {pid} has a process number");
        };
        assert!(
            test_kill_process(process_id).is_ok(),
            "the step {pid} was alive before the signal"
        );
    }
    let Some(probe_number) = Pid::from_raw(probe_pid as i32) else {
        panic!("probe has no process number");
    };
    let _sent: Result<(), rustix::io::Errno> =
        kill_process_group(probe_number, signal_of_name(signal_name));
    let status: std::process::ExitStatus = wait_for_probe(&mut probe);
    let mut stdout_text: String = String::new();
    if let Some(mut pipe) = probe.stdout.take() {
        let _read = pipe.read_to_string(&mut stdout_text);
    }
    let mut stderr_text: String = String::new();
    if let Some(mut pipe) = probe.stderr.take() {
        let _read = pipe.read_to_string(&mut stderr_text);
    }
    let mut gone: Vec<Value> = Vec::new();
    for pid in pids.as_slice() {
        let is_gone: bool = crate::support::process_is_gone(*pid);
        if !is_gone && let Some(process_id) = Pid::from_raw(*pid as i32) {
            let _killed: Result<(), rustix::io::Errno> =
                kill_process_group(process_id, Signal::KILL);
        }
        gone.push(Value::Bool(is_gone));
    }
    return support::object_of(vec![
        ("ending", ending_value(status)),
        ("stdout", Value::String(stdout_text)),
        (
            "stderr",
            Value::String(normalized_stderr(stderr_text.as_str(), pids.as_slice())),
        ),
        ("pidsGone", Value::Array(gone)),
        ("logFile", support::file_record(case_dir, "logs/step.log")),
    ]);
}

/// Send SIGINT to a probe that started a step and records it only after `pause`.
///
/// The answer is the line the probe printed,
/// the signal that ended it,
/// how long it took,
/// and whether the step was gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = spawnProbe('slow-start', pause); await until(record); process.kill(-probe.pid, 'SIGINT'); await ended(probe);
/// ```
fn interrupt_a_start(pause: Duration) -> (String, Option<i32>, Duration, bool) {
    let scratch: tempfile::TempDir = support::fresh_case("interrupt-a-start");
    let case_dir: &Path = scratch.path();
    support::write_stand_in(
        case_dir,
        "stand-in-sleeper",
        &serde_json::from_str::<Value>("[{\"status\":0,\"sleep_ms\":600000}]")
            .expect("the sleeper's answer"),
    );
    let record_file: PathBuf = case_dir.join("started.pid");
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_guest_execution_live_step_probe"));
    command
        .args(["--mode", "slow-start", "--program", "stand-in-sleeper"])
        .arg("--timeout-ms")
        .arg(pause.as_millis().to_string())
        .arg("--record")
        .arg(record_file.as_path())
        .env_clear()
        .envs(support::environment_for(case_dir))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // SAFETY: `setpgid` and error conversion are async-signal-safe; the child touches no parent memory.
    unsafe {
        command.pre_exec(|| {
            rustix::process::setpgid(None, None).map_err(std::io::Error::from)?;
            return Ok(());
        });
    }
    let mut probe: Child = command.spawn().expect("live-step probe starts");
    let step: u32 = {
        let deadline: Instant = Instant::now() + Duration::from_secs(10);
        loop {
            let text: String = fs::read_to_string(record_file.as_path()).unwrap_or_default();
            if let Ok(pid) = text.trim().parse::<u32>() {
                break pid;
            }
            assert!(Instant::now() < deadline, "the probe started its step");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let began: Instant = Instant::now();
    let probe_number: Pid = Pid::from_raw(probe.id() as i32).expect("the probe's number");
    kill_process_group(probe_number, Signal::INT).expect("the signal reaches the probe");
    let status: std::process::ExitStatus = wait_for_probe(&mut probe);
    let took: Duration = began.elapsed();
    let mut said: String = String::new();
    if let Some(mut pipe) = probe.stderr.take() {
        let _read = pipe.read_to_string(&mut said);
    }
    let gone: bool = support::process_is_gone(step);
    if !gone {
        let _killed: Result<(), rustix::io::Errno> = kill_process_group(
            Pid::from_raw(step as i32).expect("the step's number"),
            Signal::KILL,
        );
    }
    return (said, status.signal(), took, gone);
}

/// A start that does not end holds a signal only for its bound.
#[test]
fn a_start_that_never_ends_holds_a_signal_only_for_its_bound() {
    let (said, signal, took, _gone) = interrupt_a_start(LONGEST_WAIT_FOR_A_START * 10);
    assert!(
        took >= LONGEST_WAIT_FOR_A_START && took < LONGEST_WAIT_FOR_A_START * 2,
        "the wait took {took:?}: {said}"
    );
    assert!(
        said.contains("this run had no step command still running"),
        "{said}"
    );
    assert_eq!(signal, Some(Signal::INT.as_raw()));
}

/// A signal that arrives after a step started and before it is recorded still stops the step.
#[test]
fn a_signal_between_a_steps_start_and_its_record_stops_the_step() {
    let (said, signal, _took, gone) = interrupt_a_start(Duration::from_millis(1_000));
    assert!(gone, "the step went with the run: {said}");
    assert!(
        said.contains("so this run stopped every step command it had started")
            && said.contains("late step"),
        "{said}"
    );
    assert_eq!(signal, Some(Signal::INT.as_raw()));
}

#[test]
fn live_steps_interrupt_cases_match_signal_outcomes() {
    let document: Value = support::fixture("live-steps.json");
    for test_case in support::cases(&document) {
        if support::field(test_case, "operation") != "interrupt" {
            continue;
        }
        let name: &str = support::field(test_case, "name");
        let actual: Value = run_interrupt_case(test_case, name);
        assert_eq!(actual, test_case["expected"], "{name} record");
    }
}
