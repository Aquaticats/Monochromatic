//! What:
//!  Proves a bounded run stops a descendant that holds its streams open after the leader exits.
//! Why:
//!  A deadline stop must reach the whole process group even when the leader was already reaped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await runBoundedProgram({ program, args, environment, capture: true, deadlineMilliseconds });
//! expect(answer).toEqual({ kind: 'timed-out' });
//! expect(processIsRunning(descendantPid)).toBe(false);
//! ```

/// Import the helper program that spawns a descendant for the test.
use super::gate_child_fixture_support::helper_program;
/// Import the disposable scratch directory builder.
use super::gate_child_fixture_support::scratch_dir;
/// Import the bounded run failure variants.
use git_policy_cli_container_tests::gate_child_bounded_process::GateChildBoundedError;
/// Import the bounded run request record.
use git_policy_cli_container_tests::gate_child_bounded_process::GateChildBoundedRequest;
/// Import the bounded program runner under test.
use git_policy_cli_container_tests::gate_child_bounded_process::run_bounded_program;
/// Import the bounded outcome record type.
use git_policy_cli_container_tests::gate_child_types::GateChildProcessOutcome;
/// Import the ordered environment map.
use std::collections::BTreeMap;
/// Import filesystem reads for the descendant process-number file and `/proc`.
use std::fs;
/// Import the path type of scratch and process files.
use std::path::PathBuf;
/// Import the time types of the bounded observation window.
use std::time::{
    Duration,
    Instant,
};

/// How long the scripted descendant stays alive when no repair stops it.
const DESCENDANT_HOLD_MILLISECONDS: u64 = 7_000;
/// How long the bounded run waits before its deadline stops the group.
const RUN_DEADLINE_MILLISECONDS: u64 = 2_000;
/// How long the test gives a stopped descendant to leave the process table before it fails.
const STOP_OBSERVATION_MILLISECONDS: u64 = 1_000;
/// How long a failing test waits for a leaked descendant to end by its own hold before it panics.
const LEAKED_DESCENDANT_CLEANUP_MILLISECONDS: u64 = 8_000;
/// How long the test waits between two looks at the descendant process.
const PROCESS_LOOK_INTERVAL_MILLISECONDS: u64 = 20;
/// Largest captured output the test needs;
/// the helper prints nothing on this path.
const TEST_CAPTURE_LIMIT_BYTES: usize = 1_024;

/// Whether the kernel still shows an executable for one process number.
fn process_is_running(pid: u32) -> bool {
    // What:     `exe_path` names the symbolic link the kernel exposes for a live process's program file.
    // Why:      a process that ended or is only a zombie has no readable `exe` link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exePath = `/proc/${pid}/exe`;
    // ```
    let exe_path: PathBuf = PathBuf::from(format!("/proc/{pid}/exe"));
    // What:     `read_link` follows the kernel's link without sending a signal to the process.
    // Why:      `Ok` means the process is still running and its program file remains readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (() => { try { fs.readlinkSync(exePath); return true; } catch { return false; } })();
    // ```
    return fs::read_link(exe_path).is_ok();
}

/// Wait up to one bound for a process number to stop running and answer whether it did.
async fn wait_until_not_running(
    pid: u32,
    bound: Duration,
) -> bool {
    // What:     `began` records the instant the bounded wait started.
    // Why:      the loop ends when the observation window passes even if the process stays alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now();
    // ```
    let began: Instant = Instant::now();
    while began.elapsed() < bound {
        if !process_is_running(pid) {
            return true;
        }
        // What:     `tokio::time::sleep` yields the runtime for one polling interval without a thread.
        // Why:      repeated `/proc` reads stay cheap and leave the test runtime responsive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(20);
        // ```
        tokio::time::sleep(Duration::from_millis(PROCESS_LOOK_INTERVAL_MILLISECONDS)).await;
    }
    return !process_is_running(pid);
}

