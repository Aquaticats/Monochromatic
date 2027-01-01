#![cfg(windows)]
//! What:
//! Checks the Windows worker started by `async-prompt start` as a piped child process:
//! a real slow `git status` result arrives on its standard output and in its results folder,
//! `async-prompt render` shows that result,
//! and the worker and every process it started end when its standard input closes
//! or the process holding its pipe is killed.
//! Why:
//! These are the Windows worker promises in the accepted design,
//! and only real processes,
//! pipes and a throwaway repository on Windows show them.

use monochromatic_empty_home as _;

mod windows_worker_start_and_end_fixtures;

/// Import the hang limit every test of this repository waits under.
/// What:
/// `monochromatic_waiting_in_tests` is this repository's own library for tests that wait.
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// The waits here are for real shells and processes,
/// and on a busy computer PowerShell alone took longer than the ten seconds these tests once gave it.
/// A test that passes never waits longer than it has to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from '../../../waiting-in-tests/core-rust/src/lib.ts';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// Import the sorted results map.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its sibling `HashMap` has no order and `Vec<(K, V)>` allows repeated keys.
/// Why:
/// `read_results` returns each stored result mapped by segment name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const results = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow;
/// its sibling `Path` only borrows one.
/// Why:
/// The test keeps the printed results folder and the throwaway repository paths while the worker runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the child process and stream types.
/// What:
/// `Child` is a started process handle,
/// `ChildStdin` is its standard-input pipe handle,
/// `Command` describes a program and its arguments,
/// and `Stdio` selects where a child's streams connect.
/// Why:
/// The tests start the real `async-prompt` binary and the pipe-holder helper with piped standard input and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};

/// Import the buffered-read trait and reader for the worker's standard output.
/// What:
/// `BufRead` gives `lines` and `read_line`,
/// and `BufReader` buffers the pipe for those reads.
/// Why:
/// The worker prints the results folder path on its first line and one result line for each stored result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::{
    BufRead,
    BufReader,
};

/// Import the message channel for standard-output lines.
/// What:
/// `mpsc::channel` makes a one-way queue from the reader thread to the test's main thread.
/// Why:
/// Reading the pipe in a thread lets the test wait for lines with a deadline instead of blocking forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a MessageChannel serves this role in TS.
/// ```
use std::sync::mpsc;

/// Import the thread starter.
/// What:
/// `std::thread::spawn` starts the standard-output reader thread beside the test.
/// Why:
/// The test must receive lines with a bounded timeout while the worker keeps running its slow segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the span-of-time type.
/// What:
/// `Duration` is a span of time used for bounded receives and process waits.
/// Why:
/// No test may wait forever for a line,
/// a marker or an exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout takes milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the results reader.
/// What:
/// `read_results` reads every result file present in a prompt's results folder into a map by segment name.
/// Why:
/// The test checks the git-status result is stored in the folder the worker printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readResults } from '../src/keeping_results_for_a_prompt/reading_writing_and_removing_results.ts';
/// ```
use async_prompt::keeping_results_for_a_prompt::reading_writing_and_removing_results::read_results;

/// Import the fixture types and process helpers.
/// What:
/// `WindowsWorkerScratch` makes disposable Windows folders and an environment,
/// and `wait_until`,
/// `wait_for_marker_lines` and `process_is_alive` observe files and processes.
/// Why:
/// Every test uses disposable folders,
/// helper roles and bounded waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsWorkerScratch, processIsAlive, waitForMarkerLines, waitUntil } from './windows_worker_start_and_end_fixtures/mod.ts';
/// ```
use crate::windows_worker_start_and_end_fixtures::{
    HOLDER_BINARY_VARIABLE,
    HOLDER_FOLDER_VARIABLE,
    HOLDER_READY_VARIABLE,
    PIPE_HOLDER_HELPER_TEST_NAME,
    PIPE_HOLDER_VARIABLE,
    SLOW_MARKER_VARIABLE,
    SLOW_ROLE_PARENT,
    SLOW_ROLE_VARIABLE,
    SLOW_SEGMENT_HELPER_TEST_NAME,
    SLOW_SWITCH_VARIABLE,
    WindowsWorkerScratch,
    json_escape,
    process_is_alive,
    run_pipe_holder_if_asked,
    run_slow_segment_if_asked,
    wait_for_marker_lines,
    wait_until,
};

