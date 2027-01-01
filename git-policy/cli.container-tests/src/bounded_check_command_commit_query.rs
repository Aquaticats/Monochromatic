//! What:
//!  The commit-line Git query for the verification-checks command.
//! Why:
//!  The deployed TypeScript prints Node's `spawn git ENOENT` start problem,
//!  which the shared bounded process runner produces and the plain commit runner does not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { commitLinesOf } from './native-check-commit-line.ts';
//! ```

/// Import the commit line seam and its real marker probe.
///
/// What:
///     `CommitCommandRequest`,
///     `CommitCommandRunner`,
///     `RealCheckoutMarkerProbe` and `commit_lines_of_in` find the checkout root and format the commit line.
/// Why:
///     only the Git command runner differs from the existing commit line module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitLinesOf } from './native-check-commit-line.ts';
/// ```
use crate::check_results_commit_line::{
    CommitCommandRequest,
    CommitCommandRunner,
    RealCheckoutMarkerProbe,
    commit_lines_of_in,
};
/// Import the shared bounded process command runner.
///
/// What:
///     `GateChildCommandRequest` and `run_gate_command` start one program with bounded output and a process group.
/// Why:
///     the commit query needs the shared supervisor and the Node-shaped start problem text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommand } from './native-gate-run.ts';
/// ```
use crate::gate_child_command_runner::{
    GateChildCommandRequest,
    run_gate_command,
};
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is returned when the worktree path cannot be examined.
/// Why:
///     the command boundary prints it as one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the shared command outcome record.
///
/// What:
///     `ScopeCommandOutcome` holds status,
///     both streams,
///     timeout flag and start problem.
/// Why:
///     the commit line runner answers this record to the existing formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
/// ```
use crate::scope_accounting_command_outcome::ScopeCommandOutcome;

/// The Git commit runner backed by the shared bounded process runner.
///
/// What:
///     a zero-sized type whose method runs one request through `run_gate_command`.
/// Why:
///     production keeps the Node-shaped start problem and shared supervisor cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: runGateCommand };
/// ```
pub struct BoundedGitCommitRunner;

/// What:
///     `impl CommitCommandRunner for BoundedGitCommitRunner` supplies the commit-query seam:
///     its `run` starts a current-thread Tokio runtime and calls `run_gate_command` with the request.
/// Why:
///     the commit line formatter takes a synchronous runner,
///     and this adapter bridges it to the shared bounded process runner without changing either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner: CommitCommandRunner = { run: (request) => runGateCommand(request) };
/// ```
impl CommitCommandRunner for BoundedGitCommitRunner {
    /// Run one Git commit query through the shared bounded process runner.
    ///
    /// What:
    ///     builds a current-thread runtime,
    ///     calls `run_gate_command` and converts its outcome to the scope outcome record.
    /// Why:
    ///     the existing commit line formatter takes a synchronous runner seam.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runGateCommand(request)
    /// ```
    fn run(
        &self,
        request: &CommitCommandRequest<'_>,
    ) -> ScopeCommandOutcome {
        // What: `runtime` is a current-thread Tokio runtime for this bounded query.
        // Why:  `run_gate_command` is async while the commit line seam is synchronous.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runtime = createRuntime();
        // ```
        let runtime = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(built) => built,
            Err(error) => {
                return ScopeCommandOutcome {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: false,
                    problem: Some(error.to_string()),
                };
            }
        };
        // What: `bounded` is the shared runner's request record.
        // Why:  the runner owns its program, arguments and environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { program, args, deadlineMilliseconds, environment, workingDirectory }
        // ```
        let bounded = GateChildCommandRequest {
            program: request.program.to_string(),
            args: request.args.to_vec(),
            deadline_milliseconds: request.deadline_milliseconds,
            environment: Some(request.environment.clone()),
            working_directory: None,
        };
        // What: `outcome` is the command result from the shared supervisor.
        // Why:  its fields fill the formatter's outcome record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = await runGateCommand(bounded);
        // ```
        let outcome = runtime.block_on(run_gate_command(bounded));
        // What: `return ScopeCommandOutcome { ... }` converts the result shape.
        // Why:  the commit line formatter reads the scope outcome fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status: outcome.status, stdout: outcome.stdout, stderr: outcome.stderr, timedOut: outcome.timedOut, problem: outcome.problem };
        // ```
        return ScopeCommandOutcome {
            status: outcome.status,
            stdout: outcome.stdout,
            stderr: outcome.stderr,
            timed_out: outcome.timed_out,
            problem: outcome.problem,
        };
    }
}

/// The commit line for the verification-checks command.
///
/// What:
///     calls the existing commit line formatter with the bounded Git runner.
/// Why:
///     the CLI prints the same checkout-and-commit line as the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await commitLinesOf({ worktree });
/// ```
pub fn commit_lines_of_for_verification_checks(
    worktree: &str
) -> Result<Vec<String>, NativeGateError> {
    // What: `return commit_lines_of_in(...)` formats the line with the bounded runner.
    // Why:  only the runner differs from the existing module's production seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await commitLinesOf({ worktree });
    // ```
    return commit_lines_of_in(worktree, &RealCheckoutMarkerProbe, &BoundedGitCommitRunner);
}
