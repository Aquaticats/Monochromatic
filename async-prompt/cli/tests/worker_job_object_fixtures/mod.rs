#![allow(dead_code)]
//! What:
//! Shared fixtures for the Windows job-object test:
//! a disposable scratch folder,
//! helper test processes that play the worker,
//! its child and its grandchild,
//! and bounded process-liveness checks.
//! Why:
//! The test must show real child and grandchild processes end with the worker
//! after both an ordinary exit and a kill,
//! while leaving no fixture behind.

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

/// Import the environment readers.
/// What:
/// `std::env` reads the role and marker paths the parent test hands each helper process.
/// Why:
/// Each helper process learns what to do and where to write through environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env holds the role and marker paths.
/// ```
use std::env;

/// Import the file functions.
/// What:
/// `std::fs` creates the scratch folder and writes and reads the marker files.
/// Why:
/// The parent and the helper processes pass process numbers and the go-ahead through files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` its owned sibling.
/// Why:
/// Marker paths are built once and lent to file and process helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the child process type and its command builder.
/// What:
/// `Command` describes the test binary invoked as a helper role,
/// and `Child` is its running handle.
/// Why:
/// The test starts the same test binary again as the worker,
/// child and grandchild processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
};

/// Import the thread sleep function.
/// What:
/// `std::thread::sleep` pauses a helper or polling loop for a span of time.
/// Why:
/// Long-lived helper roles wait without spinning,
/// and bounded waits pause between looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await new Promise((resolve) => setTimeout(resolve, ms));
/// ```
use std::thread;

/// Import the clock types.
/// What:
/// `Duration` is a span of time and `Instant` a moment on the monotonic clock.
/// Why:
/// Every wait for a marker or process ending has a deadline so no test waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() gives the clock.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the worker's job object guard.
/// What:
/// `hold_this_worker_and_its_descendants_in_a_job_object` creates the job,
/// assigns this process to it and holds its handle for the process's life.
/// Why:
/// The helper worker runs the exact job-object function the real worker runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdThisWorkerAndItsDescendantsInAJobObject } from '../src/running_a_prompt_worker/keeping_this_worker_in_a_job_object.ts';
/// ```
use async_prompt::running_a_prompt_worker::keeping_this_worker_in_a_job_object::hold_this_worker_and_its_descendants_in_a_job_object;

/// Import the Win32 handle closing call.
/// What:
/// `CloseHandle` releases the process handle opened for a liveness check.
/// Why:
/// Each liveness check must close the handle it opened so no kernel handle leaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native handle is closed after the check.
/// ```
use windows::Win32::Foundation::CloseHandle;

