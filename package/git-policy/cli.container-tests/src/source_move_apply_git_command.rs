//! What:
//!  The Git command boundary of the source move family.
//! Why:
//!  Every Git step runs one argument array with no shell in the repository root,
//!  trims standard output on success and reports a failure with its exit code and error stream.
//!  The backend trait lets fixtures answer from a native stand-in and never run real Git.
//!  Captured from `native-source-folder-move-committing-a-move-the-git-command.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // execFile('git', args, { cwd: repositoryRoot, env: gitEnvironment });
//! ```

/// Import the shared program supervisor.
/// What:
///     `output_of_within_bound` starts one program with output kept in anonymous files
///     and ends it at a duration ceiling.
///     Its sibling `Command::output` would block with no ceiling.
/// Why:
///     production Git,
/// check and formatter commands must be bounded and started by the shared process library,
/// never by this sidecar directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputOfWithinBound } from './shared-program-runner.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the shared Git program word and host query deadline.
use git_policy_rented_try::rented_commit_git_query::{
    GIT_DEADLINE_MILLISECONDS,
    GIT_PROGRAM,
};
/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the narrow Git context.
use crate::source_move_apply_options::GitContext;
/// Import the process failure record and its text helpers.
use crate::source_move_apply_process_error::{
    ProcessFailure,
    exit_code_of,
    stderr_of,
};
/// Import the program builder for one child.
/// What:
///     `std::process::Command` owns the program name,
/// arguments and child-only environment.
/// Why:
///     building the command first lets the shared runner attach output files and start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // execFile(program, args, { cwd, env })
/// ```
use std::process::Command;
/// Import the duration ceiling type.
use std::time::Duration;

/// What:
///  `GitRequest` is one Git command's repository root,
///  words and optional environment.
///  Its sibling the context borrows the same data from the caller.
/// Why:
///  The backend receives a self-contained request a test stand-in can record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitRequest = { repositoryRoot: string; args: string[]; environment?: Record<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitRequest {
    /// The folder the command runs in.
    pub repository_root: std::path::PathBuf,
    /// The command's words,
    /// without the program name.
    pub args: Vec<String>,
    /// The child environment when a fixture names one.
    pub environment: Option<std::collections::BTreeMap<String, String>>,
}

/// What:
///  `GitBackend` runs one Git argument array and answers its standard output or failure.
///  Its siblings are the production process backend and a scripted test stand-in.
/// Why:
///  No test runs real Git or `git commit`,
///  and a caller can supply its own bounded backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GitBackend { run(request: GitRequest): Promise<string> }
/// ```
pub trait GitBackend {
    /// Run one command and return its captured raw standard output on success.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(request): Promise<string>;
    /// ```
    fn run(
        &self,
        request: &GitRequest,
    ) -> Result<String, ProcessFailure>;
}

/// What:
///  `PlainGitBackend` starts the plain `git` word through the shared bounded supervisor.
///  Its sibling a hardcoded program path would skip the search path and wrapper.
/// Why:
///  Production needs the plain `git` word with a finite ceiling and captured streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFile('git', args, { cwd: repositoryRoot, env: gitEnvironment, maxBuffer: OUTPUT_LIMIT_BYTES });
/// ```
pub struct PlainGitBackend;

/// What:
///  `impl GitBackend for PlainGitBackend` makes the real `git` runner usable behind the trait object.
/// Why:
///  the apply step takes a `&mut dyn GitBackend`,
///  so production passes this and a test passes a recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlainGitBackend implements GitBackend { ... }
/// ```
impl GitBackend for PlainGitBackend {
    /// What:
    ///  `run` executes one Git command and maps its exit status and streams to `ProcessFailure`.
    /// Why:
    ///  A nonzero status becomes the captured failure shape the refusal sentence prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { stdout } = await execFileAsync('git', args, options); return stdout;
    /// ```
    fn run(
        &self,
        request: &GitRequest,
    ) -> Result<String, ProcessFailure> {
        // What: The child command builder with its working folder and argument words.
        // Why: The shared runner starts exactly this command and captures both streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command('git'); command.current_dir(repositoryRoot); command.args(args);
        // ```
        let mut command: Command = Command::new(GIT_PROGRAM);
        command.current_dir(request.repository_root.as_path());
        command.args(request.args.as_slice());
        if let Some(environment) = request.environment.as_ref() {
            command.env_clear();
            command.envs(environment.iter());
        }
        // What: The bounded run result.
        // Why: A failed start or nonzero exit becomes a captured process failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await runBounded(command, deadline);
        // ```
        let ceiling: Duration = Duration::from_millis(GIT_DEADLINE_MILLISECONDS);
        match output_of_within_bound(&mut command, ceiling) {
            Ok(output) => {
                if output.status.success() {
                    return Ok(String::from_utf8_lossy(output.stdout.as_slice()).into_owned());
                }
                return Err(ProcessFailure {
                    exit_code: output.status.code(),
                    stdout: Some(String::from_utf8_lossy(output.stdout.as_slice()).into_owned()),
                    stderr: Some(String::from_utf8_lossy(output.stderr.as_slice()).into_owned()),
                });
            }
            Err(_) => return Err(ProcessFailure::default()),
        }
    }
}

/// What:
///  `git` runs one command through the backend,
///  trims successful output and words a failure.
///  Its sibling returning the raw result would repeat the error sentence at each caller.
/// Why:
///  Every Git step expects trimmed output or the captured `git <args> exited <code>: <stderr>` sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function git({ options, args }): Promise<string>
/// ```
pub fn git(
    context: &GitContext,
    args: &[String],
    backend: &dyn GitBackend,
) -> Result<String, SourceMoveApplyError> {
    // What: The request passed to the configured backend.
    // Why: A scripted stand-in answers from this exact argument array and working folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await execFileAsync('git', args, { cwd, env });
    // ```
    let request: GitRequest = GitRequest {
        repository_root: context.repository_root.clone(),
        args: args.to_vec(),
        environment: context.environment.clone(),
    };
    match backend.run(&request) {
        Ok(stdout) => return Ok(stdout.trim().to_string()),
        Err(failure) => {
            return Err(SourceMoveApplyError::other(format!(
                "git {} exited {}: {}",
                args.join(" "),
                exit_code_of(&failure),
                stderr_of(&failure)
            )));
        }
    }
}
