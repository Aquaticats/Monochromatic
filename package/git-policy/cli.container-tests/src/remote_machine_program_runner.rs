//! The injected program runner,
//! its bounded CLI adapter and step command logs.

use crate::guest_script_host_paths::join_posix;
use crate::guest_script_refusal::GuestScriptRefusal;
use crate::guest_script_step_ending::{
    GuestStepCommandRequest, step_text_of, timeout_refusal,
};
use crate::release_smoke_running_a_command::{CommandOutcome, run_command};
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::time::Duration;

const LOG_FILE_MODE: u32 = 0o600;

/// The injected boundary for every external command a machine action runs.
pub trait RemoteMachineProgramRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
    ) -> CommandOutcome;
}

/// The actual bounded adapter over the shared program supervisor.
pub struct CliRemoteMachineProgramRunner {
    program_directory: Option<PathBuf>,
}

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

impl Default for CliRemoteMachineProgramRunner {
    fn default() -> Self {
        return Self::new();
    }
}

impl RemoteMachineProgramRunner for CliRemoteMachineProgramRunner {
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
        let millis: u64 = u64::try_from(timeout_milliseconds.max(0)).unwrap_or(0);
        let mut outcome: CommandOutcome =
            run_command(&resolved, args, Duration::from_millis(millis));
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
