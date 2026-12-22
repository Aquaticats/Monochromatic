//! What:
//!  The exact repository command record,
//!  the async command runner trait and the checked-command helper.
//! Why:
//!  Repository setup runs real Git and key generation commands through a runner
//!  supplied by another module,
//!  so this module describes each command as exact program,
//!  arguments,
//!  directory and complete environment without implementing a shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // CommandSpec and runChecked from './process-fixture.ts'
//! ```

/// Import the complete environment map type.
/// What:
///     `BTreeMap` is a sorted string map and its siblings are `HashMap` and
///     `Vec`.
/// Why:
///     Each command receives the complete environment in deterministic order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Record<string, string>;
/// ```
use std::collections::BTreeMap;

/// Import the async future and pinned pointer types.
/// What:
///     `Future` is a value that resolves later and `Pin` fixes a boxed future
///     for polling.
/// Why:
///     The runner trait crosses an async boundary supplied by another module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunResult = Promise<ProcessOutcome>;
/// ```
use std::future::Future;

/// Import the owned path type.
/// What:
///     `PathBuf` is the owned sibling of `Path` and names one filesystem path.
/// Why:
///     A command record owns its program and working directory until run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the pinned box pointer.
/// What:
///     `Pin<Box<T>>` owns a heap value that cannot move while borrowed.
/// Why:
///     A trait method that returns a future needs one pinned boxed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PinnedBox<T> = T;
/// ```
use std::pin::Pin;

/// Import the settled process outcome shared with the report model.
/// What:
///     `ProcessOutcome` holds exit code,
///     optional signal,
///     standard output,
///     standard error and duration.
/// Why:
///     Command results use the one result record every concurrent module reuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './process-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;

/// What:
///  One exact program invocation with complete arguments and environment.
/// Why:
///  Repository setup passes concrete Git and `ssh-keygen` commands to an
///  injected runner without shell text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandSpec = { command: string; args: readonly string[]; cwd: string; env: NodeJS.ProcessEnv };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryCommand {
    /// Executable path or PATH name.
    pub program: PathBuf,
    /// Complete argument vector after the program.
    pub args: Vec<String>,
    /// Working directory for the child.
    pub cwd: PathBuf,
    /// Complete environment, with any missing inherited variable absent.
    pub env: BTreeMap<String, String>,
}

/// What:
///  One async command runner boundary for repository setup commands.
/// Why:
///  The actual process runner is supplied by another module,
///  while setup logic remains testable through the same exact-command trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (spec: CommandSpec) => Promise<ProcessOutcome>
/// ```
pub trait RepositoryCommandRunner {
    /// What:
    ///  Run one exact command to settlement and return its captured outcome.
    /// Why:
    ///  Setup inspects exit code and output and never interprets command data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runProcess(spec);
    /// ```
    fn run<'a>(
        &'a self,
        command: &'a RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'a>>;
}

/// What:
///  Format a process exit code the way TypeScript's number string prints it.
/// Why:
///  Failure messages quote the exit code as `128` or `-1`, never `128.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(outcome.exitCode)
/// ```
fn exit_code_text(exit_code: f64) -> String {
    if !exit_code.is_finite() {
        return exit_code.to_string();
    }
    if exit_code.fract() == 0.0 {
        return (exit_code as i64).to_string();
    }
    return exit_code.to_string();
}

/// What:
///  Run one command and return standard output when it exits zero.
/// Why:
///  Setup commands fail with the exact TypeScript `FixtureCommandError`
///  message carrying the program,
///  arguments,
///  exit code,
///  standard error and standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runProcess(spec);
/// if (outcome.exitCode !== 0)
///   throw new FixtureCommandError(`${command} ${args.join(' ')} exited ${String(outcome.exitCode)}\n${outcome.stderr}${outcome.stdout}`);
/// return outcome.stdout;
/// ```
pub async fn run_checked<R: RepositoryCommandRunner + ?Sized>(
    runner: &R,
    command: &RepositoryCommand,
) -> Result<String, String> {
    // What: ask the injected runner for the settled child outcome.
    // Why:  exit status and streams decide whether the setup step succeeded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runProcess(spec);
    // ```
    let outcome: ProcessOutcome = runner.run(command).await?;
    if outcome.exit_code != 0.0 {
        // What: build the failure message with exact TypeScript field order.
        // Why:  rejected setup commands are part of the captured oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new FixtureCommandError(`${spec.command} ${spec.args.join(' ')} exited ${...}\n${outcome.stderr}${outcome.stdout}`);
        // ```
        let message: String = format!(
            "{} {} exited {}\n{}{}",
            command.program.display(),
            command.args.join(" "),
            exit_code_text(outcome.exit_code),
            outcome.stderr,
            outcome.stdout
        );
        return Err(message);
    }
    // What: hand the captured standard output to the setup caller.
    // Why:  `git` queries return their answer on standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome.stdout;
    // ```
    return Ok(outcome.stdout);
}
