//! What:
//!  Replay `process-group.json` rows through the Rust process-group support.
//! Why:
//!  The rows pin live and gone group reporting and the reaper ending fixture groups with their owner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.equal(killGroup(live), true); assert.equal(killGroup(gone), false);
//! ```

/// Import fixture readers and process observation helpers.
use super::support::{
    helper_program,
    load_fixture,
    process_runs,
    wait_gone,
};
/// Import fixture directory creation.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_fixture_directory::BoundedToolFixture;
/// Import process-group kill under test.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_process_group::kill_group;
/// Import process cleanup for a failing control.
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Import JSON values.
use serde_json::Value;
/// Import path and file reading for fixture descendant pids.
use std::fs;
/// Import buffered line reading for the owner's ready line.
use std::io::BufRead;
/// Import the Unix process-group method.
use std::os::unix::process::CommandExt;
use std::path::{
    Path,
    PathBuf,
};
/// Import process status construction and child output pipes.
use std::process::{
    Command,
    Stdio,
};
/// Import time bounds for polling.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Kills one process directly when cleanup failed.
/// Why:
///  A failed control must not leave its sleeping descendant on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(pid, 'SIGKILL'); } catch {}
/// ```
fn kill_alone(pid: u32) {
    let raw: i32 = match i32::try_from(pid) {
        Ok(value) => value,
        Err(_) => return,
    };
    let Some(process) = Pid::from_raw(raw) else {
        return;
    };
    let _sent: Result<(), rustix::io::Errno> = kill_process(process, Signal::KILL);
}

/// What:
///  Checks that `kill_group` reports a live group true and a gone group false.
/// Why:
///  The erased-group answer is the wanted state for fixture cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killed = killGroup(leader.pid); await exit; const again = killGroup(leader.pid); assert.equal(killed, true); assert.equal(again, false);
/// ```
fn replay_kill_group(expected: &Value) {
    let helper: PathBuf = helper_program();
    let mut command: Command = Command::new(helper);
    command
        .args(["sleep", "3000"])
        .process_group(0)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child: std::process::Child = command.spawn().expect("group leader starts");
    let leader: u32 = child.id();
    let killed: bool = kill_group(leader);
    let _status: std::process::ExitStatus = child.wait().expect("group leader ends");
    let again: bool = kill_group(leader);
    let actual = super::support::object_value(vec![
        ("killLive", Value::Bool(killed)),
        ("killGone", Value::Bool(again)),
    ]);
    assert_eq!(actual, *expected, "killGroup live then gone");
}

/// What:
///  Waits for the helper's descendant pid file to appear.
/// Why:
///  The owner writes it after spawning the descendant,
///  and the test kills the owner only after the descendant exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < end) { try { return Number(readFileSync(pidFile)); } catch {} await sleep(20); }
/// ```
fn wait_pid_file(path: &Path) -> Option<u32> {
    let began: Instant = Instant::now();
    loop {
        if let Ok(text) = fs::read_to_string(path)
            && let Ok(number) = text.trim().parse::<u32>()
        {
            return Some(number);
        }
        if began.elapsed() >= Duration::from_secs(5) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///  Checks that an owner killed with `SIGKILL` sees its fixture group killed by the reaper.
/// Why:
///  The reaper's pipe closes when the owner dies,
///  and every still-watched group must end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// owner.kill('SIGKILL'); await owner.close(); assert.equal(await sleepersReach(duration, 0), 0);
/// ```
fn replay_owner_killed(expected: &Value) {
    let helper: PathBuf = helper_program();
    let fixture: BoundedToolFixture = BoundedToolFixture::create().expect("fixture directory");
    let mut owner_command: Command = Command::new(helper.as_path());
    owner_command
        .arg("owner-fixture")
        .arg(fixture.directory.as_path())
        .arg(helper.as_path())
        .arg("spawn-and-wait-pid")
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let mut owner: std::process::Child = owner_command.spawn().expect("owner starts");
    let stdout = owner.stdout.take().expect("owner stdout pipe");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    let _read: usize = reader.read_line(&mut line).expect("owner ready line");
    assert_eq!(line, "ready\n", "owner announces readiness");
    let pid_file: PathBuf = fixture.directory.join("descendant.pid");
    let descendant: Option<u32> = wait_pid_file(pid_file.as_path());
    let seen: bool = descendant.map(process_runs).unwrap_or(false);
    let _killed_owner: std::io::Result<()> = owner.kill();
    let _waited_owner: std::io::Result<std::process::ExitStatus> = owner.wait();
    let gone: bool = match descendant {
        Some(number) => {
            let ended: bool = wait_gone(number, Duration::from_secs(3));
            if !ended {
                kill_alone(number);
            }
            ended
        }
        None => true,
    };
    let actual = super::support::object_value(vec![
        ("descendantSeen", Value::Bool(seen)),
        ("descendantGone", Value::Bool(gone)),
    ]);
    assert_eq!(actual, *expected, "owner killed with SIGKILL");
}

/// What:
///  Replays both captured process-group cases.
/// Why:
///  One test covers group signalling and the reaper's owner-death cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs every captured process-group case', () => cases.forEach(replay));
/// ```
#[test]
fn captured_process_group_cases_match_the_fixture() {
    let root: Value = load_fixture("process-group.json");
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("process-group fixture cases");
    for row in cases {
        let id: &str = super::support::text_field(row, "id");
        let expected: &Value = row.get("expected").expect("row expected");
        if id.starts_with("killGroup") {
            replay_kill_group(expected);
        } else {
            replay_owner_killed(expected);
        }
    }
}