/// What:
/// The longest the test waits for one line on the worker's standard output.
/// Why:
/// A missing result line must fail the test with a clear message rather than hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE_DEADLINE_MS = 10_000;
/// ```
const LINE_DEADLINE: Duration = A_HANG;

/// What:
/// Builds the minimal configuration with a git-status line and the slow helper segment.
/// `escaped_test_binary` is the test executable path already escaped for a JSON string.
/// `String` owns the assembled JSONC text (sibling:
/// `&str`,
/// borrowed).
/// Why:
/// The git-status result must arrive while the slow helper keeps the worker alive for inspection and render.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slowConfiguration(escapedTestBinary: string): string {
///   return `{ "lines": [{"start": ["git-status", "slow"], "end": []}], "segments": { "slow": { "when-env": ["..."], "run": ["...", "--exact", "...", "--nocapture"] } } }`;
/// }
/// ```
fn slow_configuration(escaped_test_binary: &str) -> String {
    // `format!` builds the JSONC text with the escaped test binary path and the helper test name.
    return format!(
        r#"{{
  "lines": [{{"start": ["git-status", "slow"], "end": []}}],
  "segments": {{
    "slow": {{
      "when-env": ["{SLOW_SWITCH_VARIABLE}"],
      "run": ["{escaped_test_binary}", "--exact", "{SLOW_SEGMENT_HELPER_TEST_NAME}", "--nocapture"]
    }}
  }}
}}"#
    );
}

/// What:
/// Reads one line from the worker's standard-output channel with a deadline.
/// `Result<String, String>` is the line or a message when none arrived;
/// its sibling `String` alone could not say the deadline passed.
/// Why:
/// The worker's first line is its results folder and later lines are fresh-result notifications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function receiveLine(receiver: MessagePort, label: string): string
/// ```
fn receive_line(
    receiver: &mpsc::Receiver<String>,
    label: &str,
) -> Result<String, String> {
    // `receiver.recv_timeout(LINE_DEADLINE)` waits at most the line deadline.
    return match receiver.recv_timeout(LINE_DEADLINE) {
        // `Ok(line)` is one complete line without its line ending.
        Ok(line) => Ok(line),
        // `Err(_)` means the deadline passed or the pipe closed before any line.
        Err(_) => Err(format!("timed out waiting for {label}")),
    };
}

/// What:
/// Spawns the reader thread that sends every standard-output line to the test.
/// `Receiver<String>` is the reading end the test drains with a timeout.
/// Its sibling `String` alone would block until a line arrives.
/// Why:
/// The test keeps checking results and process state while the worker writes result lines asynchronously.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesFrom(stdout: Readable): MessagePort {
///   const [sender, receiver] = new MessageChannel();
///   (async () => { for await (const line of lines(stdout)) sender.postMessage(line); })();
///   return receiver;
/// }
/// ```
fn lines_from(stdout: std::process::ChildStdout) -> mpsc::Receiver<String> {
    // What:
    // `mpsc::channel::<String>()` makes the line queue and its two ends.
    // Why:
    // The reader thread sends lines and the test receives them with a deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = new MessageChannel();
    // ```
    let (sender, receiver): (mpsc::Sender<String>, mpsc::Receiver<String>) = mpsc::channel();
    // `thread::spawn(move || { ... })` starts the thread that owns the stdout pipe.
    thread::spawn(move || {
        // `reader` buffers the worker's standard output.
        let reader: BufReader<std::process::ChildStdout> = BufReader::new(stdout);
        // `for line_result in reader.lines()` reads until the worker closes its output.
        for line_result in reader.lines() {
            // `match line_result` sends a whole line or leaves when the pipe breaks.
            match line_result {
                // `Ok(line)` sends one line to the test.
                Ok(line) => {
                    // `if sender.send(line).is_err()` stops when the test has dropped its receiver.
                    if sender.send(line).is_err() {
                        return;
                    }
                }
                // `Err(_)` means the pipe ended or failed, so the thread returns.
                Err(_) => return,
            }
        }
    });
    // `return receiver` hands the test the reading end.
    return receiver;
}

