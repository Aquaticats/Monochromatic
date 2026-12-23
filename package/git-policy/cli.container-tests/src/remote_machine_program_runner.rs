//! The injected program runner,
//! its bounded CLI adapter and step command logs.

/// Import the POSIX join helper so a step's log path is built the captured way.
use crate::guest_script_host_paths::join_posix;
/// Import the guest script refusal type the step runner answers on failure.
use crate::guest_script_refusal::GuestScriptRefusal;
/// Import the step request record and the step-ending helpers that spell a timeout or failed-start refusal.
use crate::guest_script_step_ending::{
    GuestStepCommandRequest, step_text_of, timeout_refusal,
};
/// Import the command outcome record and its runner that the adapter executes real commands through.
use crate::release_smoke_running_a_command::{CommandOutcome, run_command};
/// Import `OpenOptions` to create the step log file that keeps a step's output.
use std::fs::OpenOptions;
/// Import the `Write` trait:
/// the step's log text is written through its `write_all` method.
use std::io::Write;
/// Import the Unix extension that sets the step log file's owner-only mode when it is created.
use std::os::unix::fs::OpenOptionsExt;
/// Import the live log tailer that passes a running recipe's lines on.
use crate::remote_machine_live_log_lines::LogTail;
/// Import the owned path type the runner's program directory is stored as.
use std::path::PathBuf;
/// Import the channel receiver type the streaming run waits on.
use std::sync::mpsc::Receiver;
/// Import the channel sender type the streaming run answers its outcome with.
use std::sync::mpsc::Sender;
/// Import the channel constructor the streaming run sends its outcome through.
use std::sync::mpsc::channel;
/// Import the channel timeout error the streaming run polls logs on.
use std::sync::mpsc::RecvTimeoutError;
/// Import the thread handle type the streaming run joins.
use std::thread::JoinHandle;
/// Import the thread starter the streaming run holds its blocking command in.
use std::thread::spawn;
/// Import the duration type the adapter converts the caller's millisecond timeout into,
/// and uses as the log polling interval.
use std::time::Duration;

/// The owner-only mode a step log file has,
/// so no other account on the machine reads a step's output.
const LOG_FILE_MODE: u32 = 0o600;

/// The injected boundary for every external command a machine action runs.
pub trait RemoteMachineProgramRunner {
    /// What:
    ///  `fn run_command` runs one program with its arguments inside the given millisecond bound and answers its outcome and streams.
    /// Why:
    ///  every step,
    ///  listing and sample read takes this one method,
    ///  so tests replay answers without a process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCommand(program: string, args: string[], timeoutMilliseconds: number): CommandOutcome;
    /// ```
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
    ) -> CommandOutcome;

    /// Run one command and pass its live log lines to the caller while it runs.
    ///
    /// A fake runner answers exactly what `run_command` answers;
    /// the production runner watches the `--log-dir` the recipe argument names.
    fn run_command_with_lines(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
        _on_line: &mut dyn FnMut(&str),
    ) -> CommandOutcome {
        return self.run_command(program, args, timeout_milliseconds);
    }
}

/// The actual bounded adapter over the shared program supervisor.
pub struct CliRemoteMachineProgramRunner {
    /// Where named programs are looked up instead of `PATH`;
    /// absent means `PATH`.
    program_directory: Option<PathBuf>,
}

/// Builds the production adapter that finds programs on `PATH` or in one named directory.
impl CliRemoteMachineProgramRunner {
    /// Build the production adapter that finds programs on PATH.
    pub fn new() -> Self {
        return Self {
            program_directory: None,
        };
    }

    /// Build an adapter that finds named programs in one directory.
    pub fn with_program_directory(directory: PathBuf) -> Self {
        return Self {
            program_directory: Some(directory),
        };
    }
}

/// Builds the production adapter that finds programs on `PATH`,
/// as `Default` implementations are expected to.
impl Default for CliRemoteMachineProgramRunner {
    /// What:
    ///  `fn default` builds the same adapter `new` builds,
    ///  with no program directory set.
    /// Why:
    ///  callers and tests can construct the adapter through the standard `Default` trait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CliRemoteMachineProgramRunner();
    /// ```
    fn default() -> Self {
        return Self::new();
    }
}

