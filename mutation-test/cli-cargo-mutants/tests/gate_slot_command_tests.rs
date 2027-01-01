//! What:
//!  Replays the captured niced-command and signal-forwarding outcomes through the CLI.
//! Why:
//!  The gate must return command statuses and forward termination to the whole process group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await runNicedCommand({ command })).toBe(expected);
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_fixture_load.rs"]
mod gate_slot_fixture_load;
#[path = "gate_slot_support/gate_slot_fixture_strings.rs"]
mod gate_slot_fixture_strings;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_command::run_niced_command;
use rustix::process::{
    Pid,
    Signal,
    getpriority_process,
    kill_process,
    setpriority_process,
    test_kill_process,
};
use serde_json::Value;
use std::io::{
    BufRead,
    BufReader,
};
use std::os::unix::process::ExitStatusExt;
use std::process::{
    Child,
    Command,
    Stdio,
};
use tempfile::TempDir;
use tokio::time::{
    Duration,
    sleep,
};

/// Spawns the real gate CLI around one command.
fn spawn_gate(
    root: &TempDir,
    command: &[String],
) -> Child {
    let root_text: String = root.path().to_string_lossy().into_owned();
    return Command::new(env!("CARGO_BIN_EXE_gate_slot"))
        .args(["--slot-count", "1", "--lock-dir", root_text.as_str(), "--"])
        .args(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("gate CLI starts");
}

/// Reads the first output line from a spawned gate.
fn first_line(child: &mut Child) -> String {
    let stdout = child.stdout.take().expect("gate stdout pipe");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let _read = reader.read_line(&mut line);
    return line.trim().to_string();
}

/// Tells whether a process with this id still exists.
fn process_alive(pid: u64) -> bool {
    let named = i32::try_from(pid).ok().and_then(Pid::from_raw);
    let Some(process) = named else {
        return false;
    };
    return match test_kill_process(process) {
        Ok(()) => true,
        Err(rustix::io::Errno::SRCH) => false,
        Err(_) => true,
    };
}

/// Sends one signal to a named process.
fn signal_process(
    pid: u64,
    signal: Signal,
) {
    let named = i32::try_from(pid).ok().and_then(Pid::from_raw);
    if let Some(process) = named {
        let _sent = kill_process(process, signal);
    }
}

/// Checks one runNicedCommand fixture row directly.
async fn check_niced_row(row: &Value) {
    let id: &str = gate_slot_fixture_load::text(row, "id");
    let command: Vec<String> = gate_slot_fixture_strings::strings(&row["command"]);
    let expected_status: i32 = row["expected"]["value"]
        .as_i64()
        .expect("expected status is a number")
        .try_into()
        .expect("status fits i32");
    let status: i32 = run_niced_command(command.as_slice()).await;
    assert_eq!(status, expected_status, "{id}: command status");
}

/// Checks one signal-forwarding fixture row through the real gate.
async fn check_signal_row(row: &Value) {
    let id: &str = gate_slot_fixture_load::text(row, "id");
    let command: Vec<String> = gate_slot_fixture_strings::strings(&row["command"]);
    let value: &Value = &row["expected"]["value"];
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-command-");
    let mut child: Child = spawn_gate(&temp, command.as_slice());
    let line: String = first_line(&mut child);
    let pid: u64 = line.parse().expect("command printed its process id");
    let forward_signal: bool = id.contains("passes termination");
    if forward_signal {
        // What: Give the gate's signal relay a moment to publish the child.
        // Why: The command can print before the gate's polling loop first checks the relay record.
        sleep(Duration::from_millis(50)).await;
        signal_process(u64::from(child.id()), Signal::TERM);
    }
    let status = child.wait().expect("gate child waited");
    let expected_status: i32 = value["status"]
        .as_i64()
        .expect("expected status number")
        .try_into()
        .expect("status fits i32");
    assert_eq!(status.code(), Some(expected_status), "{id}: gate status");
    assert_eq!(
        status.signal(),
        None,
        "{id}: no signal closed the gate itself"
    );
    let worker_alive: bool = process_alive(pid);
    if id.contains("direct command") {
        assert!(!worker_alive, "{id}: direct command must be ended");
    }
    if id.contains("whole group") {
        assert!(!worker_alive, "{id}: worker must be ended with its group");
    }
    if id.contains("background worker") {
        assert_eq!(
            worker_alive,
            value["workerAlive"].as_bool().expect("workerAlive bool"),
            "{id}: background worker remains after own exit"
        );
        if worker_alive {
            signal_process(pid, Signal::KILL);
        }
    }
}

/// Every captured command fixture case matches.
#[tokio::test]
async fn captured_command_cases_match() {
    // What: Raise an inherited negative niceness to zero for this test thread.
    // Why: The captured command asserts the normal starting priority plus the slot adjustment of 19.
    let base_priority: i32 = getpriority_process(None).expect("current niceness read");
    if base_priority < 0 {
        setpriority_process(None, 0).expect("current niceness raised to zero");
    }
    let fixture: Value = gate_slot_fixture_load::load_fixture("gate-slot-command.json");
    assert_eq!(
        gate_slot_fixture_load::text(&fixture, "sourceCommit"),
        "392d0f685a746ea3fcd5407dd1d0f78d623cc1c1"
    );
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("command cases");
    for row in cases {
        let operation: &str = gate_slot_fixture_load::text(row, "operation");
        if operation == "runNicedCommand" {
            check_niced_row(row).await;
        } else if operation == "signalForwarding" {
            check_signal_row(row).await;
        } else {
            panic!("unknown command operation {operation}");
        }
    }
}
