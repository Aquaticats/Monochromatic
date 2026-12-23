//! What:
//!  The commit services one latency run starts for its wrapped commit repositories.
//! Why:
//!  each worktree gets one service in a private runtime directory of the run,
//!  and the benchmark stops every service before removing the scratch tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { makeService, type PerfService } from './native-perf-service.ts';
//! ```

/// What:
///  `adopt` takes ownership of the child the standard library started.
/// Why:
///  the service children wait through the program watcher and are ended before their runtime is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// What:
///  `spawn_retrying_without_blocking` starts the service with the shared refused-start retry.
/// Why:
///  program control belongs to the program-watching crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// What:
///  `SERVICE_WORDS` is the wrapper's own service mode word list.
/// Why:
///  the program name and service words come from the linked wrapper rather than a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_MODE_WORDS } from '../e2e/service-launch-fixture.ts';
/// ```
use git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS;
/// What:
///  `instance_of` names a worktree's service instance from its Git directory.
/// Why:
///  the wrapper derives the socket from the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { instanceOf } from '../e2e/service-launch-fixture.ts';
/// ```
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
/// What:
///  `RunRequest` and `run_command` start the traced-service stop helper.
/// Why:
///  a traced service is ended through its parent tracee stop call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-perf-verification-process.ts';
/// ```
use crate::measure_git_command::{
    RunRequest,
    run_command,
};
/// What:
///  `MeasureGitError` is the shared failure returned by service setup and stop.
/// Why:
///  serve and stop propagate one typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message);
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `SERVICE_LOG_NAME` is the file receiving each service's standard error.
/// Why:
///  the service's landing lines are read from that file after measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_LOG_NAME } from './native-perf-evidence.ts';
/// ```
use crate::measure_git_evidence::SERVICE_LOG_NAME;
/// What:
///  `strace_arguments` wraps a traced service with the reference trace options.
/// Why:
///  traced services are started through strace with the same option order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { straceArguments } from './native-perf-git.ts';
/// ```
use crate::measure_git_git::strace_arguments;
/// What:
///  `DirBuilderExt` creates the socket directory with private permissions.
/// Why:
///  the runtime socket directory belongs to the current user only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// What:
///  `OsStrExt` counts the socket path bytes the kernel address can hold.
/// Why:
///  a path over 107 bytes cannot bind a Unix socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.byteLength(socket)
/// ```
use std::os::unix::ffi::OsStrExt;
/// What:
///  `Path` and `PathBuf` name the runtime,
///  root,
///  program and sockets.
/// Why:
///  every path is passed explicitly and no process directory changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Command`,
///  `Stdio` and `OpenOptions` build and start one service process.
/// Why:
///  the service's streams and log descriptor follow the reference setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// import { open } from 'node:fs/promises';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// What:
///  `Duration` and `Instant` bound the wait for a listening socket.
/// Why:
///  a service that never listens fails at the reference deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() + START_DEADLINE_MILLISECONDS
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  `START_DEADLINE_MILLISECONDS` is how long the benchmark waits for a service socket.
/// Why:
///  a service that does not listen within thirty seconds fails the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_DEADLINE_MILLISECONDS = 30_000;
/// ```
const START_DEADLINE_MILLISECONDS: u64 = 30_000;

/// What:
///  `START_POLL_MILLISECONDS` is the pause between listening attempts.
/// Why:
///  the wait polls without a busy loop while the service starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_POLL_MILLISECONDS = 10;
/// ```
const START_POLL_MILLISECONDS: u64 = 10;

/// What:
///  `SOCKET_DIRECTORY` is the subdirectory of the runtime directory holding service sockets.
/// Why:
///  the wrapper looks for each worktree's socket under that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOCKET_DIRECTORY = 'monochromatic-git-policy-cli';
/// ```
const SOCKET_DIRECTORY: &str = "monochromatic-git-policy-cli";

/// What:
///  `SOCKET_PATH_LIMIT` is the longest Unix socket path in bytes.
/// Why:
///  a longer path is refused before a process is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOCKET_PATH_LIMIT = 107;
/// ```
const SOCKET_PATH_LIMIT: usize = 107;

