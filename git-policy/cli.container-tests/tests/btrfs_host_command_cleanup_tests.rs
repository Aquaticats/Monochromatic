//! What:
//!  Negative cleanup and live-forwarding controls for the btrfs host wrapper.
//! Why:
//!  The wrapper must show child output while the child runs,
//!  must stop draining a pipe a descendant holds after the shared bound,
//!  and must end and reap its child when writing output fails.
//!  Every case uses the native stand-in under a disposable case folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'] });
//! ```

use monochromatic_empty_home as _;

/// Import rustix process signalling for cleaning up started descendants.
///
/// What:
///  `Pid`,
///  `Signal`,
///  `getpid`,
///  `kill_process` and `test_kill_process` name and end only the helper processes this test recorded;
///  the sibling signalling by process name could reach another user process.
/// Why:
///  a recorded pid from a case file is the only number this test signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, 'SIGKILL');
/// ```
use rustix::process::{
    Pid,
    Signal,
    getpid,
    kill_process,
    test_kill_process,
};
/// Import filesystem helpers for scenario and pid files.
///
/// What:
///  `fs` creates the scratch base and reads process number files;
///  the sibling operating directly in the worktree would modify tracked paths.
/// Why:
///  all cases write only under the package target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import pipe reading and process control.
///
/// What:
///  `Read` reads the wrapper's standard output because the child also needs the pipe;
///  the sibling `Command::output` waits for exit and cannot check live forwarding.
/// Why:
///  the live tee control must observe the first chunk before the child ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::io::Read;
/// Import path types for case files.
///
/// What:
///  `PathBuf` owns joined paths for scenario,
///  pid and call files;
///  the sibling `String` would make joining fragile.
/// Why:
///  every case owns one disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the process builder and standard streams.
///
/// What:
///  `Command` starts the wrapper and `Stdio` lets the live test take standard output;
///  the sibling shell would introduce quoting.
/// Why:
///  the wrapper is run as a real executable exactly as a task runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import channel and duration types for bounded waits.
///
/// What:
///  `mpsc` carries the first chunk from a reader thread;
///  `Duration` bounds the receive and process-gone waits;
///  the sibling blocking read could hang the test suite.
/// Why:
///  no control waits without a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = await Promise.race([readFirstChunk(), timeout(500)]);
/// ```
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

/// Make one disposable case folder under the package build directory.
///
/// What:
///  returns `TempDir` so the folder is removed when the test ends;
///  the sibling `tempfile::tempdir` is disallowed by crate lint.
/// Why:
///  each control writes its own scenario and pid files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdtempSync(join(packageTarget, 'btrfs-host-command-cleanup-'))
/// ```
fn scratch_root(prefix: &str) -> tempfile::TempDir {
    // What: ensure the scratch base under target exists.
    // Why:  `tempdir_in` needs the parent folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(base, { recursive: true });
    // ```
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("btrfs-host-command-cleanup-tests");
    fs::create_dir_all(base.as_path()).expect("the cleanup scratch base exists");
    // What: create one folder with the named prefix.
    // Why:  the case owns all files it writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.mkdtempSync(join(base, prefix));
    // ```
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base)
        .expect("the cleanup case folder is made under the package target");
}

/// Build a wrapper command over the native stand-in and one scenario file.
///
/// What:
///  returns the prepared `Command` and the case folder;
///  the sibling returning only the command would drop the folder before the run.
/// Why:
///  every cleanup control starts the same executable with a scenario document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperCommand(scenario, caseDir): Command
/// ```
fn wrapper_command(
    prefix: &str,
    scenario: &str,
) -> (tempfile::TempDir, Command) {
    // What: create the case folder and write its scenario file.
    // Why:  the stand-in reads its scenario from the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dir = scratchRoot(prefix); writeFileSync(join(dir, 'scenario.json'), scenario);
    // ```
    let scratch: tempfile::TempDir = scratch_root(prefix);
    let scenario_path: PathBuf = scratch.path().join("scenario.json");
    fs::write(scenario_path.as_path(), scenario).expect("the cleanup scenario file is written");
    // What: build the wrapper command with the stand-in path first.
    // Why:  the wrapper treats its first word as the program to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(wrapper, [standIn], { env });
    // ```
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_run_btrfs_host_tests"));
    command.arg(env!("CARGO_BIN_EXE_btrfs_host_command_stand_in"));
    command.current_dir(scratch.path());
    command.env("HOME", scratch.path());
    command.env("XDG_RUNTIME_DIR", scratch.path());
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    command.env(
        "BTRFS_HOST_COMMAND_STAND_IN_SCENARIO",
        scenario_path.as_os_str(),
    );
    return (scratch, command);
}