#[tokio::test]
async fn a_bounded_run_stops_a_descendant_after_the_leader_ends() {
    // What:     `tree` is the disposable fixture directory that holds the descendant process-number file.
    // Why:      every test gets its own folder and leaves no shared path behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = scratchDir('descendant-stop-');
    // ```
    let tree = scratch_dir("descendant-stop-");
    // What:     `pid_file` is where the helper parent writes its descendant's process number.
    // Why:      the test can then observe that exact process without scanning other tests' helpers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pidFile = path.join(tree.path(), 'descendant.pid');
    // ```
    let pid_file: PathBuf = tree.path().join("descendant.pid");
    // What:     `environment` is the explicit environment handed to the bounded helper program.
    // Why:      the helper selects the podman descendant scenario and names its pid file and hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment: Record<string, string> = { ... };
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("GATE_CHILD_PODMAN"), String::from("1"));
    environment.insert(String::from("GATE_DESCENDANT"), String::from("1"));
    environment.insert(
        String::from("GATE_CHILD_PID_FILE"),
        pid_file.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("GATE_CHILD_DESCENDANT_HOLD_MILLISECONDS"),
        DESCENDANT_HOLD_MILLISECONDS.to_string(),
    );
    // What:     `request` is the public bounded-run request for the helper's descendant scenario.
    // Why:      the run captures the streams the descendant inherits, so it stays open to its deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { program: helperProgram(), args: ['run'], environment, capture: true, ... };
    // ```
    let request = GateChildBoundedRequest {
        program: helper_program().to_string_lossy().into_owned(),
        args: vec![String::from("run")],
        environment: Some(environment),
        working_directory: None,
        capture: true,
        capture_limit_bytes: TEST_CAPTURE_LIMIT_BYTES,
        deadline_milliseconds: RUN_DEADLINE_MILLISECONDS,
    };
    // What:     `answer` is the bounded run's timeout failure after its deadline stops the process group.
    // Why:      the captured type names both the timeout variant and the unexpected outcome shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer: GateChildProcessOutcome | GateChildBoundedError = await runBoundedProgram(request);
    // ```
    let answer: Result<GateChildProcessOutcome, GateChildBoundedError> =
        run_bounded_program(request).await;
    // What:     `pid_text` is the descendant process number the helper parent wrote before it exited.
    // Why:      checking that number proves whether the deadline stop reached the descendant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pidText = fs.readFileSync(pidFile, 'utf8');
    // ```
    let pid_text: String =
        fs::read_to_string(pid_file.as_path()).expect("descendant pid was written");
    // What:     `descendant_pid` is the process number parsed out of the helper's text.
    // Why:      `/proc` paths and the wait loop need an integer process number.
    // Gotcha:   `parse` returns a `Result`; `expect` refuses malformed test output instead of guessing zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const descendantPid: number = Number(pidText.trim());
    // ```
    let descendant_pid: u32 = pid_text
        .trim()
        .parse()
        .expect("descendant pid is a number");
    // What:     `stopped_in_time` says the descendant left the process table inside the observation window.
    // Why:      a descendant still alive after the bounded run returned is the leak this control forbids.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stoppedInTime = await waitUntilNotRunning(descendantPid, 1000);
    // ```
    let mut stopped_in_time: bool = wait_until_not_running(
        descendant_pid,
        Duration::from_millis(STOP_OBSERVATION_MILLISECONDS),
    )
    .await;
    if !stopped_in_time {
        // What:     `gone_after_hold` waits for the bounded-hold descendant to end by itself before failing.
        // Why:      a failing guard run still leaves no helper process behind for the rest of the suite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await waitUntilNotRunning(descendantPid, 5000);
        // ```
        let gone_after_hold: bool = wait_until_not_running(
            descendant_pid,
            Duration::from_millis(LEAKED_DESCENDANT_CLEANUP_MILLISECONDS),
        )
        .await;
        assert!(
            gone_after_hold,
            "leaked descendant process {descendant_pid} did not end after its hold"
        );
        stopped_in_time = false;
    }
    assert!(
        matches!(answer, Err(GateChildBoundedError::TimedOut { .. })),
        "the bounded run ends at its deadline while the descendant holds its streams"
    );
    assert!(
        stopped_in_time,
        "descendant process {descendant_pid} outlived the bounded run"
    );
}
