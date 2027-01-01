//! What:
//!  Runs real Git reads for the client death workload through the worker process boundary.
//! Why:
//!  The landed commit lookup needs one real-Git command,
//!  and the workload receives its process boundary and environment explicitly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { realGit } from './repository-fixture.ts';
//! ```

/// Import the real-Git read boundary and its result records.
/// What:
///     `GitReadTarget`,
/// `RealGitRun` and `RunningRealGit` define the read seam.
/// Why:
///     The landed commit helper runs through this trait rather than a concrete runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RealGitTarget } from './real-git-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    RealGitRun,
    RunningRealGit,
};

/// Import the captured bytes and process outcome records.
/// What:
///     `CapturedBytes` keeps exact standard output bytes and `ProcessOutcome` keeps exit and text fields.
/// Why:
///     The running real-Git record is assembled from the worker boundary's checked output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { outcome: ProcessOutcome; stdoutBytes: Buffer }
/// ```
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    ProcessOutcome,
};

/// Import the process boundary the workload already receives.
/// What:
///     `ConcurrentWorkerProcess` starts commands and runs checked text queries.
/// Why:
///     Reusing it keeps mockable process control in one seam and avoids a second supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkerProcess { checkedOutput(spec): Promise<string> }
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
};

/// Import the future trait for the runner return type.
/// What:
///     `Future` is the asynchronous result of one read.
/// Why:
///     The read trait returns a future without naming a concrete type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<RealGitRun>
/// ```
use std::future::Future;

/// Import the borrowed working directory path type.
/// What:
///     `Path` borrows the directory a read runs in (siblings `PathBuf` owns and `String` is UTF-8 text).
/// Why:
///     The trait receives the working directory borrowed from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cwd: string
/// ```
use std::path::Path;

/// What:
///  Real-Git read runner backed by the workload's worker process.
/// Why:
///  Production uses the supervised process implementation while tests inject a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (target, args, cwd) => runChecked({ command: target.realGit, args, cwd, env: target.realEnv }) };
/// ```
pub struct ProcessRealGitRunner<'a> {
    /// Worker process boundary used for the command.
    process: &'a dyn ConcurrentWorkerProcess,
}

/// Methods that build the runner over one process boundary.
impl<'a> ProcessRealGitRunner<'a> {
    /// What:
    ///  Build a real-Git runner from the supplied worker process.
    /// Why:
    ///  The workload already holds the injected process boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ProcessRealGitRunner(process)
    /// ```
    pub fn new(process: &'a dyn ConcurrentWorkerProcess) -> Self {
        return Self {
            process,
        };
    }
}

/// What:
///  Implementation of the real-Git read seam over checked worker output.
/// Why:
///  The landed commit lookup expects a `RunningRealGit` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runChecked({ command: target.realGit, args, cwd, env: target.realEnv });
/// ```
impl RunningRealGit for ProcessRealGitRunner<'_> {
    /// What:
    ///  Run one checked real-Git query and return its captured output record.
    /// Why:
    ///  `checked_output` already formats a nonzero exit like the TypeScript `realGit` helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const stdout = await runChecked({ command: target.realGit, args, cwd, env: target.realEnv });
    /// return { outcome: { exitCode: 0, stdout, stderr: '', durationMs: 0 }, stdoutBytes: Buffer.from(stdout) };
    /// ```
    fn run<'a>(
        &'a self,
        target: &'a GitReadTarget,
        args: &'a [String],
        cwd: &'a Path,
    ) -> impl Future<Output = Result<RealGitRun, String>> + Send + 'a {
        return async move {
            // What: Describe the exact real-Git command with the complete environment.
            // Why: No shell interprets the arguments and no host variable leaks in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const spec = { command: target.realGit, args, cwd, env: target.realEnv };
            // ```
            let spec: ProcessSpec = ProcessSpec {
                command: target.real_git.clone(),
                args: args.to_vec(),
                cwd: cwd.to_path_buf(),
                env: target.real_env.clone(),
            };
            // What: Run the command through the worker boundary and await its standard output.
            // Why: A failed exit becomes the checked-output error message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const output = await process.checkedOutput(spec);
            // ```
            let output: String = self.process.checked_output(&spec).await?;
            // What: Build the successful outcome record from the checked output.
            // Why: `checked_stdout` reads the standard output text and exit code from this record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outcome = { exitCode: 0, stdout: output, stderr: '', durationMs: 0 };
            // ```
            let outcome: ProcessOutcome = ProcessOutcome {
                exit_code: 0.0,
                signal: None,
                stdout: output.clone(),
                stderr: String::new(),
                duration_ms: 0.0,
            };
            // What: Return the outcome and its exact output bytes.
            // Why: Byte reads expect one shared record type.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { outcome, stdoutBytes: Buffer.from(output) };
            // ```
            return Ok(RealGitRun {
                outcome,
                stdout_bytes: CapturedBytes(output.into_bytes()),
            });
        };
    }
}