/// Wait,
/// bounded,
/// for a recorded process number to disappear.
///
/// What:
///  takes the number and polls `test_kill_process` until absent or the deadline;
///  the sibling waiting forever would hang a failing control.
/// Why:
///  the cleanup controls check the processes they started are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (processExists(pid) && Date.now() < deadline) await sleep(20);
/// ```
fn wait_gone(pid: i32) {
    // What: read the process number into rustix's pid type.
    // Why:  the signal and probe calls take `Pid`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = pid;
    // ```
    let target: Option<Pid> = Pid::from_raw(pid);
    // What: choose a two-second removal deadline for the recorded process.
    // Why:  a killed process is collected promptly on this host, and a failure
    //       must not wait forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + 2000;
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(2);
    // What: poll until the process no longer exists or the deadline passes.
    // Why:  the test must not leave a helper process behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (target && testKill(target) && Date.now() < deadline) await sleep(20);
    // ```
    while let Some(process_id) = target {
        if test_kill_process(process_id).is_err() {
            return;
        }
        if Instant::now() >= deadline {
            assert!(
                test_kill_process(process_id).is_err(),
                "recorded process {pid} is still alive"
            );
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Read one recorded process number from a case file.
///
/// What:
///  returns `i32` because signal calls take that width;
///  the sibling returning `u32` would need a conversion at every use.
/// Why:
///  both cleanup controls read the pid their helper wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(readFileSync(path, 'utf8'));
/// ```
fn read_pid(path: &std::path::Path) -> i32 {
    // What: read the decimal pid text.
    // Why:  the stand-in writes exactly one number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(readFileSync(path, 'utf8'));
    // ```
    let text: String = fs::read_to_string(path).expect("the pid file is readable");
    return text
        .trim()
        .parse::<i32>()
        .expect("the pid file holds a number");
}

/// The wrapper forwards a chunk before its child ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.stdout.write('first\n'); await sleep(1500); child.stdout.write('second\n');
/// ```
#[test]
fn real_time_tee_writes_the_first_chunk_before_the_child_ends() {
    // What: build a scenario with a delay between two stdout chunks.
    // Why:  the first chunk must reach the caller before the delay ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenario = { steps: [{ stream: 'stdout', text: 'first\n' }, { stream: 'stdout', sleepMilliseconds: 1500, text: 'second\n' }], exitCode: 0 };
    // ```
    let scenario: &str = "{\"steps\":[{\"stream\":\"stdout\",\"text\":\"first\\n\"},{\"stream\":\"stdout\",\"sleepMilliseconds\":1500,\"text\":\"second\\n\"}],\"exitCode\":0}";
    // What: prepare the wrapper command and pipe its standard output.
    // Why:  the test reads that pipe while the child sleeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { command } = wrapperCommand('live', scenario); command.stdout = 'pipe';
    // ```
    let (_scratch, mut command) = wrapper_command("live", scenario);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .expect("the wrapper starts for the live tee control");
    // What: take the wrapper's standard output for a reader thread.
    // Why:  reading on this thread could block past the timeout without a channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = child.stdout;
    // ```
    let mut stdout = child
        .stdout
        .take()
        .expect("the wrapper has a standard output pipe");
    // What: create a channel for the first six bytes and the remaining output.
    // Why:  bounded receives let the test fail instead of hanging.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = deferred(); const rest = deferred();
    // ```
    let (sender, receiver) = mpsc::channel::<(&'static str, Vec<u8>)>();
    // What: read the first chunk then the rest on one helper thread.
    // Why:  the thread owns the pipe reader until the wrapper ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // thread(() => { readExact(stdout, 6); send('first', ...); send('rest', readToEnd(stdout)); });
    // ```
    let reader = std::thread::spawn(move || {
        let mut first = [0u8; 6];
        if stdout.read_exact(&mut first).is_ok() {
            let _sent = sender.send(("first", first.to_vec()));
        }
        let mut rest: Vec<u8> = Vec::new();
        let _read = stdout.read_to_end(&mut rest);
        let _sent = sender.send(("rest", rest));
    });
    // What: receive the first chunk within a bound shorter than the child delay.
    // Why:  buffered output would arrive only after the second chunk and fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = await receiveWithin(receiver, 500); expect(first).toEqual('first\n');
    // ```
    let first = receiver
        .recv_timeout(Duration::from_millis(700))
        .expect("the first chunk arrives while the child is still sleeping");
    assert_eq!(first, ("first", b"first\n".to_vec()));
    // What: receive the remaining output after the child ends.
    // Why:  both chunks must reach the caller unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = await receiveWithin(receiver, 5000); expect(rest).toEqual('second\n');
    // ```
    let rest = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the second chunk arrives after the child delay");
    assert_eq!(rest, ("rest", b"second\n".to_vec()));
    reader.join().expect("the stdout reader thread ends");
    // What: wait for the wrapper and check its successful status.
    // Why:  the live tee control runs a zero-exit child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await child.exited).toBe(0);
    // ```
    let status = child.wait().expect("the wrapper ends");
    assert_eq!(status.code(), Some(0));
}

/// A descendant that holds inherited output does not hold the wrapper past the drain bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn descendant holding stdout open; wrapper must stop after the shared drain bound
/// ```
#[test]
fn descendant_holding_output_does_not_hold_the_wrapper_past_the_drain_bound() {
    // What: build a scenario whose child starts a descendant that keeps the pipes open.
    // Why:  the wrapper must stop reading after the shared drain bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenario = { steps: [{ stream: 'stdout', text: 'child done\n' }], exitCode: 0, spawnDescendantHoldingOutputMilliseconds: 10000 };
    // ```
    let scenario: &str = "{\"steps\":[{\"stream\":\"stdout\",\"text\":\"child done\\n\"}],\"exitCode\":0,\"spawnDescendantHoldingOutputMilliseconds\":10000}";
    // What: prepare the wrapper command and name the descendant pid file.
    // Why:  the test ends and checks only the descendant it recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { dir, command } = wrapperCommand('descendant', scenario);
    // const pidPath = join(dir, 'descendant.pid'); command.env('BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_PID', pidPath);
    // ```
    let (scratch, mut command) = wrapper_command("descendant", scenario);
    let pid_path: PathBuf = scratch.path().join("descendant.pid");
    command.env(
        "BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_PID",
        pid_path.as_os_str(),
    );
    // What: start the timer before the wrapper starts.
    // Why:  the elapsed time proves the wrapper returned without waiting for the descendant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now();
    // ```
    let began: Instant = Instant::now();
    // What: run the wrapper to completion and capture its output.
    // Why:  `output` waits for the wrapper exit while the descendant lives on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = spawnSync(wrapper, ...);
    // ```
    let ran = command
        .output()
        .expect("the wrapper starts for the descendant control");
    // What: check the wrapper returned well before the descendant's ten-second sleep.
    // Why:  the one-second drain bound, not the descendant lifetime, must end the wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Date.now() - began).toBeLessThan(5000);
    // ```
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "the wrapper returned after {:?}",
        began.elapsed()
    );
    // What: check the child's own output and status survived the drain bound.
    // Why:  the drain stop must keep bytes read before it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ran.status).toBe(0); expect(ran.stdout).toBe('child done\n');
    // ```
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(ran.stdout, b"child done\n".to_vec());
    // What: read the descendant pid and end that recorded process.
    // Why:  the test must not leave its started helper alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = readPid(pidPath); process.kill(pid, 'SIGKILL');
    // ```
    let pid: i32 = read_pid(pid_path.as_path());
    if let Some(target) = Pid::from_raw(pid) {
        let _sent: Result<(), rustix::io::Errno> = kill_process(target, Signal::KILL);
    }
    // What: wait within a bound for the descendant to be gone.
    // Why:  a passing control leaves no process behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitGone(pid);
    // ```
    wait_gone(pid);
}

/// A failed write to the wrapper's output ends and reaps the running child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.stdout.destroy(); expect(childKilledSoon).toBe(true);
/// ```
#[test]
fn broken_output_pipe_ends_and_reaps_the_child() {
    // What: build a scenario that records its pid, writes once and would sleep long.
    // Why:  closing the wrapper's output reader makes the write fail with a broken pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenario = { steps: [{ stream: 'stdout', text: 'line\n' }, { stream: 'stdout', sleepMilliseconds: 10000, text: 'late\n' }], exitCode: 0 };
    // ```
    let scenario: &str = "{\"steps\":[{\"stream\":\"stdout\",\"text\":\"line\\n\"},{\"stream\":\"stdout\",\"sleepMilliseconds\":10000,\"text\":\"late\\n\"}],\"exitCode\":0}";
    // What: prepare the wrapper and name the child pid file.
    // Why:  the test verifies the child it started was ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { dir, command } = wrapperCommand('broken-pipe', scenario);
    // const pidPath = join(dir, 'child.pid'); command.env('BTRFS_HOST_COMMAND_STAND_IN_PID', pidPath);
    // ```
    let (scratch, mut command) = wrapper_command("broken-pipe", scenario);
    let pid_path: PathBuf = scratch.path().join("child.pid");
    command.env("BTRFS_HOST_COMMAND_STAND_IN_PID", pid_path.as_os_str());
    // What: make the wrapper's standard output a pipe whose reader is closed before the wrapper starts.
    // Why:  the child's one early line must already meet the closed reader.
    //       A reader closed after the start loses that race on a busy machine:
    //       the line goes through, and the next write comes only after the child's sleep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [reader, writer] = pipe(); reader.close(); const child = spawn(wrapper, { stdout: writer });
    // ```
    let (reader, writer) =
        std::io::pipe().expect("the pipe the wrapper writes its output into opens");
    drop(reader);
    command.stdout(writer).stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .expect("the wrapper starts for the broken pipe control");
    // What: wait within a bound for the wrapper to fail and end.
    // Why:  a wrapper that kept waiting for the sleeping child would hang here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitWithin(child, 5000);
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait().expect("the wrapper status is readable") {
            Some(status) => {
                assert!(
                    status.code().is_some() && status.code() != Some(0),
                    "the broken output pipe fails the wrapper"
                );
                break;
            }
            None => {
                if Instant::now() >= deadline {
                    let _killed: std::io::Result<()> = child.kill();
                    let _waited = child.wait();
                    panic!("the wrapper did not end after its output pipe broke");
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
    // What: read the child pid written by the stand-in and wait for it to be gone.
    // Why:  the child ignored no signals, and the wrapper's owned-child drop kills and reaps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = readPid(pidPath); await waitGone(pid);
    // ```
    let pid: i32 = read_pid(pid_path.as_path());
    wait_gone(pid);
}

/// Record this test process's pid header to keep the helper imports used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.pid;
/// ```
#[test]
fn pid_recording_uses_the_process_call() {
    // What: check the process number helper reports a positive number.
    // Why:  the cleanup controls rely on the same rustix call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(process.pid).toBeGreaterThan(0);
    // ```
    let pid: i32 = getpid().as_raw_pid();
    assert!(pid > 0);
}