/// Import the Windows process liveness calls and access right.
/// What:
/// `OpenProcess` opens a handle to a process number,
/// `GetExitCodeProcess` reads whether that process still runs,
/// and `PROCESS_QUERY_LIMITED_INFORMATION` requests only the right to query it.
/// Why:
/// The test checks that the child and grandchild are alive before the ending and gone after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native addon would call OpenProcess and GetExitCodeProcess.
/// ```
use windows::Win32::System::Threading::{
    GetExitCodeProcess,
    OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

/// What:
/// The exact name of the helper test the parent runs in a spawned test binary.
/// Why:
/// The spawned binary runs only that test,
/// which dispatches on the role environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_TEST_NAME = 'worker_and_its_descendants_helper_role';
/// ```
pub const HELPER_TEST_NAME: &str = "worker_and_its_descendants_helper_role";

/// What:
/// The environment variable that names the helper's role:
/// `worker`,
/// `child` or `grandchild`.
/// Why:
/// One helper test function acts as whichever process the parent starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROLE_VARIABLE = 'ASYNC_PROMPT_TEST_JOB_OBJECT_ROLE';
/// ```
pub const ROLE_VARIABLE: &str = "ASYNC_PROMPT_TEST_JOB_OBJECT_ROLE";

/// What:
/// The environment variable naming the file where the worker writes its child and grandchild process numbers.
/// Why:
/// The parent waits for that file to learn which processes must end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READY_FILE_VARIABLE = 'ASYNC_PROMPT_TEST_JOB_OBJECT_READY_FILE';
/// ```
const READY_FILE_VARIABLE: &str = "ASYNC_PROMPT_TEST_JOB_OBJECT_READY_FILE";

/// What:
/// The environment variable naming the file the parent creates to let the worker exit normally.
/// Why:
/// That file keeps the worker alive while the parent confirms its child and grandchild are running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GO_FILE_VARIABLE = 'ASYNC_PROMPT_TEST_JOB_OBJECT_GO_FILE';
/// ```
const GO_FILE_VARIABLE: &str = "ASYNC_PROMPT_TEST_JOB_OBJECT_GO_FILE";

/// What:
/// The environment variable naming the file where the child writes the grandchild's process number.
/// Why:
/// The worker and parent both need that number to check the grandchild stays alive until the ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRANDCHILD_PID_FILE_VARIABLE = 'ASYNC_PROMPT_TEST_JOB_OBJECT_GRANDCHILD_PID_FILE';
/// ```
const GRANDCHILD_PID_FILE_VARIABLE: &str = "ASYNC_PROMPT_TEST_JOB_OBJECT_GRANDCHILD_PID_FILE";

/// What:
/// The environment variable that tells the worker whether to exit normally or wait to be killed.
/// Why:
/// The two tests exercise both endings of the same worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDING_VARIABLE = 'ASYNC_PROMPT_TEST_JOB_OBJECT_ENDING';
/// ```
const ENDING_VARIABLE: &str = "ASYNC_PROMPT_TEST_JOB_OBJECT_ENDING";

/// What:
/// The ending value that makes the worker wait for the parent's go file and then return.
/// Why:
/// The normal-exit test needs the worker to end on its own with a successful exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDING_EXITS_NORMALLY = 'exits-normally';
/// ```
const ENDING_EXITS_NORMALLY: &str = "exits-normally";

/// What:
/// The Windows process still-running exit code.
/// It is the `STILL_ACTIVE` value (259) from the Windows API documentation for `GetExitCodeProcess`.
/// Why:
/// `GetExitCodeProcess` returns this value only while the process has not ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STILL_ACTIVE_EXIT_CODE = 259;
/// ```
const STILL_ACTIVE_EXIT_CODE: u32 = 259;

/// What:
/// The longest a test waits for a marker,
/// an exit or a process ending.
/// Why:
/// A bug must fail the test within a bounded time rather than hang the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_DEADLINE = A_HANG;
/// ```
const WAIT_DEADLINE: Duration = A_HANG;

/// What:
/// The pause between two polls in a bounded wait.
/// Why:
/// The pause lets a fast process exit be noticed without spinning the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL = 10;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
/// Which way the test ends its worker process.
/// Why:
/// One test lets the worker return by itself and the other kills it from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerEnding = 'exits-normally' | 'killed';
/// ```
#[derive(Clone, Copy)]
pub enum WorkerEnding {
    /// The worker returns from its helper test and ends with a successful status.
    ExitsNormally,
    /// The parent terminates the worker process from outside.
    Killed,
}

/// What:
/// One disposable scratch folder for the job-object tests.
/// Why:
/// Marker files live under the package's build folder and are removed when the test value drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JobObjectTestScratch {
///   readonly folder: string;
/// }
/// ```
pub struct JobObjectTestScratch {
    /// The disposable folder holding this test's marker files.
    folder: PathBuf,
}

impl JobObjectTestScratch {
    /// What:
    /// Creates one fresh scratch folder for the named test.
    /// Why:
    /// Two tests or two runs must never share marker files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function createScratch(name: string): JobObjectTestScratch
    /// ```
    pub fn new(name: &str) -> JobObjectTestScratch {
        // `env!("CARGO_MANIFEST_DIR")` is the package folder known when the test is built.
        let scratch_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("worker-job-object-test-scratch");
        // `create_dir_all` makes the scratch root and any missing parent folders.
        fs::create_dir_all(&scratch_root).expect("make job object test scratch root");
        // `SystemTime::now()` and `duration_since` give a unique clock suffix for the folder name.
        let unique: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        // `format!` joins the test name, process number and clock suffix into one folder name.
        let folder_name: String = format!("{name}-{}-{unique}", std::process::id());
        let folder: PathBuf = scratch_root.join(folder_name);
        // `create_dir_all` makes this test's own folder.
        fs::create_dir_all(&folder).expect("make job object test scratch folder");
        // `JobObjectTestScratch { folder }` wraps the new folder for its drop cleanup.
        return JobObjectTestScratch {
            folder,
        };
    }

    /// What:
    /// Builds the path of one marker file inside this scratch folder.
    /// Why:
    /// The parent and helper processes take the marker paths from one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function markerPath(name: string): string { return join(this.folder, name); }
    /// ```
    pub fn marker_path(
        &self,
        name: &str,
    ) -> PathBuf {
        // `join` adds the marker file name below the scratch folder.
        return self.folder.join(name);
    }
}

impl Drop for JobObjectTestScratch {
    /// What:
    /// Removes the scratch folder and its marker files when the test ends.
    /// Why:
    /// A failing assertion still drops the fixture,
    /// leaving no marker files under the build folder.
    fn drop(&mut self) {
        // `let _ = ...` discards a cleanup failure so it cannot hide the test's own failure.
        let _removed: std::io::Result<()> = fs::remove_dir_all(&self.folder);
    }
}

/// What:
/// Waits until a condition is true or fails the test after the deadline.
/// `condition` is a closure re-evaluated between short sleeps.
/// Why:
/// Every marker and process wait needs a deadline so a fault fails instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntil(description: string, condition: () => boolean): void
/// ```
pub fn wait_until(
    description: &str,
    mut condition: impl FnMut() -> bool,
) {
    // `Instant::now() + WAIT_DEADLINE` is the moment after which the wait fails.
    let deadline: Instant = Instant::now() + WAIT_DEADLINE;
    // `loop` checks the condition, then sleeps until the next poll or panics at the deadline.
    loop {
        // `condition()` runs the current check.
        if condition() {
            return;
        }
        // `if Instant::now() >= deadline` tests whether the wait has run out.
        if Instant::now() >= deadline {
            // `panic!` fails the test with the description of what never happened.
            panic!("timed out waiting for {description}");
        }
        // `thread::sleep(POLL_INTERVAL)` pauses before the next check.
        thread::sleep(POLL_INTERVAL);
    }
}

/// What:
/// Spawns the test binary again to run one helper role.
/// `role` is `worker`,
/// `child` or `grandchild`;
/// `extra_environment` holds marker paths for that role.
/// Why:
/// Real separate processes are needed to show the job object ends the worker's descendants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnHelper(role: string, extraEnvironment: [string, string][]): ChildProcess
/// ```
fn spawn_helper(
    role: &str,
    extra_environment: &[(&str, &str)],
) -> Child {
    // `env::current_exe()` gives this test binary's path for the helper process.
    let test_executable: PathBuf = env::current_exe().expect("find the test binary's own path");
    // What:
    // `Command::new(&test_executable)` describes starting this same test binary.
    // Why:
    // The helper role lives in the same test binary, so no extra program is built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand(process.execPath);
    // ```
    let mut command: Command = Command::new(&test_executable);
    // What:
    // `.arg("--exact").arg(HELPER_TEST_NAME).arg("--nocapture")` runs only the helper test.
    // Why:
    // The spawned binary must run the role function and not the parent tests again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['--exact', HELPER_TEST_NAME, '--nocapture']);
    // ```
    command
        .arg("--exact")
        .arg(HELPER_TEST_NAME)
        .arg("--nocapture");
    // What:
    // `.env(ROLE_VARIABLE, role)` tells the helper test which process role to play.
    // Why:
    // One test function dispatches on the role variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env[ROLE_VARIABLE] = role;
    // ```
    command.env(ROLE_VARIABLE, role);
    // `for` walks each marker path pair and sets it in the child's environment.
    for (name, value) in extra_environment {
        command.env(name, value);
    }
    // What:
    // `.spawn()` starts the helper process and returns its handle.
    // Why:
    // The parent keeps the worker handle to wait for an exit or kill it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.spawn();
    // ```
    return command.spawn().expect("start helper test process");
}

/// What:
/// Checks whether a Windows process number still names a running process.
/// `true` means the process has not ended;
/// a missing process answers `false`.
/// Why:
/// The test checks the child and grandchild are alive before the worker ends and gone after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processIsAlive(processId: number): boolean {
///   try {
///     const handle = openProcess(QUERY_LIMITED_INFORMATION, processId);
///     const code = exitCodeOf(handle);
///     closeHandle(handle);
///     return code === STILL_ACTIVE;
///   } catch { return false; }
/// }
/// ```
pub fn process_is_alive(process_id: u32) -> bool {
    // What:
    // `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)` opens a query handle.
    // The `unsafe` is required because the Win32 call takes and returns raw handles.
    // Why:
    // A process that has ended and lost every handle cannot be opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, processId);
    // ```
    let opened = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) };
    // `match` takes the handle out or answers `false` when the process is gone.
    let process_handle = match opened {
        // `Ok(handle)` is the opened query handle.
        Ok(handle) => handle,
        // `Err(_)` means no process with that number can be opened.
        Err(_) => return false,
    };
    // What:
    // `exit_code` is the storage `GetExitCodeProcess` fills with the process's status.
    // Why:
    // `STILL_ACTIVE` means the process is running and any other value means it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exitCode = 0;
    // ```
    let mut exit_code: u32 = 0;
    // What:
    // `GetExitCodeProcess(process_handle, &mut exit_code)` reads the current exit code.
    // Why:
    // The code tells a running process from an ended one whose handle still exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const query = getExitCodeProcess(handle, exitCode);
    // ```
    let query = unsafe { GetExitCodeProcess(process_handle, &mut exit_code) };
    // `CloseHandle(process_handle)` releases the query handle.
    let _closed: windows::core::Result<()> = unsafe { CloseHandle(process_handle) };
    // `query.is_ok() && exit_code == STILL_ACTIVE_EXIT_CODE` answers whether it still runs.
    return query.is_ok() && exit_code == STILL_ACTIVE_EXIT_CODE;
}

