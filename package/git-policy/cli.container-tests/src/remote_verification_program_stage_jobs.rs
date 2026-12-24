//! The two kinds of stage the rented gate program runs on a thread of its own:
//! the PID-namespace controls and one container.
//! Each keeps what it wrote,
//! for the program to print in one piece.

/// Import the runner of one control call and the step running all four.
use crate::remote_prepare_pid_controls::{
    PidControlRunner,
    run_the_pid_namespace_controls_with,
};
/// Import the runner of one command and the output that keeps what it wrote.
use crate::remote_verification_program_command::{
    KeptProgramOutput,
    run_verification_program_command_with,
};
/// Import the record of one command to start.
use crate::remote_verdict_program_operations::ProgramCommandRequest;
/// Import the stage type,
/// how a stage ended and the measurer of one.
use crate::remote_verdict_stages::{
    StageEnd,
    StageJob,
    answer_of,
};

/// The four PID-namespace controls as a stage,
/// whose output is their verdict lines.
/// Without a runner the stage never began.
pub fn pid_namespace_controls_stage(
    taken: Option<Box<dyn PidControlRunner + Send>>,
    crate_directory: String,
    run_as_root: bool,
) -> StageJob {
    // What: `Box::new(move || ...)` puts a closure that owns its inputs behind the stage type.
    // Why:  it runs later, on another thread.
    return Box::new(move || {
        return answer_of(move || {
            let Some(mut runner) = taken else {
                return (
                    StageEnd::NeverBegan(String::from(
                        "these layers already handed their controls to a stage",
                    )),
                    Vec::new(),
                    Vec::new(),
                );
            };
            let mut printed: Vec<u8> = Vec::new();
            let outcome = run_the_pid_namespace_controls_with(
                crate_directory.as_str(),
                run_as_root,
                runner.as_mut(),
                |line: &str| {
                    printed.extend_from_slice(line.as_bytes());
                    printed.push(b'\n');
                },
            );
            return (StageEnd::Status(outcome.status), printed, Vec::new());
        });
    });
}

/// One container started by this request,
/// as a stage that keeps everything the container wrote.
/// `environment` replaces the whole environment of the command when given.
pub fn container_stage(
    environment: Option<Vec<(String, String)>>,
    request: ProgramCommandRequest,
) -> StageJob {
    return Box::new(move || {
        return answer_of(move || {
            let mut output: KeptProgramOutput = KeptProgramOutput::default();
            // What: a `match` that answers a value: the status of a command that ran, or the refusal's sentence.
            // Why:  a command past its bound or one that could not start gave no status.
            let end: StageEnd = match run_verification_program_command_with(
                &request,
                environment.as_deref(),
                &mut output,
            ) {
                Ok(outcome) => StageEnd::Status(outcome.status.unwrap_or(-1)),
                Err(error) => StageEnd::NoStatus(error.to_string()),
            };
            return (end, output.stdout, output.stderr);
        });
    });
}