/// Runs one real command through the shared supervisor under the caller's bound,
/// resolving the program in the set directory when one was given.
impl RemoteMachineProgramRunner for CliRemoteMachineProgramRunner {
    /// What:
    ///  `fn run_command` resolves the program,
    ///  converts the millisecond bound to a duration and runs the command through the shared runner.
    /// Why:
    ///  every machine command takes the one bounded,
    ///  shell-free path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const outcome = runCommand(resolved, args, Duration.fromMillis(Math.max(0, timeoutMilliseconds)));
    /// ```
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
    ) -> CommandOutcome {
        let resolved: String = match &self.program_directory {
            Some(directory) => directory
                .join(program)
                .to_string_lossy()
                .into_owned(),
            None => program.to_owned(),
        };
        let outcome: CommandOutcome = run_command(
            &resolved,
            args,
            Duration::from_millis(
                u64::try_from(timeout_milliseconds.max(0)).unwrap_or(0),
            ),
        );
        return map_start_problem(program, outcome);
    }

    /// Run one command while reading the recipe's log files as they grow.
    fn run_command_with_lines(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
        on_line: &mut dyn FnMut(&str),
    ) -> CommandOutcome {
        let resolved: String = match &self.program_directory {
            Some(directory) => directory
                .join(program)
                .to_string_lossy()
                .into_owned(),
            None => program.to_owned(),
        };
        let millis: u64 = u64::try_from(timeout_milliseconds.max(0)).unwrap_or(0);
        let mut tail: LogTail = LogTail::new(crate::remote_machine_live_log_lines::log_directory_of(args));
        let (sender, receiver): (Sender<CommandOutcome>, Receiver<CommandOutcome>) = channel();
        let program_name: String = program.to_owned();
        let args_owned: Vec<String> = args.to_vec();
        let worker: JoinHandle<()> = spawn(move || {
            let outcome: CommandOutcome =
                run_command(&resolved, &args_owned, Duration::from_millis(millis));
            let _sent = sender.send(map_start_problem(program_name.as_str(), outcome));
        });
        let outcome: CommandOutcome = loop {
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(done) => break done,
                Err(RecvTimeoutError::Timeout) => tail.read_new_lines(on_line),
                Err(RecvTimeoutError::Disconnected) => {
                    let _joined = worker.join();
                    return CommandOutcome {
                        status: -1,
                        stdout: String::new(),
                        stderr: String::new(),
                        timed_out: false,
                        problem: Some(format!("running {program} lost its outcome")),
                    };
                }
            }
        };
        tail.read_new_lines(on_line);
        tail.flush_partial_lines(on_line);
        let _joined = worker.join();
        return outcome;
    }
}

/// Map a start problem to the Node-style short code a refusal quotes.
fn map_start_problem(
    program: &str,
    mut outcome: CommandOutcome,
) -> CommandOutcome {
    if outcome.status == -1
        && !outcome.timed_out
        && let Some(problem) = outcome.problem.as_deref()
    {
        let mapped: Option<&str> = if problem.contains("os error 2")
            || problem.contains("No such file or directory")
        {
            Some("ENOENT")
        } else if problem.contains("os error 13") || problem.contains("Permission denied") {
            Some("EACCES")
        } else {
            None
        };
        if let Some(code) = mapped {
            outcome.problem = Some(format!("spawn {program} {code}"));
        }
    }
    return outcome;
}

/// Run one logged step command and write both streams into its log file.
pub fn run_step_command_with_runner<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    request: &GuestStepCommandRequest,
) -> Result<i32, GuestScriptRefusal> {
    let outcome: CommandOutcome = runner.run_command(
        request.program.as_str(),
        request.argument_words.as_slice(),
        request.timeout_milliseconds,
    );
    let log_path: String = join_posix(&[
        request.log_directory.clone(),
        request.log.clone(),
    ]);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(LOG_FILE_MODE)
        .open(log_path.as_str())
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    file.write_all(outcome.stdout.as_bytes())
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    file.write_all(outcome.stderr.as_bytes())
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    let step: String = step_text_of(request.program.as_str(), request.argument_words.as_slice());
    if outcome.timed_out {
        return Err(GuestScriptRefusal::guest_driver(timeout_refusal(
            step.as_str(),
            request.timeout_milliseconds,
        )));
    }
    if outcome.status == -1
        && let Some(problem) = outcome.problem.as_deref()
    {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "{step} could not be run: {problem}"
        )));
    }
    return Ok(outcome.status);
}