/// What:
///  `PerfService` owns one run's runtime directory and its started service children.
/// Why:
///  serve starts one child per wrapped worktree and stop ends all of them before removing the directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PerfService = { readonly runtime: string; readonly serve: (gitDir: string) => Promise<void>; readonly stop: () => Promise<void> };
/// ```
pub struct PerfService {
    /// Private runtime directory passed as XDG_RUNTIME_DIR to wrapped samples.
    pub runtime: PathBuf,
    /// Scratch root that holds the service log and home.
    root: PathBuf,
    /// Measured wrapper executable that runs the service mode.
    program: PathBuf,
    /// Trace directory for service records;
    /// absent starts untraced.
    trace_directory: Option<PathBuf>,
    /// Started children;
    /// an entry becomes absent after its wait reaps an ended child.
    children: Vec<Option<OwnedChild>>,
}

/// What:
///  Return whether something accepts a connection on the socket path.
/// Why:
///  a refused or missing socket means the service has not listened yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listening(socket: string): Promise<boolean>
/// ```
fn listening(socket: &Path) -> bool {
    // What: Try one local Unix connection to the socket.
    // Why:
    //  a successful connection proves the service is listening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = connect(socket);
    // ```
    return match std::os::unix::net::UnixStream::connect(socket) {
        Ok(stream) => {
            drop(stream);
            true
        }
        Err(error) => {
            if error.kind() != std::io::ErrorKind::ConnectionRefused
                && error.kind() != std::io::ErrorKind::NotFound
            {
                // What: Report an unexpected connection failure to standard error.
                // Why:  only a refused or missing socket is the ordinary starting state.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.error(`Connecting to ${socket} failed: ${String(error)}`);
                // ```
                eprintln!("Connecting to {} failed: {error}", socket.to_string_lossy());
            }
            false
        }
    };
}

/// What:
///  Make one runtime directory and the means to serve and stop its worktree services.
/// Why:
///  the benchmark never reads the person's runtime directory or session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function makeService({ program, root, scratchParent, traceDirectory }): Promise<PerfService>
/// ```
pub fn make_service(
    program: &Path,
    root: &Path,
    scratch_parent: &Path,
    trace_directory: Option<&Path>,
) -> Result<PerfService, MeasureGitError> {
    // What: `runtime_directory` is the temporary runtime folder under the scratch parent.
    // Why:  its short path leaves room for the socket address below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = await mkdtemp(join(scratchParent, 'r'));
    // ```
    let runtime_directory = tempfile::Builder::new()
        .prefix("r")
        .rand_bytes(6)
        .tempdir_in(scratch_parent)?;
    // What: Keep the temporary directory path as the service's runtime directory.
    // Why:  stop removes it explicitly after the service children end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = ...;
    // ```
    let runtime_path = runtime_directory.path();
    // What: Create the socket subdirectory with private permissions.
    // Why:  only this user should use the service socket directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(join(runtime, SOCKET_DIRECTORY), { mode: 0o700 });
    // ```
    let mut socket_builder = std::fs::DirBuilder::new();
    socket_builder.mode(0o700);
    socket_builder.create(runtime_path.join(SOCKET_DIRECTORY))?;
    // What: Build the service handle around the runtime and empty child list.
    // Why:  serve starts services lazily for the wanted commit scenarios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { runtime, serve, stop };
    // ```
    return Ok(PerfService {
        runtime: runtime_directory.keep(),
        root: root.to_path_buf(),
        program: program.to_path_buf(),
        trace_directory: trace_directory.map(Path::to_path_buf),
        children: Vec::new(),
    });
}

