//! What:
//!  The bounded Git queries the install command makes.
//! Why:
//!  The command reads the lock diff,
//!  the common Git directory,
//!  and the installed wrapper's version lines through Git with the promptless
//!  settings and the captured bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runGateCommandOrThrow } from './native-gate-run.ts';
//! import { gitDeadlineMilliseconds, gitProgram, promptlessGitSettings } from './native-gate-paths.ts';
//! ```

/// Import the command request,
/// outcome,
/// runner seam,
/// refusal builder and promptless environment overlay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use crate::install_execution_command::{
    InstallCommandOutcome,
    InstallCommandRequest,
    InstallCommandRunner,
    environment_with_promptless_git_settings,
    run_command_or_throw,
};
/// Import the refusal type for a failed Git query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the captured Git bound and program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitDeadlineMilliseconds, gitProgram } from './native-gate-paths.ts';
/// ```
use crate::installation_git_common_directory::{
    GIT_DEADLINE_MILLISECONDS,
    GIT_PROGRAM,
};
/// Import JavaScript trimming for Git's common directory answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // .trim()
/// ```
use crate::installation_javascript_text::javascript_trimmed;
/// Import the lockfile name the diff names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockFileName } from './native-install-steps.ts';
/// ```
use crate::installation_release_version::LOCK_FILE_NAME;
/// Import `Path` for the installer working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // workingDirectory
/// ```
use std::path::Path;
/// Import `Duration` for the captured Git bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: gitDeadlineMilliseconds
/// ```
use std::time::Duration;

/// What:
///  `ask_git_with` runs one bounded `git -C <repository> <args>` query and
///  returns its standard output.
/// Why:
///  The install's lock diff and common-directory queries share one Git request
///  shape with promptless settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askGit({ repository, args }): Promise<string> {
///   return (await runGateCommandOrThrow({ program: gitProgram, args: ['-C', repository, ...args], deadlineMilliseconds: gitDeadlineMilliseconds, environment: { ...process.env, ...promptlessGitSettings } })).stdout;
/// }
/// ```
pub fn ask_git_with(
    runner: &mut dyn InstallCommandRunner,
    repository: &str,
    args: &[String],
    environment: &[(String, String)],
    working_directory: &Path,
) -> Result<String, InstallationGateError> {
    // What:
    //  `full_args` owns the `-C` pair followed by the query arguments
    //  (sibling slice borrows and cannot prepend without allocation).
    // Why:
    //  Every Git query of this module targets the named checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fullArgs = ['-C', repository, ...args];
    // ```
    let mut full_args: Vec<String> = vec![String::from("-C"), repository.to_owned()];
    // What: `.extend` copies the query's own arguments after the checkout pair.
    // Why:
    //  The caller states only the arguments after `-C <checkout>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fullArgs.push(...args);
    // ```
    full_args.extend(args.iter().cloned());
    // What: `request` owns the complete Git command with the captured bound.
    // Why:
    //  The supervisor enforces the deadline and no shell runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { program: gitProgram, args: fullArgs, deadlineMilliseconds: gitDeadlineMilliseconds, environment: { ...environment, ...promptlessGitSettings }, workingDirectory: process.cwd() };
    // ```
    let request: InstallCommandRequest = InstallCommandRequest {
        program: String::from(GIT_PROGRAM),
        args: full_args,
        deadline: Duration::from_millis(GIT_DEADLINE_MILLISECONDS),
        environment: environment_with_promptless_git_settings(environment),
        working_directory: working_directory.to_path_buf(),
    };
    // What: `outcome` is the runner's captured result.
    // Why:  The refusal builder checks the command's ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runGateCommand(request);
    // ```
    let outcome: InstallCommandOutcome = runner.run(&request);
    // What: `completed` is the successful outcome or the captured refusal.
    // Why:  A failed Git query stops the install with its quoted last lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const completed = await runGateCommandOrThrow(request);
    // ```
    let completed: InstallCommandOutcome = run_command_or_throw(&request, outcome)?;
    // What: `completed.stdout` returns Git's standard output unchanged.
    // Why:  The lock diff and version checks read it as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return completed.stdout;
    // ```
    return Ok(completed.stdout);
}

