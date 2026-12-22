//! What:
//!  The typed integration point round two uses to run the repository linter.
//! Why:
//!  The production path starts the linter through the shared program supervisor,
//!  while the reference tests inject a captured linter reply without starting
//!  Node,
//!  a shell stand-in or a host program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommand({ command: lintProgram, args, capture: true, allowFailure: true, deadlineMilliseconds })
//! ```

/// Import the shared command refusal.
use crate::base_image_command_error::BaseImageCommandError;
/// Import the shared command request and outcome records.
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
};
/// Import the shared supervisor runner under a local name.
use crate::base_image_command_process::run_command as run_shared_command;

/// What:
///  One runner of the repository linter command.
/// Why:
///  Surface the linter invocation as one typed seam so the production shared
///  supervisor and a fixture answered response use the same round reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinterRunner = (request: CommandRequest) => Promise<CommandOutcome>;
/// ```
pub trait LinterRunner {
    /// What:
    ///  Run one linter request and answer its captured outcome or command refusal.
    /// Why:
    ///  The caller passes the complete request,
    ///  so a test checks the exact program,
    ///  arguments and deadline the round asks for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function run(request: CommandRequest): Promise<CommandOutcome>
    /// ```
    fn run(
        &self,
        request: &CommandRequest<'_>
    ) -> Result<CommandOutcome, BaseImageCommandError>;
}

/// What:
///  The production runner that starts the linter through the shared supervisor.
/// Why:
///  Round two's default entry uses this zero-sized runner,
///  and the process control stays in
///  `starting-and-watching-programs/core-rust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedRunner = { run: runCommand };
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SharedLinterRunner;

/// What:
///  Run one linter command through the shared program supervisor.
/// Why:
///  The shared runner owns the child start,
///  both captured streams and the whole-tree deadline stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCommand(request)
/// ```
impl LinterRunner for SharedLinterRunner {
    /// What:
    ///  Pass the complete request to the shared command runner.
    /// Why:
    ///  No shell interprets the argument array,
    ///  and the deadline and capture bounds stay the shared runner's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await runCommand(request);
    /// ```
    fn run(
        &self,
        request: &CommandRequest<'_>
    ) -> Result<CommandOutcome, BaseImageCommandError> {
        return run_shared_command(request);
    }
}