/// What:
/// Runs the worker's ending test:
/// starts a worker,
/// confirms its child and grandchild run,
/// ends the worker the chosen way,
/// and checks both descendants are gone.
/// `ending` says whether the worker exits by itself or is killed from outside.
/// Why:
/// Both windows of the job object's kill-on-close promise must be shown with real processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkWorkerEnding(ending: WorkerEnding): void
/// ```
pub fn check_worker_ending(ending: WorkerEnding) {
    // What:
    // `scratch` makes this test's disposable folder under the build directory.
    // Why:
    // The marker files are the only state the parent and helper processes share.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = JobObjectTestScratch.new(ending);
    // ```
    let scratch: JobObjectTestScratch = JobObjectTestScratch::new(match ending {
        // `ExitsNormally` names the folder for the normal-exit test.
        WorkerEnding::ExitsNormally => "worker-exits-normally",
        // `Killed` names the folder for the killed worker test.
        WorkerEnding::Killed => "worker-is-killed",
    });
    // `marker_path` builds the ready file path the worker writes after starting its child.
    let ready_file: PathBuf = scratch.marker_path("worker-ready.txt");
    // `marker_path` builds the go file path the parent writes for a normal worker exit.
    let go_file: PathBuf = scratch.marker_path("parent-go.txt");
    // `marker_path` builds the file path where the child writes the grandchild's process number.
    let grandchild_pid_file: PathBuf = scratch.marker_path("grandchild-pid.txt");
    // `to_str().expect(...)` lends each marker path as text for the child environment.
    let ready_text: &str = ready_file.to_str().expect("ready marker path is UTF-8");
    let go_text: &str = go_file.to_str().expect("go marker path is UTF-8");
    let grandchild_text: &str = grandchild_pid_file
        .to_str()
        .expect("grandchild pid path is UTF-8");
    // `ending_text` tells the worker whether to wait for the kill or return after the go file.
    let ending_text: &str = match ending {
        // The normal ending value.
        WorkerEnding::ExitsNormally => ENDING_EXITS_NORMALLY,
        // Any other value makes the worker wait until the parent kills it.
        WorkerEnding::Killed => "killed",
    };
    // What:
    // `worker` is the spawned helper process playing the worker, with its job object.
    // Why:
    // The test needs its handle to wait for a normal exit or kill it from outside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worker = spawnHelper('worker', [...]);
    // ```
    let mut worker: Child = spawn_helper(
        "worker",
        &[
            (READY_FILE_VARIABLE, ready_text),
            (GO_FILE_VARIABLE, go_text),
            (GRANDCHILD_PID_FILE_VARIABLE, grandchild_text),
            (ENDING_VARIABLE, ending_text),
        ],
    );
    // What:
    // `ready_content` is the text the worker eventually writes into the ready file.
    // Why:
    // It lists the child and grandchild process numbers the job object must end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let readyContent = '';
    // ```
    let mut ready_content: String = String::new();
    // `wait_until` waits for the worker to write both numbers into the ready file.
    wait_until(
        "the worker's ready file names its child and grandchild",
        || {
            // `fs::read_to_string(&ready_file)` reads the file or gives the absent error.
            let content: Result<String, std::io::Error> = fs::read_to_string(&ready_file);
            // `match` keeps non-empty content and otherwise leaves the condition false.
            match content {
                // `Ok(text)` with two fields is the worker's ready line.
                Ok(text) if text.split_whitespace().count() == 2 => {
                    // `text.clone()` copies the ready line for the test to parse after the wait.
                    ready_content = text.clone();
                    // `return true` tells the wait to return.
                    return true;
                }
                // Anything else means the worker has not finished writing yet.
                _ => return false,
            }
        },
    );
    // What:
    // `fields` splits the ready line into its two process numbers.
    // Why:
    // The test needs both numbers to check they are alive and later gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = readyContent.trim().split(/\s+/);
    // ```
    let fields: Vec<&str> = ready_content.split_whitespace().collect();
    // `parse().expect(...)` reads each field into a `u32` process number.
    let child_pid: u32 = fields[0]
        .parse()
        .expect("child process number is an integer");
    let grandchild_pid: u32 = fields[1]
        .parse()
        .expect("grandchild process number is an integer");
    // What:
    // `assert!` checks both descendants are alive before the worker ends.
    // Why:
    // Checking only after the ending could pass when no child ever ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!processIsAlive(childPid)) throw new Error('child did not start');
    // if (!processIsAlive(grandchildPid)) throw new Error('grandchild did not start');
    // ```
    assert!(
        process_is_alive(child_pid),
        "the worker's child is running before the worker ends"
    );
    assert!(
        process_is_alive(grandchild_pid),
        "the worker's grandchild is running before the worker ends"
    );
    // What:
    // `match ending` ends the worker normally or by killing it from outside.
    // Why:
    // The job object must clean up the descendants in both endings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ending === 'exits-normally') { writeSync(goFile, ''); await waitForExit(worker); }
    // else { worker.kill(); await waitForExit(worker); }
    // ```
    match ending {
        // `ExitsNormally` writes the go file and waits for the worker's own successful exit.
        WorkerEnding::ExitsNormally => {
            // `fs::write(&go_file, "")` tells the worker it may return now.
            fs::write(&go_file, "").expect("write the normal-exit go marker");
            // `wait_until` waits for the worker process to end by itself.
            wait_until("the worker to exit normally", || {
                // `worker.try_wait()` checks for an exit without blocking.
                match worker.try_wait() {
                    // `Ok(Some(_))` means the process already ended.
                    Ok(Some(_status)) => return true,
                    // `Ok(None)` and `Err(_)` mean it has not been reaped yet.
                    _ => return false,
                }
            });
            // What:
            // `worker.wait()` reaps the exited worker and returns its status.
            // Why:
            // The normal-exit test checks the worker ended with a successful status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = worker.wait();
            // ```
            let status: std::process::ExitStatus =
                worker.wait().expect("reap the normally exiting worker");
            // `assert!` fails when the normal worker did not end successfully.
            assert!(
                status.success(),
                "the worker exits normally with a successful status: {status}"
            );
        }
        // `Killed` ends the worker from outside with the child handle.
        WorkerEnding::Killed => {
            // What:
            // `.kill()` terminates the worker process the way an outside kill does.
            // Why:
            // The killed-worker test must show the job object still ends its descendants.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // worker.kill();
            // ```
            let killed: std::io::Result<()> = worker.kill();
            // `expect` fails loudly if the worker could not be killed.
            killed.expect("kill the worker process");
            // `worker.wait()` reaps the killed worker before the descendant check.
            let _status: std::process::ExitStatus = worker.wait().expect("reap the killed worker");
        }
    }
    // What:
    // `wait_until` waits for both descendants to be gone after the worker ended.
    // Why:
    // Both the direct child and the grandchild must be ended by the job object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitUntil('child and grandchild gone', () => !processIsAlive(childPid) && !processIsAlive(grandchildPid));
    // ```
    wait_until(
        "the worker's child and grandchild to end after the worker ends",
        || {
            // `!process_is_alive(...)` asks whether each process number has ended.
            return !process_is_alive(child_pid) && !process_is_alive(grandchild_pid);
        },
    );
}