/// What:
/// Starts the real `async-prompt start` worker with the fixture's pipes and environment.
/// `Command` is configured from `binary`,
/// `folder` and the scratch environment.
/// `(Child, ChildStdin, mpsc::Receiver<String>)` is the worker,
/// its kept standard-input pipe and its stdout lines.
/// Why:
/// The test must hold the worker's standard input open,
/// read its standard output,
/// and close the input to end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWorker(scratch: WindowsWorkerScratch, folder: string): [ChildProcess, Writable, MessagePort] {
///   const worker = spawn(binary, ['start', ...], { cwd: folder, stdio: ['pipe', 'pipe', 'ignore'], env: scratch.environment });
///   return [worker, worker.stdin, linesFrom(worker.stdout)];
/// }
/// ```
fn start_worker(
    scratch: &WindowsWorkerScratch,
    folder: &Path,
) -> (Child, ChildStdin, mpsc::Receiver<String>) {
    // What:
    // `command` describes the real `async-prompt start` process with piped standard input and output.
    // Why:
    // The Windows shell in the design starts the worker as a child with those two pipes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand('async-prompt');
    // command.args(['start', '--shell', 'powershell', ...]);
    // ```
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_async-prompt"));
    // What:
    // `.args([...])` passes the PowerShell prompt arguments,
    // `.current_dir(folder)` runs the worker in the throwaway repository,
    // `.stdin(Stdio::piped())` and `.stdout(Stdio::piped())` make this test hold both pipes,
    // `.stderr(Stdio::piped())` keeps error output off the screen and in a pipe,
    // and `.env_clear().envs(scratch.environment())` gives only this fixture's variables.
    // Why:
    // The test needs the worker's own standard input and output pipes to observe its results and end it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args([...]); command.cwd(folder); command.stdio = ['pipe', 'pipe', 'pipe']; command.env = environment;
    // ```
    command
        .args([
            "start",
            "--shell",
            "powershell",
            "--window-width",
            "80",
            "--reserved-rows",
            "2",
            "--exit-status",
            "0",
            "--background-jobs",
            "0",
        ])
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_clear()
        .envs(scratch.environment());
    // `worker` is the started worker child.
    let mut worker: Child = command
        .spawn()
        .expect("start async-prompt worker on Windows");
    // `standard_input` takes the worker's standard-input pipe so the test can keep it open or close it.
    let standard_input: ChildStdin = worker
        .stdin
        .take()
        .expect("take the worker's standard input pipe");
    // `standard_output` takes the worker's standard-output pipe for the line reader.
    let standard_output = worker
        .stdout
        .take()
        .expect("take the worker's standard output pipe");
    // `lines` reads the result lines and results folder path from that output.
    let lines: mpsc::Receiver<String> = lines_from(standard_output);
    // `return (worker, standard_input, lines)` hands the three parts to the test.
    return (worker, standard_input, lines);
}

/// What:
/// Owns one started child process and ends it when the test leaves early.
/// Why:
/// A panicking assertion must not leave the worker or its pipe holder running in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningChildGuard {
///   child: ChildProcess;
///   waited = false;
///   waitForExit(): ExitStatus;
/// }
/// ```
struct RunningChildGuard {
    /// The started child this guard owns.
    child: Child,
    /// Whether the test already waited for the child,
    /// so drop does not wait again.
    waited: bool,
}

impl RunningChildGuard {
    /// What:
    /// Wraps one started child so a failed test still ends it.
    /// Why:
    /// The guard's drop is the test's only cleanup path when an assertion panics.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function guardChild(child: ChildProcess): RunningChildGuard { return new RunningChildGuard(child); }
    /// ```
    fn new(child: Child) -> RunningChildGuard {
        // `RunningChildGuard { child, waited: false }` stores the child and marks it not waited yet.
        return RunningChildGuard {
            child,
            waited: false,
        };
    }

