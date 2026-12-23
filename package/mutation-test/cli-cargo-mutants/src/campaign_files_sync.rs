//! What:
//!  Syncs a closed claim file or its directory with GNU coreutils `sync --data`.
//! Why:
//!  A published claim and its directory entry must reach the disk before another run trusts them,
//!  and the wait is bounded by a recorded deadline.
//!  The program is controlled only through the shared supervisor crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { syncWrittenPath } from './sync-written-path.ts';
//! ```

/// Import the typed refusal and Node code helper.
use crate::campaign_files_errors::{
    CampaignFilesError,
    CampaignFilesToolingError,
};
/// Import the shared program supervisor that starts and bounds the sync child.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import process command building and exit status.
use std::process::{
    Command,
    Output,
};
/// Import the wall-clock deadline value.
use std::time::Duration;

/// What:
///  `SYNC_DEADLINE_MILLISECONDS` is the bound on one `sync --data` call.
/// Why:
///  Recorded write-and-sync readings stay far below this limit while a stalled disk still ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SYNC_DEADLINE_MILLISECONDS = 60_000;
/// ```
pub const SYNC_DEADLINE_MILLISECONDS: u64 = 60_000;

/// What:
///  `SIGNAL_EXIT_STATUS` is the status reported when a signal ended the child.
/// Why:
///  Node's runner reports one for a child without an exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const signalExitStatus = 1;
/// ```
const SIGNAL_EXIT_STATUS: i32 = 1;

/// What:
///  `SYNC_PROGRAM` names the executable whose arguments flush one path.
/// Why:
///  User-facing messages and spawn errors name this exact program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = 'sync';
/// ```
const SYNC_PROGRAM: &str = "sync";

/// What:
///  `SYNC_DATA_FLAG` asks GNU coreutils sync to flush only the named path.
/// Why:
///  Only the written claim path or its directory is flushed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '--data';
/// ```
const SYNC_DATA_FLAG: &str = "--data";

/// What:
///  `OPTION_END` ends option parsing before the path operand.
/// Why:
///  A directory name beginning with a hyphen stays one path operand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '--';
/// ```
const OPTION_END: &str = "--";

/// What:
///  `ProgramResult` is the status and captured stderr of one runner call.
/// Why:
///  The sync message names the status and stderr exactly as the TypeScript runner reports them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramResult = { readonly status: number; readonly stderr: string };
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ProgramResult {
    /// Exit status,
    /// or one when a signal ended the program.
    pub status: i32,
    /// Captured standard error text.
    pub stderr: String,
}

/// What:
///  `SyncRunFailure` is one way a runner call failed before a status was observed.
/// Why:
///  The final diagnostic embeds JavaScript `String(error)`,
///  so each failure keeps the class name that spelling uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Error | CargoMutantsToolingError;
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum SyncRunFailure {
    /// Starting the program failed with a Node error code.
    Spawn {
        /// Program name.
        program: String,
        /// Node code such as `ENOENT`.
        code: String,
    },
    /// The runner refused with its own tooling sentence.
    Tooling {
        /// Plain refusal sentence.
        message: String,
    },
    /// The runner threw a plain JavaScript error.
    Error {
        /// Plain error sentence.
        message: String,
    },
}

/// What:
///  `impl SyncRunFailure` renders a runner failure as JavaScript `String(error)`.
/// Why:
///  The wrapper diagnostic embeds the cause with its JavaScript class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl SyncRunFailure {
    /// What:
    ///  `js_string(&self) -> String` renders the failure as JavaScript `String(error)`.
    /// Why:
    ///  The wrapper message embeds the cause with its JavaScript class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error);
    /// ```
    pub fn js_string(&self) -> String {
        return match self {
            SyncRunFailure::Spawn {
                program,
                code,
            } => format!("Error: spawn {program} {code}"),
            SyncRunFailure::Tooling {
                message,
            } => format!("CargoMutantsToolingError: {message}"),
            SyncRunFailure::Error {
                message,
            } => format!("Error: {message}"),
        };
    }
}

/// What:
///  `sync_command(path: &str) -> Command` builds the exact direct `sync` invocation for one path.
/// Why:
///  Arguments are passed as separate operands with no shell,
///  and the path follows `--` so it can hold spaces,
///  quotes,
///  newlines or a leading hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn('sync', ['--data', '--', path]);
/// ```
pub fn sync_command(path: &str) -> Command {
    // What: Start one direct command naming `sync`.
    // Why:  The program searches PATH and no shell parses the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('sync');
    // ```
    let mut command = Command::new(SYNC_PROGRAM);
    // What: Append the three separate arguments in order.
    // Why:  `--data` limits the flush and `--` ends options before the path operand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['--data', '--', path]);
    // ```
    command.arg(SYNC_DATA_FLAG).arg(OPTION_END).arg(path);
    // What: Return the prepared command.
    // Why:  The runner and the argument control share this one builder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command;
    // ```
    return command;
}