/// What:
/// Runs the helper role named by the role environment variable,
/// or returns in a normal test run.
/// Why:
/// The helper test function is part of the normal test binary but does work only when spawned.
pub fn run_helper_role_from_environment() {
    // What:
    // `env::var(ROLE_VARIABLE)` reads the role text or a missing-variable error.
    // `let Ok(role) = ... else { return; }` returns quietly during the ordinary test run.
    // Why:
    // The test binary runs this helper test normally too, and it must pass without doing any work.
    let Ok(role) = env::var(ROLE_VARIABLE) else {
        return;
    };
    // `match` dispatches the three process roles.
    match role.as_str() {
        // `"worker"` runs the process that holds the job object.
        "worker" => run_worker_role(),
        // `"child"` runs the worker's direct child, which starts the grandchild.
        "child" => run_child_role(),
        // `"grandchild"` runs the grandchild that waits until the job ends it.
        "grandchild" => run_grandchild_role(),
        // Any other value is not a role this fixture knows.
        _ => {}
    }
}

/// What:
/// Names the grandchild process number file from the environment.
/// Why:
/// Both the worker and the child need the same marker path.
fn grandchild_pid_file_from_environment() -> PathBuf {
    // What:
    // `env::var(GRANDCHILD_PID_FILE_VARIABLE)` reads the marker path text.
    // Why:
    // The environment is how one helper process hands the path to another.
    let path_text: String =
        env::var(GRANDCHILD_PID_FILE_VARIABLE).expect("grandchild pid marker variable is set");
    // `PathBuf::from` owns the path text as a path.
    return PathBuf::from(path_text);
}