    /// What:
    /// Waits for this child to exit with a bounded deadline and reaps it.
    /// `ExitStatus` is the child's ending;
    /// its sibling `()` would not show a failure status.
    /// Why:
    /// The test must see the child process end after standard input closes or its pipe holder is killed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForExit(): ExitStatus
    /// ```
    fn wait_for_exit(&mut self) -> std::process::ExitStatus {
        // `guard` is borrowed so the wait loop can check it without taking it.
        let child: &mut Child = &mut self.child;
        // `wait_until` waits with a deadline for `try_wait` to report an exit.
        wait_until("the worker process to exit", || {
            // What:
            // `match child.try_wait()` checks for an exit without blocking.
            // Why:
            // The test must fail at its deadline rather than hang on a child that never ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (child.exitCode === null) await sleep(10);
            // ```
            return match child.try_wait() {
                // `Ok(Some(_))` means the process already exited.
                Ok(Some(_status)) => true,
                // `Ok(None)` and `Err(_)` mean it has not been reaped yet.
                _ => false,
            };
        });
        // `child.wait()` reaps the exited child and returns its status.
        let status: std::process::ExitStatus = child.wait().expect("reap the ended worker");
        // `self.waited = true` tells drop the child is already waited for.
        self.waited = true;
        // `return status` hands the exit status to the test.
        return status;
    }

    /// What:
    /// Kills the child from outside and reaps it.
    /// `Option<ExitStatus>` is the status or `None` when the spawn recorded none.
    /// Why:
    /// The pipe-holder test kills the holder to close the worker's standard-input pipe.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function killNow(): ExitStatus {
    ///   this.child.kill();
    ///   this.waited = true;
    ///   return this.child.wait();
    /// }
    /// ```
    fn kill_now(&mut self) -> std::process::ExitStatus {
        // `self.child.kill()` terminates the process from outside.
        self.child.kill().expect("kill the child process");
        // `self.child.wait()` reaps the killed child and returns its status.
        let status: std::process::ExitStatus = self.child.wait().expect("reap the killed child");
        // `self.waited = true` tells drop the child is already reaped.
        self.waited = true;
        // `return status` hands the status to the test.
        return status;
    }
}

impl Drop for RunningChildGuard {
    /// What:
    /// Ends and reaps the child when a failed test unwinds without waiting for it.
    /// Why:
    /// No test may leave a worker or helper process running after it fails.
    fn drop(&mut self) {
        // `if self.waited` returns when the test already reaped this child.
        if self.waited {
            return;
        }
        // `let _ = self.child.kill()` ends the child and ignores an already-ended failure.
        let _killed: std::io::Result<()> = self.child.kill();
        // `let _ = self.child.wait()` reaps it and ignores a wait failure during cleanup.
        let _reaped: std::io::Result<std::process::ExitStatus> = self.child.wait();
    }
}

/// What:
/// Parses the slow helper's marker line into the slow parent's and grandchild's process numbers.
/// `(u32, u32)` is the pair of Windows process numbers;
/// its sibling `Vec<u32>` could not say both are present.
/// Why:
/// The test checks both processes are alive before the ending and gone afterward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSlowPids(markerText: string): [number, number]
/// ```
fn parse_slow_pids(marker_text: &str) -> (u32, u32) {
    // `split_whitespace()` yields the two process numbers in the marker line.
    let mut fields = marker_text.split_whitespace();
    // `parse::<u32>()` reads the slow parent's process number.
    let slow_parent: u32 = fields
        .next()
        .expect("slow marker holds the slow parent process number")
        .parse()
        .expect("slow parent process number is an integer");
    // `parse::<u32>()` reads the grandchild's process number.
    let slow_child: u32 = fields
        .next()
        .expect("slow marker holds the grandchild process number")
        .parse()
        .expect("grandchild process number is an integer");
    // `(slow_parent, slow_child)` returns both numbers.
    return (slow_parent, slow_child);
}