/// What:
///  `lock_diff_from_commit_with` asks Git for the lockfile's difference from
///  the commit the checkout points at.
/// Why:
///  The diff is both the review surface and what a lock commit would record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lockDiffFromCommit({ repository }): Promise<string> {
///   return await askGit({ repository, args: ['diff', 'HEAD', '--', lockFileName] });
/// }
/// ```
pub fn lock_diff_from_commit_with(
    runner: &mut dyn InstallCommandRunner,
    repository: &str,
    environment: &[(String, String)],
    working_directory: &Path,
) -> Result<String, InstallationGateError> {
    // What:
    //  `args` holds the fixed diff arguments naming the lockfile
    //  (sibling borrowed slice would borrow temporary strings).
    // Why:
    //  Every lock diff asks the same path against `HEAD`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['diff', 'HEAD', '--', lockFileName];
    // ```
    let args: Vec<String> = vec![
        String::from("diff"),
        String::from("HEAD"),
        String::from("--"),
        String::from(LOCK_FILE_NAME),
    ];
    // What: `ask_git_with` returns the diff text.
    // Why:  The caller prints it or checks whether it is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await askGit({ repository, args });
    // ```
    return ask_git_with(
        runner,
        repository,
        args.as_slice(),
        environment,
        working_directory,
    );
}

/// What:
///  `git_common_directory_with` asks Git for one checkout's absolute common Git
///  directory.
/// Why:
///  A linked worktree shares the timing record beside the main checkout's
///  common directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gitCommonDirectory({ repository }): Promise<string> {
///   return (await runGateCommandOrThrow({ program: gitProgram, args: ['-C', repository, 'rev-parse', '--path-format=absolute', '--git-common-dir'], deadlineMilliseconds: gitDeadlineMilliseconds, environment: { ...process.env, ...promptlessGitSettings } })).stdout.trim();
/// }
/// ```
pub fn git_common_directory_with(
    runner: &mut dyn InstallCommandRunner,
    repository: &str,
    environment: &[(String, String)],
    working_directory: &Path,
) -> Result<String, InstallationGateError> {
    // What:
    //  `args` holds the fixed rev-parse arguments for the absolute common
    //  directory.
    // Why:
    //  The install reads the timing record from that directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['rev-parse', '--path-format=absolute', '--git-common-dir'];
    // ```
    let args: Vec<String> = vec![
        String::from("rev-parse"),
        String::from("--path-format=absolute"),
        String::from("--git-common-dir"),
    ];
    // What: `answer` is Git's untrimmed standard output.
    // Why:
    //  The captured function trims the directory path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await askGit({ repository, args });
    // ```
    let answer: String = ask_git_with(
        runner,
        repository,
        args.as_slice(),
        environment,
        working_directory,
    )?;
    // What: `javascript_trimmed` borrows the path without ECMAScript whitespace.
    // Why:
    //  Git ends the directory with a newline that the path must not keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer.trim();
    // ```
    let trimmed: &str = javascript_trimmed(answer.as_str());
    // What: `trimmed.to_owned()` returns an owned directory path.
    // Why:
    //  The answer buffer is dropped before the caller joins the timing file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trimmed;
    // ```
    return Ok(trimmed.to_owned());
}

/// What:
///  `git_version_command_with` runs one Git version command inside the checkout.
/// Why:
///  The installed release is checked with `git --version` and the root-mode
///  words from inside the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runVersionCommand({ repository, args, environment }): Promise<GateCommandOutcome> {
///   return await runGateCommandOrThrow({ program: gitProgram, args, deadlineMilliseconds: gitDeadlineMilliseconds, environment: { ...environment, ...promptlessGitSettings }, workingDirectory: repository });
/// }
/// ```
pub fn git_version_command_with(
    runner: &mut dyn InstallCommandRunner,
    repository: &str,
    args: &[String],
    environment: &[(String, String)],
) -> Result<InstallCommandOutcome, InstallationGateError> {
    // What: `request` owns the Git version command with its checkout as cwd.
    // Why:
    //  The captured install runs these queries in the repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { program: gitProgram, args, deadlineMilliseconds: gitDeadlineMilliseconds, environment: { ...environment, ...promptlessGitSettings }, workingDirectory: repository };
    // ```
    let request: InstallCommandRequest = InstallCommandRequest {
        program: String::from(GIT_PROGRAM),
        args: args.to_vec(),
        deadline: Duration::from_millis(GIT_DEADLINE_MILLISECONDS),
        environment: environment_with_promptless_git_settings(environment),
        working_directory: std::path::PathBuf::from(repository),
    };
    // What: `outcome` is the runner's captured result.
    // Why:  The refusal builder checks the command's ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runGateCommand(request);
    // ```
    let outcome: InstallCommandOutcome = runner.run(&request);
    // What: `run_command_or_throw` returns the completed outcome or refusal.
    // Why:  A failed version query stops the install before its release check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runGateCommandOrThrow(request);
    // ```
    return run_command_or_throw(&request, outcome);
}