/// What:
/// Runs the helper process that holds the job object,
/// starts a child and records both process numbers.
/// Why:
/// This is the worker in the test:
/// it holds its own job and starts the child before any ending.
fn run_worker_role() {
    // What:
    // `_worker_job_object` holds the job object for the worker process's whole life.
    // Why:
    // Its handle stays open until this process exits, when Windows closes it and ends the job.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workerJobObject = holdThisWorkerAndItsDescendantsInAJobObject();
    // ```
    let _worker_job_object = hold_this_worker_and_its_descendants_in_a_job_object()
        .expect("create and join the worker's job object");
    // `grandchild_pid_file` is the path the child writes the grandchild's process number into.
    let grandchild_pid_file: PathBuf = grandchild_pid_file_from_environment();
    // `grandchild_pid_text` lends that path as text for the child's environment.
    let grandchild_pid_text: &str = grandchild_pid_file
        .to_str()
        .expect("grandchild pid marker path is UTF-8");
    // What:
    // `child_process` is the spawned child helper process.
    // Why:
    // The worker starts a real child after joining the job so the test covers inheritance.
    let child_process: Child = spawn_helper(
        "child",
        &[(GRANDCHILD_PID_FILE_VARIABLE, grandchild_pid_text)],
    );
    // `child_process.id()` reads the child's Windows process number.
    let child_pid: u32 = child_process.id();
    // What:
    // `std::mem::forget(child_process)` keeps the handle past this call without waiting.
    // Why:
    // Windows has no zombie processes, and the job object ends the child when this worker ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Keep the child process handle open without waiting.
    // ```
    std::mem::forget(child_process);
    // `wait_until` waits for the child to write the grandchild's process number.
    wait_until("the child to write the grandchild's process number", || {
        // `fs::read_to_string(&grandchild_pid_file)` reads the number file when it exists.
        let content: Result<String, std::io::Error> = fs::read_to_string(&grandchild_pid_file);
        // `match` accepts a non-empty file whose text parses as a process number.
        match content {
            // `Ok(text)` is present; `trim().parse::<u32>().is_ok()` checks it is a number.
            Ok(text) => return text.trim().parse::<u32>().is_ok(),
            // Any error means the child has not written it yet.
            Err(_) => return false,
        }
    });
    // `fs::read_to_string` reads the finished grandchild process number file.
    let grandchild_pid_content: String =
        fs::read_to_string(&grandchild_pid_file).expect("read the grandchild pid marker");
    // `parse().expect(...)` turns the trimmed text into the grandchild's process number.
    let grandchild_pid: u32 = grandchild_pid_content
        .trim()
        .parse()
        .expect("grandchild process number is an integer");
    // What:
    // `ready_file` is the marker path where the worker writes both process numbers.
    // Why:
    // The parent waits on this file before ending the worker.
    let ready_file_text: String =
        env::var(READY_FILE_VARIABLE).expect("ready marker variable is set");
    let ready_file: PathBuf = PathBuf::from(ready_file_text);
    // What:
    // `format!("{child_pid} {grandchild_pid}\n")` builds the two-number ready line.
    // Why:
    // The parent parses both process numbers from this file.
    let ready_line: String = format!("{child_pid} {grandchild_pid}\n");
    // `fs::write` writes the ready line for the parent to read.
    fs::write(&ready_file, ready_line).expect("write the worker's ready marker");
    // What:
    // `ending` reads whether this worker exits normally or waits to be killed.
    // Why:
    // The-two tests use the same worker role with different endings.
    let ending: String = env::var(ENDING_VARIABLE).expect("ending variable is set");
    // `if ending == ENDING_EXITS_NORMALLY` lets the normal worker wait for the parent's go file.
    if ending == ENDING_EXITS_NORMALLY {
        // `go_file_text` is the path the parent writes once it has checked both descendants.
        let go_file_text: String = env::var(GO_FILE_VARIABLE).expect("go marker variable is set");
        let go_file: PathBuf = PathBuf::from(go_file_text);
        // What:
        // `wait_until` holds the worker here until the parent writes the go file.
        // Why:
        // The parent must see the child and grandchild alive before the worker exits.
        wait_until("the parent's go marker", || {
            // `go_file.exists()` answers whether the parent has written the go marker.
            return go_file.exists();
        });
        // Returning ends this helper test normally, so Windows closes the job handle at process exit.
        return;
    }
    // `loop { thread::sleep(...) }` keeps the killed-worker helper alive until the parent kills it.
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

/// What:
/// Runs the helper process that is the worker's direct child and starts the grandchild.
/// Why:
/// The job object must end not only the worker's child but also the grandchild below it.
fn run_child_role() {
    // What:
    // `grandchild_process` is the spawned grandchild helper process.
    // Why:
    // The grandchild must be alive when the worker's job handle closes.
    let grandchild_process: Child = spawn_helper("grandchild", &[]);
    // `grandchild_process.id()` reads the grandchild's process number.
    let grandchild_pid: u32 = grandchild_process.id();
    // What:
    // `std::mem::forget(grandchild_process)` keeps the handle past this call without waiting.
    // Why:
    // Windows has no zombie processes, and the job object ends the grandchild when the worker ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Keep the grandchild process handle open without waiting.
    // ```
    std::mem::forget(grandchild_process);
    // `pid_file` is the marker path where the child writes that process number.
    let pid_file: PathBuf = grandchild_pid_file_from_environment();
    // What:
    // `grandchild_pid.to_string()` converts the number to file text.
    // Why:
    // The worker and parent parse the grandchild's process number from this marker.
    let pid_text: String = grandchild_pid.to_string();
    // `fs::write` writes the grandchild's process number for the worker to read.
    fs::write(&pid_file, pid_text).expect("write the grandchild's process number");
    // `loop { thread::sleep(...) }` keeps the child alive until the job ends it.
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

/// What:
/// Runs the helper process that is the worker's grandchild.
/// Why:
/// The job object must end this process too,
/// which was started by the worker's child.
fn run_grandchild_role() {
    // `loop { thread::sleep(...) }` keeps the grandchild alive until the job ends it.
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}