/// A fresh git-status result reaches standard output and its results folder while a slow segment runs,
/// and render shows it.
#[test]
fn results_reach_standard_output_and_render_from_a_real_git_status() {
    // `WindowsWorkerScratch::new` makes the disposable Windows folders and environment.
    let mut scratch: WindowsWorkerScratch =
        WindowsWorkerScratch::new("windows-standard-output-and-render");
    // `scratch.repository` makes a throwaway repository with one commit using plain `git`.
    let repository: PathBuf = scratch.repository("repo");
    // `scratch.write_file` adds one untracked file so the status result has a count to show.
    scratch.write_file(&repository.join("untracked.txt"), "new\n");
    // `slow_marker` is where the slow helper records its process and grandchild numbers.
    let slow_marker: PathBuf = scratch.path().join("slow-started.txt");
    // `test_binary` is this test executable, which the slow segment runs as its helper.
    let test_binary: PathBuf =
        std::env::current_exe().expect("find the Windows worker test binary");
    // `escaped_test_binary` makes that path safe inside the JSONC configuration string.
    let escaped_test_binary: String =
        json_escape(test_binary.to_str().expect("test binary path is UTF-8"));
    // `scratch.write_configuration` writes the minimal configuration under `%APPDATA%`.
    scratch.write_configuration(&slow_configuration(&escaped_test_binary));
    // `scratch.set_variable` switches the slow segment on and gives the helper its marker path.
    scratch.set_variable(SLOW_SWITCH_VARIABLE, "1");
    scratch.set_variable(SLOW_ROLE_VARIABLE, SLOW_ROLE_PARENT);
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    // What:
    // `(mut worker, standard_input, lines)` starts the worker and takes its input pipe and output lines.
    // Why:
    // The test must read the results folder path and result line, run render, then close the input pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [worker, standardInput, lines] = startWorker(scratch, repository);
    // ```
    let (worker, standard_input, lines): (Child, ChildStdin, mpsc::Receiver<String>) =
        start_worker(&scratch, &repository);
    // `worker_guard` ends the worker if an assertion panics before the test waits.
    let mut worker_guard: RunningChildGuard = RunningChildGuard::new(worker);
    // `folder_line` is the worker's first standard-output line.
    let folder_line: String =
        receive_line(&lines, "the worker's results folder line").expect("worker prints its folder");
    // `results_folder` owns the printed path without its line ending.
    let results_folder: PathBuf = PathBuf::from(folder_line.trim());
    // What:
    // `assert_eq!(results_folder.parent(), Some(scratch.temp()))` checks the folder sits in the Windows temporary folder.
    // Why:
    // On Windows the per-user temporary folder holds the results folder when no XDG runtime folder exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(dirname(resultsFolder)).toBe(scratch.temp);
    // ```
    assert_eq!(
        results_folder.parent(),
        Some(scratch.temp()),
        "the results folder sits directly in the per-user temporary folder"
    );
    // `notified_results` counts the non-empty result lines the worker wrote.
    let mut notified_results: usize = 0;
    // What:
    // `wait_until` waits for the git-status result file and at least one result line on standard output.
    // Why:
    // The slow helper keeps the worker running, so both the folder result and its notification must arrive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitFor(() => readResults(resultsFolder).has('git-status') && notifiedResults > 0);
    // ```
    wait_until("the git-status result and its standard-output line", || {
        // `while let Ok(line) = lines.try_recv()` drains every line that has already arrived.
        while let Ok(line) = lines.try_recv() {
            // What:
            // The result line is the fixed word `result`, carrying no hostile segment text.
            // Why:
            // The PowerShell hook acts on each line and repaints from the results folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(line).toBe('result');
            // ```
            assert_eq!(
                line, "result",
                "each fresh result is a result line on standard output"
            );
            // `notified_results += 1` counts this arriving result notification.
            notified_results += 1;
        }
        // `results` reads the current results folder contents.
        let results: BTreeMap<String, String> = read_results(&results_folder);
        // `return results.contains_key("git-status") && notified_results > 0` is the wait condition.
        return results.contains_key("git-status") && notified_results > 0;
    });
    // `results` reads the stored result after the wait.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    // `status_text` borrows the git-status result text from the map.
    let status_text: &str = results
        .get("git-status")
        .expect("the git-status result is stored in the results folder");
    // `assert_eq!` checks the real `git status` text from the throwaway repository.
    // The untracked file draws Starship's untracked mark.
    assert_eq!(status_text, "?");
    // `slow_marker_text` reads the slow helper's process and grandchild numbers.
    let slow_marker_text: String = wait_for_marker_lines(&slow_marker, 1);
    // `(slow_parent, slow_child)` names both descendants the worker started.
    let (slow_parent, slow_child): (u32, u32) = parse_slow_pids(&slow_marker_text);
    // Both slow processes must be alive before the test ends the worker.
    assert!(
        process_is_alive(slow_parent),
        "the slow segment process is alive while the worker runs"
    );
    assert!(
        process_is_alive(slow_child),
        "the slow segment's grandchild is alive while the worker runs"
    );
    // What:
    // `render_command` runs `async-prompt render` with the results folder the worker printed.
    // Why:
    // A repaint in PowerShell runs `render` and must show the fresh result stored by the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rendered = spawnSync(binary, ['render', '--shell', 'powershell', '--window-width', '80', '--exit-status', '0', '--background-jobs', '0', '--results-folder', resultsFolder], { cwd: repository, env: scratch.environment });
    // ```
    let render_output = Command::new(env!("CARGO_BIN_EXE_async-prompt"))
        .args([
            "render",
            "--shell",
            "powershell",
            "--window-width",
            "80",
            "--exit-status",
            "0",
            "--background-jobs",
            "0",
            "--results-folder",
        ])
        .arg(&results_folder)
        .current_dir(&repository)
        .stdin(Stdio::null())
        .env_clear()
        .envs(scratch.environment())
        .output()
        .expect("run async-prompt render on Windows");
    // `render_stdout` decodes the rows render printed.
    let render_stdout: String = String::from_utf8_lossy(&render_output.stdout).into_owned();
    // `assert!` checks render succeeded and printed the git-status result text.
    assert!(
        render_output.status.success(),
        "render succeeds: {}",
        String::from_utf8_lossy(&render_output.stderr)
    );
    assert!(
        render_stdout.contains('?'),
        "render shows the stored git-status result, got: {render_stdout:?}"
    );
    // What:
    // `drop(standard_input)` closes the worker's standard-input pipe, which is end of file for the worker.
    // Why:
    // The worker must remove its results folder and end itself and every process in its job.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // standardInput.end();
    // ```
    drop(standard_input);
    // `status` waits for the worker process to exit and reaps it after end of file.
    let _status = worker_guard.wait_for_exit();
    // `wait_until` waits for the results folder and both descendants to be gone.
    wait_until(
        "the results folder and every worker process to end after standard input closes",
        || {
            return !results_folder.exists()
                && !process_is_alive(slow_parent)
                && !process_is_alive(slow_child);
        },
    );
}