/// What:
///  `run_command(command, deadline)` runs one command through the shared supervisor.
/// Why:
///  The child is awaited through the shared bounded runner,
///  and its errors map to the JavaScript failure spelling the messages embed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runProgram({ program: 'sync', args: ['--data', '--', path], deadlineMilliseconds });
/// ```
fn run_command(
    command: &mut Command,
    deadline: Duration,
) -> Result<ProgramResult, SyncRunFailure> {
    // What: Run the command to its end or its wall-clock ceiling.
    // Why:  The shared supervisor owns the child wait and its stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await outputOfWithinBound(command, deadline);
    // ```
    let outcome: Result<Output, std::io::Error> = output_of_within_bound(command, deadline);
    // What: Match the run outcome to a status or a typed failure.
    // Why:  The message needs the status and stderr or the cause's JavaScript spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.ok) return outcome.value;
    // ```
    return match outcome {
        Ok(output) => {
            let status: i32 = output.status.code().unwrap_or(SIGNAL_EXIT_STATUS);
            let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
            Ok(ProgramResult {
                status,
                stderr,
            })
        }
        Err(error) => {
            if error.kind() == std::io::ErrorKind::TimedOut {
                let elapsed_ms: u128 = deadline.as_millis();
                return Err(SyncRunFailure::Tooling {
                    message: format!(
                        "sync was still running after {elapsed_ms} ms; stopped waiting and requested SIGKILL."
                    ),
                });
            }
            let code: String = CampaignFilesError::node_code(&error);
            return Err(SyncRunFailure::Spawn {
                program: String::from(SYNC_PROGRAM),
                code,
            });
        }
    };
}

/// What:
///  `system_sync_runner(path, deadline)` runs the default `sync --data -- <path>` command.
/// Why:
///  Production callers use one runner that anchors the program on the shared supervisor only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runProgram({ program: 'sync', args: ['--data', '--', path], deadlineMilliseconds: deadline });
/// ```
pub fn system_sync_runner(
    path: &str,
    deadline: Duration,
) -> Result<ProgramResult, SyncRunFailure> {
    // What: Build the direct sync command for this path.
    // Why:  The path is passed after `--` as one operand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = syncCommand(path);
    // ```
    let mut command: Command = sync_command(path);
    // What: Run the command under the shared supervisor and return its typed result.
    // Why:  The caller formats the tooling sentence from the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runCommand(command, deadline);
    // ```
    return run_command(&mut command, deadline);
}

/// What:
///  `finish_sync(path, outcome)` turns a runner outcome into the tooling error or success.
/// Why:
///  Every runner path shares one exact message builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (outcome.status !== 0) throw new CargoMutantsToolingError(...);
/// ```
fn finish_sync(
    path: &str,
    outcome: Result<ProgramResult, SyncRunFailure>,
) -> Result<(), CampaignFilesError> {
    // What: Match a failure, a nonzero status and success.
    // Why:  Each rejected path names the path and the cause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome instanceof Error) throw ...;
    // ```
    return match outcome {
        Err(failure) => Err(CampaignFilesToolingError::CannotSync {
            path: path.to_owned(),
            cause: failure.js_string(),
        }
        .into()),
        Ok(result) => {
            if result.status != 0 {
                return Err(CampaignFilesToolingError::CannotSync {
                    path: path.to_owned(),
                    cause: format!(
                        "command failed with status {}. {}",
                        result.status, result.stderr
                    ),
                }
                .into());
            }
            Ok(())
        }
    };
}

/// What:
///  `sync_written_path_with_runner(path, runner)` syncs one path through an injected runner.
/// Why:
///  Tests inject success,
///  status,
///  spawn and stall outcomes without starting a stand-in program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await syncWrittenPath({ path, runSync: runner });
/// ```
pub fn sync_written_path_with_runner(
    path: &str,
    runner: &mut dyn FnMut(&str, Duration) -> Result<ProgramResult, SyncRunFailure>,
) -> Result<(), CampaignFilesError> {
    // What: Name the production deadline for the runner call.
    // Why:  The injected runner observes the same bound the default uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Duration::fromMillis(SYNC_DEADLINE_MILLISECONDS);
    // ```
    let deadline: Duration = Duration::from_millis(SYNC_DEADLINE_MILLISECONDS);
    // What: Run the injected runner and map its outcome to the sync diagnostic.
    // Why:  Only the child control differs from the system runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finishSync(path, runner(path, deadline));
    // ```
    let outcome = runner(path, deadline);
    return finish_sync(path, outcome);
}

/// What:
///  `sync_written_path_with_command(path, command, deadline)` runs one prepared command under the supervisor.
/// Why:
///  A native test can exercise the real bounded supervisor timeout without shell or Node stand-ins,
///  while the diagnostic stays the production sync sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand(command, deadline);
/// ```
pub fn sync_written_path_with_command(
    path: &str,
    command: &mut Command,
    deadline: Duration,
) -> Result<(), CampaignFilesError> {
    // What: Run the prepared command through the shared supervisor.
    // Why:  This is the same process-control path production uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runCommand(command, deadline);
    // ```
    let outcome = run_command(command, deadline);
    // What: Format the outcome as the production sync message.
    // Why:  The test compares the same refusal sentence production prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finishSync(path, outcome);
    // ```
    return finish_sync(path, outcome);
}

/// What:
///  `sync_written_path(path)` syncs one closed file or directory with GNU coreutils.
/// Why:
///  Claim publication and release flush the private file and then its directory before returning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await syncWrittenPath({ path });
/// ```
pub fn sync_written_path(path: &str) -> Result<(), CampaignFilesError> {
    // What: Create a mutable runner value naming the system sync runner.
    // Why:  The injected-runner entry point takes a mutable closure reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = systemSyncRunner;
    // ```
    let mut runner: fn(&str, Duration) -> Result<ProgramResult, SyncRunFailure> =
        system_sync_runner;
    // What: Sync the path through the shared runner entry point.
    // Why:  Every call uses the production deadline and diagnostic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await syncWrittenPathWithRunner(path, runner);
    // ```
    return sync_written_path_with_runner(path, &mut runner);
}