/// What:
///  `impl PerfService` starts one service per worktree and stops every started service.
/// Why:
///  the program and captured service cases drive one handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = await makeService(...); await service.serve(first); await service.serve(second); await service.stop();
/// ```
impl PerfService {
    /// What:
    ///  Start the service of one worktree and wait until its socket accepts connections.
    /// Why:
    ///  a wrapped command that cannot reach its service fails here once rather than every sample.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function serve(gitDir: string): Promise<void>
    /// ```
    pub async fn serve(
        &mut self,
        git_dir: &Path,
    ) -> Result<(), MeasureGitError> {
        // What: `instance` is the worktree instance name the wrapper derives.
        // Why:  the socket file is named after that instance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const instance = await instanceOf(gitDir);
        // ```
        let instance: String = instance_of(git_dir);
        // What: `socket` is the path the wrapper looks for this worktree's service.
        // Why:  the service binds this socket and wrapped samples connect there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const socket = join(runtime, SOCKET_DIRECTORY, `${instance}.sock`);
        // ```
        let socket: PathBuf = self
            .runtime
            .join(SOCKET_DIRECTORY)
            .join(format!("{instance}.sock"));
        if socket.as_os_str().as_bytes().len() > SOCKET_PATH_LIMIT {
            // What: Build the refusal for a socket path the kernel cannot bind.
            // Why:  the run must not start a service it cannot reach.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the socket path is longer than ${SOCKET_PATH_LIMIT} bytes, which a socket cannot bind: ${socket}`);
            // ```
            let message: String = format!(
                "the socket path is longer than {SOCKET_PATH_LIMIT} bytes, which a socket cannot bind: {}",
                socket.to_string_lossy()
            );
            return Err(MeasureGitError::message(message));
        }
        // What: Open the service log in append mode for the child's standard error.
        // Why:  its landing lines are evidence collected before the scratch tree is removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const log = await open(join(root, SERVICE_LOG_NAME), 'a');
        // ```
        let log_file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.root.join(SERVICE_LOG_NAME))?;
        // What: Choose the executable and whether strace wraps it.
        // Why:  a traced service writes one trace record named for its instance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(traceDirectory === undefined ? program : 'strace', [...]);
        // ```
        let program_text: String = self.program.to_string_lossy().into_owned();
        let executable: String;
        let mut arguments: Vec<String> = Vec::new();
        if let Some(trace_directory) = self.trace_directory.as_ref() {
            executable = String::from("strace");
            // What: `trace_path` is the service trace output file.
            // Why:  the trace name carries the worktree instance.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trace = join(traceDirectory, `service-${instance}.strace`);
            // ```
            let trace_path: PathBuf = trace_directory.join(format!("service-{instance}.strace"));
            arguments = strace_arguments(trace_path.to_string_lossy().as_ref());
            arguments.push(program_text.clone());
        } else {
            executable = program_text.clone();
        }
        // What: Append the wrapper's service words and socket, journal and instance options.
        // Why:  the service mode selects its behavior from those exact leading words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(...SERVICE_MODE_WORDS, '--journal', join(root, 'journal'), '--path', socket, '--instance', instance);
        // ```
        for word in SERVICE_WORDS {
            arguments.push(String::from(*word));
        }
        arguments.push(String::from("--journal"));
        arguments.push(
            self.root
                .join("journal")
                .to_string_lossy()
                .into_owned(),
        );
        arguments.push(String::from("--path"));
        arguments.push(socket.to_string_lossy().into_owned());
        arguments.push(String::from("--instance"));
        arguments.push(instance);
        // What: Build the service command with its fixed environment and log stream.
        // Why:  the service sees only the scratch root's home and tools.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawn(executable, arguments, { stdio: ['ignore', 'ignore', log.fd], env: { PATH: ..., HOME: ..., GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/nonexistent-global-config' } });
        // ```
        let mut command: Command = Command::new(executable.as_str());
        command.args(arguments.as_slice());
        command.stdin(Stdio::null());
        command.stdout(Stdio::null());
        command.stderr(Stdio::from(log_file));
        command.env_clear();
        command.env(
            "PATH",
            format!(
                "/usr/bin:/bin:{}",
                self.root.join("tools").to_string_lossy()
            ),
        );
        command.env("HOME", self.root.join("home").to_string_lossy().as_ref());
        command.env("GIT_CONFIG_NOSYSTEM", "1");
        command.env("GIT_CONFIG_GLOBAL", "/nonexistent-global-config");
        // What: Start the service child through the shared refused-start retry.
        // Why:
        //  program control stays in the program-watching crate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(executable, arguments, options);
        // ```
        let child = spawn_retrying_without_blocking(&mut command).await?;
        // What: Adopt the child so its wait is runtime-owned and its exit is reaped.
        // Why:  stop ends and reaps every service it started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // children.push(child);
        // ```
        let mut owned: OwnedChild = adopt(child);
        // What: Bound the listening wait from now.
        // Why:  a service that never listens fails at the reference deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = Date.now() + START_DEADLINE_MILLISECONDS;
        // ```
        let deadline: Instant = Instant::now() + Duration::from_millis(START_DEADLINE_MILLISECONDS);
        // What: `heard` records whether the socket accepted a connection.
        // Why:  on refusal the still-running child is kept for stop to end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await waitUntilListening({ socket, deadline, ended: () => child.exitCode !== null });
        // ```
        let mut heard: bool = false;
        loop {
            if listening(socket.as_path()) {
                heard = true;
                break;
            }
            if Instant::now() >= deadline {
                break;
            }
            // What: Wait for either a short poll interval or the child's end.
            // Why:  a failing service fails the wait without running to the deadline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ended()) return false; await pause(START_POLL_MILLISECONDS);
            // ```
            let poll = tokio::time::sleep(Duration::from_millis(START_POLL_MILLISECONDS));
            tokio::pin!(poll);
            tokio::select! {
                _status = owned.wait() => {
                    break;
                }
                _ = &mut poll => {}
            }
        }
        if !heard {
            // What: Keep a still-running child for stop and record the refusal.
            // Why:  a service that did not listen must be named before any sample runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the commit service of ${gitDir} did not listen at ${socket}`);
            // ```
            // What: Check whether the child was already reaped by the select branch.
            // Why:  a reaped child has no live process for stop to signal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (child.exitCode === null) children.push(child);
            // ```
            if owned.id() != 0 {
                self.children.push(Some(owned));
            }
            let message: String = format!(
                "the commit service of {} did not listen at {}",
                git_dir.to_string_lossy(),
                socket.to_string_lossy()
            );
            return Err(MeasureGitError::message(message));
        }
        // What: Keep the listening child for the later stop.
        // Why:  stop signals and awaits every started service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // children.push(child);
        // ```
        self.children.push(Some(owned));
        return Ok(());
    }

    /// What:
    ///  Stop every service and remove the runtime directory.
    /// Why:
    ///  cleanup runs before the scratch tree is removed and is safe after a service already ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function stop(): Promise<void>
    /// ```
    pub async fn stop(&mut self) -> Result<(), MeasureGitError> {
        // What: Take every started child out of the list.
        // Why:  a second stop call finds no child and still removes any remaining directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await Promise.all(children.map(stopChild));
        // ```
        let started: Vec<Option<OwnedChild>> = std::mem::take(&mut self.children);
        for entry in started {
            // What: `owned` borrows one child entry and ends it when present.
            // Why:  an already reaped child needs no signal or wait.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (child.exitCode === null && child.signalCode === null) { child.kill('SIGTERM'); await once(child, 'exit'); }
            // ```
            let Some(mut owned) = entry else {
                continue;
            };
            // What: Read the child's process number for the reference stop route.
            // Why:  a traced service is ended through its tracee parent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pid = String(child.pid);
            // ```
            let pid_text: String = owned.id().to_string();
            if self.trace_directory.is_none() {
                // What: Send SIGTERM to the service child.
                // Why:  the reference stop asks the service to end cleanly.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // child.kill('SIGTERM');
                // ```
                if let Some(pid) = rustix::process::Pid::from_raw(owned.id() as i32) {
                    let _sent = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
                }
            } else {
                // What: Ask the traced service's child to stop through pkill.
                // Why:  terminating strace alone leaves its tracee running.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await runCommand({ command: 'pkill', args: ['--parent', pid, '--signal', 'TERM'], capture: true, allowFailure: true });
                // ```
                let request: RunRequest = RunRequest {
                    program: String::from("pkill"),
                    arguments: vec![
                        String::from("--parent"),
                        pid_text,
                        String::from("--signal"),
                        String::from("TERM"),
                    ],
                    cwd: None,
                    clear_environment: false,
                    environment: Vec::new(),
                    allow_failure: true,
                };
                let _outcome = run_command(&request).await?;
            }
            // What: Await the child's exit and reap it.
            // Why:  the runtime directory is removed only after the service process ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await once(child, 'exit');
            // ```
            let _status = owned.wait().await?;
        }
        // What: Remove the runtime directory and its sockets.
        // Why:  the run leaves no runtime directory behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await rm(runtime, { recursive: true, force: true });
        // ```
        return match std::fs::remove_dir_all(self.runtime.as_path()) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(MeasureGitError::from(error)),
        };
    }
}