/// The worker and its descendants end when the process holding its standard-input pipe is killed.
#[test]
fn worker_and_descendants_end_when_the_pipe_holder_is_killed() {
    // `WindowsWorkerScratch::new` makes the disposable Windows folders and environment.
    let mut scratch: WindowsWorkerScratch = WindowsWorkerScratch::new("windows-pipe-holder-killed");
    // `scratch.repository` makes a throwaway repository with one commit.
    let repository: PathBuf = scratch.repository("repo");
    // `slow_marker` is where the slow helper records its process and grandchild numbers.
    let slow_marker: PathBuf = scratch.path().join("slow-started.txt");
    // `holder_ready` is where the pipe holder writes the worker's process number and results folder.
    let holder_ready: PathBuf = scratch.path().join("holder-ready.txt");
    // `test_binary` is this test executable, which the slow segment and the holder run as helpers.
    let test_binary: PathBuf =
        std::env::current_exe().expect("find the Windows worker test binary");
    // `escaped_test_binary` makes that path safe inside the JSONC configuration string.
    let escaped_test_binary: String =
        json_escape(test_binary.to_str().expect("test binary path is UTF-8"));
    // `scratch.write_configuration` writes the minimal configuration under `%APPDATA%`.
    scratch.write_configuration(&slow_configuration(&escaped_test_binary));
    // `scratch.set_variable` switches the slow segment on and gives the helper its marker path.
    scratch.set_variable(SLOW_SWITCH_VARIABLE, "1");
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    // What:
    // `holder_command` starts this test binary as the pipe holder with its own role variables.
    // Why:
    // Killing the holder process closes the standard-input pipe the way a killed shell does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = spawn(testBinary, ['--exact', PIPE_HOLDER_HELPER_TEST_NAME, '--nocapture'], { env: {...} });
    // ```
    let mut holder_command: Command = Command::new(&test_binary);
    // `.args(["--exact", PIPE_HOLDER_HELPER_TEST_NAME, "--nocapture"])` runs only the helper test.
    holder_command.args(["--exact", PIPE_HOLDER_HELPER_TEST_NAME, "--nocapture"]);
    // `.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())` keeps the helper off the console.
    holder_command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // What:
    // `.env_clear().envs(scratch.environment())` gives the holder only fixture variables,
    // and the four `.env(...)` calls name its role, the worker binary, the folder and the ready marker.
    // Why:
    // The holder must start the real worker in the throwaway repository and publish what it started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holderCommand.env = { ...scratch.environment, PIPE_HOLDER_VARIABLE: '1', HOLDER_BINARY_VARIABLE: binary, HOLDER_FOLDER_VARIABLE: repository, HOLDER_READY_VARIABLE: holderReady };
    // ```
    holder_command
        .env_clear()
        .envs(scratch.environment())
        .env(PIPE_HOLDER_VARIABLE, "1")
        .env(HOLDER_BINARY_VARIABLE, env!("CARGO_BIN_EXE_async-prompt"))
        .env(HOLDER_FOLDER_VARIABLE, &repository)
        .env(HOLDER_READY_VARIABLE, &holder_ready);
    // `holder` is the started pipe-holder process.
    let holder: Child = holder_command
        .spawn()
        .expect("start the Windows worker pipe holder");
    // `holder_guard` ends the holder if an assertion panics before the kill step.
    let mut holder_guard: RunningChildGuard = RunningChildGuard::new(holder);
    // `holder_ready_text` waits for the holder's ready marker.
    let holder_ready_text: String = wait_for_marker_lines(&holder_ready, 2);
    // `ready_lines` splits the marker into its process number line and results folder line.
    let ready_lines: Vec<&str> = holder_ready_text.lines().collect();
    // `worker_pid` is the worker process number the holder published.
    let worker_pid: u32 = ready_lines[0]
        .trim()
        .parse()
        .expect("holder ready marker holds the worker process number");
    // `results_folder` is the results folder path the holder read from the worker.
    let results_folder: PathBuf = PathBuf::from(ready_lines[1].trim());
    // `slow_marker_text` waits for the slow helper's marker with both descendant numbers.
    let slow_marker_text: String = wait_for_marker_lines(&slow_marker, 1);
    // `(slow_parent, slow_child)` names both descendants the worker started.
    let (slow_parent, slow_child): (u32, u32) = parse_slow_pids(&slow_marker_text);
    // All three processes must be alive before the holder is killed.
    assert!(
        process_is_alive(worker_pid),
        "the worker is alive while the pipe holder runs"
    );
    assert!(
        process_is_alive(slow_parent),
        "the slow segment process is alive while the pipe holder runs"
    );
    assert!(
        process_is_alive(slow_child),
        "the slow segment's grandchild is alive while the pipe holder runs"
    );
    assert!(
        results_folder.exists(),
        "the worker's results folder exists while the pipe holder runs"
    );
    // What:
    // `holder_guard.kill_now()` kills the process holding the worker's standard-input pipe from outside and reaps it.
    // Why:
    // The design says the worker and everything it started end when the shell holding its pipe dies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holder.kill();
    // await holder.wait();
    // ```
    let _holder_status = holder_guard.kill_now();
    // `wait_until` waits for the worker, both descendants and the results folder to be gone.
    wait_until(
        "the worker, its slow descendants and its results folder to end after the pipe holder is killed",
        || {
            return !process_is_alive(worker_pid)
                && !process_is_alive(slow_parent)
                && !process_is_alive(slow_child)
                && !results_folder.exists();
        },
    );
}

/// What:
/// The test entry point the parent's spawned pipe-holder helper runs.
/// Why:
/// One test binary plays the pipe holder in its own process,
/// and this test does nothing in an ordinary run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('Windows worker pipe-holder helper role', () => runPipeHolderIfAsked());
/// ```
#[test]
fn windows_worker_helper_pipe_holder() {
    // `run_pipe_holder_if_asked` returns immediately unless its role variable is set.
    run_pipe_holder_if_asked();
}

/// What:
/// The test entry point the worker runs as its configured slow segment and grandchild.
/// Why:
/// One test binary plays the slow process and its child,
/// and this test does nothing in an ordinary run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('Windows worker slow-segment helper role', () => runSlowSegmentIfAsked());
/// ```
#[test]
fn windows_worker_helper_slow_segment() {
    // `run_slow_segment_if_asked` returns immediately unless its slow-role variable is set.
    run_slow_segment_if_asked();
}
