//! What:
//!  Starting one install command without a shell,
//!  bounded,
//!  and turning its outcome into the captured refusal sentence.
//! Why:
//!  The install command and its step runner must run no shell,
//!  keep every argument whole,
//!  stop a command that runs past its deadline,
//!  and name the step and output when it fails.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runGateCommand, runGateCommandOrThrow, stepNameOf } from './native-gate-run.ts';
//! ```

/// Import `Command` to start a program with explicit arguments and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // execFile(program, args, options)
/// ```
use std::process::Command;
/// Import `Duration` for the deadline of one command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // timeout: deadlineMilliseconds
/// ```
use std::time::Duration;
/// Import `PathBuf` for the working directory stored in a command request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd: workingDirectory
/// ```
use std::path::PathBuf;
/// Import JavaScript-compatible trimming for the last lines of a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // line.trim()
/// ```
use crate::installation_javascript_text::javascript_trimmed;
/// Import the refusal type shared with the installation helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the shared supervisor's bounded captured child run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await execFileAsync(program, args, { timeout, killSignal: 'SIGKILL' })
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// What:
///  `PROMPTLESS_GIT_SETTINGS` are the two variables that keep Git from asking for a password.
///  Its sibling would be a map allocating on each command.
/// Why:
///  Every Git query and install step overlays these settings so none waits on a prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const promptlessGitSettings = { GIT_ASKPASS: '', GIT_TERMINAL_PROMPT: '0' };
/// ```
pub const PROMPTLESS_GIT_SETTINGS: [(&str, &str); 2] =
    [("GIT_ASKPASS", ""), ("GIT_TERMINAL_PROMPT", "0")];

/// What:
///  `InstallCommandRequest` is one program with its whole argument array,
///  deadline,
///  environment and working directory.
///  Its fields own `String` and `Vec<String>` (siblings `&str` and `&[String]`)
///  because a request may outlive the caller's borrowed words;
///  `deadline` is `Duration` (sibling milliseconds as `u64`) because the
///  supervisor's bounded wait takes a duration.
/// Why:
///  The step runner and the install flow hand one complete typed request to
///  the process seam without changing process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandRequest = {
///   readonly program: string;
///   readonly args: readonly string[];
///   readonly deadlineMilliseconds: number;
///   readonly environment: readonly (readonly [string, string])[];
///   readonly workingDirectory: string;
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallCommandRequest {
    /// What:
    /// `program` is the executable name or path to start.
    /// Why:
    ///  The started program is found by the caller's `PATH` or named by path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly program: string;
    /// ```
    pub program: String,
    /// What:
    /// `args` holds each argument as its own owned `String`.
    /// Why:
    ///  No shell splits or joins any argument.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly args: readonly string[];
    /// ```
    pub args: Vec<String>,
    /// What:
    /// `deadline` is how long the command may run before it is stopped.
    /// Why:
    ///  Nothing in the install waits forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly deadlineMilliseconds: number;
    /// ```
    pub deadline: Duration,
    /// What:
    /// `environment` holds every variable the child receives as pairs.
    /// Why:
    ///  Tests isolate the child without changing this process's environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly environment: Readonly<Record<string, string>>;
    /// ```
    pub environment: Vec<(String, String)>,
    /// What:
    /// `working_directory` is the folder the child runs in.
    /// Why:
    ///  Git queries and steps run in a named checkout or the installer folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly workingDirectory: string;
    /// ```
    pub working_directory: PathBuf,
}

/// What:
///  `InstallCommandOutcome` is what a command printed and how it ended.
///  `status` is `i32` matching an exit status (sibling `u8` would need casting
///  and cannot hold the captured minus one);
///  `problem` is `Option<String>` (sibling empty string cannot tell an absent
///  problem from a nonempty one).
/// Why:
///  The refusal builder reads whether the command timed out,
///  could not run,
///  or exited with a failure status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = {
///   readonly status: number;
///   readonly stdout: string;
///   readonly stderr: string;
///   readonly timedOut: boolean;
///   readonly problem?: string;
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallCommandOutcome {
    /// What:
    /// `status` is the exit status,
    /// or minus one when there was none.
    /// Why:
    ///  A stopped or unstarted command has no exit status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly status: number;
    /// ```
    pub status: i32,
    /// What:
    /// `stdout` owns the captured standard output as text.
    /// Why:
    ///  Callers read a version line and a lock diff from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly stdout: string;
    /// ```
    pub stdout: String,
    /// What:
    /// `stderr` owns the captured standard error as text.
    /// Why:
    ///  Refusals quote the command's last lines from both streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly stderr: string;
    /// ```
    pub stderr: String,
    /// What:
    /// `timed_out` tells whether the deadline stopped the command.
    /// Why:
    ///  The captured refusal names the deadline instead of quoting silence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly timedOut: boolean;
    /// ```
    pub timed_out: bool,
    /// What:
    /// `problem` carries why the command never ran to an exit.
    /// Why:
    ///  A refused start or signal ending has no status to report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly problem?: string;
    /// ```
    pub problem: Option<String>,
}

/// What:
///  `InstallCommandRunner` is the typed seam that runs one request.
///  Its siblings would be a free function (tests cannot inject outcomes) or a
///  global environment change (forbidden in threaded tests).
/// Why:
///  The step runner and install flow are tested with both scripted outcomes and
///  the real bounded process runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandRunner = (request: GateCommandRequest) => Promise<GateCommandOutcome>;
/// ```
pub trait InstallCommandRunner {
    /// What:
    /// `run` starts the request and returns its captured outcome.
    /// Why:
    ///  Every command of the install passes through one seam.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(request: GateCommandRequest): Promise<GateCommandOutcome>;
    /// ```
    fn run(
        &mut self,
        request: &InstallCommandRequest,
    ) -> InstallCommandOutcome;
}

/// What:
///  `RealInstallCommandRunner` starts the real bounded child process.
///  Its sibling is a scripted test runner.
/// Why:
///  The binary and the step runner need the actual supervisor-backed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realRunner = async (request) => await runGateCommand(request);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct RealInstallCommandRunner;

/// What:
///  `impl InstallCommandRunner for RealInstallCommandRunner` builds the child
///  command and awaits it through the shared supervisor.
/// Why:
///  One implementation owns the environment clearing and outcome translation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGateCommand({ program, args, deadlineMilliseconds, environment, workingDirectory }) { ... }
/// ```
impl InstallCommandRunner for RealInstallCommandRunner {
    /// What:
    /// `run` starts `request` with its explicit environment and deadline.
    /// Why:
    ///  The install never changes process-wide state and never waits forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await runGateCommand(request);
    /// ```
    fn run(
        &mut self,
        request: &InstallCommandRequest,
    ) -> InstallCommandOutcome {
        // What:
        //  `command` owns the `Command` builder for this one child; the sibling
        //  `process::Command` in the standard library is the same type.
        // Why:
        //  Each argument is passed whole and the supervisor starts the child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(request.program);
        // ```
        let mut command: Command = Command::new(request.program.as_str());
        // What: `.args` adds each argument string from the request slice.
        // Why:  No shell receives or splits the arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.args(request.args);
        // ```
        command.args(&request.args);
        // What: `.env_clear()` drops inherited variables before explicit ones.
        // Why:  The child environment is exactly the pairs the caller names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // env: Object.fromEntries(request.environment)
        // ```
        command.env_clear();
        // What: `for` walks the explicit environment pairs.
        // Why:  Every pair is set on the child rather than this process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, value] of request.environment) command.env(name, value);
        // ```
        for (name, value) in &request.environment {
            // What: `.env` sets one child-only variable.
            // Why:  The step receives the environment the caller stated.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command.env(name, value);
            // ```
            command.env(name, value);
        }
        // What: `.current_dir` sets where the child runs.
        // Why:  Install steps and Git queries run in the named checkout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.cwd = request.workingDirectory;
        // ```
        command.current_dir(request.working_directory.as_path());
        // What:
        //  `output` is the supervisor's `Result` of the completed child output
        //  or the start, timeout error.
        // Why:
        //  The supervisor keeps output in anonymous files and stops a child at
        //  the deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await outputOfWithinBound(command, deadline);
        // ```
        let output: std::io::Result<std::process::Output> =
            output_of_within_bound(&mut command, request.deadline);
        // What: `match` separates completed, timed-out and unstarted runs.
        // Why:  The captured outcome shapes differ for those three branches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { ... } catch (error) { ... }
        // ```
        return match output {
            Ok(completed) => {
                // What: `status_code` is the child's exit status, when it exited.
                // Why:  A signal ending has no exit code and the captured code
                //       reports a problem instead.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const statusCode = completed.status.code;
                // ```
                let status_code: Option<i32> = completed.status.code();
                // What:
                //  Both streams are decoded with replacement for invalid bytes,
                //  matching Node's UTF-8 strings.
                // Why:
                //  The outcome stores owned text for later refusal and printing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const stdout = completed.stdout.toString('utf8');
                // ```
                let stdout_text: String =
                    String::from_utf8_lossy(completed.stdout.as_slice()).into_owned();
                // What: `stderr_text` decodes the captured standard error stream.
                // Why:  A failing step quotes its standard error line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const stderr = completed.stderr.toString('utf8');
                // ```
                let stderr_text: String =
                    String::from_utf8_lossy(completed.stderr.as_slice()).into_owned();
                // What: `status` maps a missing exit code to minus one.
                // Why:  The captured `statusFieldOf` uses minus one for no code.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const status = statusCode ?? -1;
                // ```
                let status: i32 = match status_code {
                    Some(code) => code,
                    None => -1,
                };
                // What:
                //  A missing exit code becomes a nonempty problem sentence.
                // Why:
                //  The captured Node runner reports a signal-ended child under
                //  `could not be run` because it has no numeric status.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const problem = statusCode === null ? `Command failed: ${request.program}` : undefined;
                // ```
                let problem: Option<String> = if status_code.is_none() {
                    // What: `Some(text)` records why the child never exited normally.
                    // Why:  The refusal names a problem rather than status minus one.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { status: -1, stdout, stderr, timedOut: false, problem: 'Command failed: ...' };
                    // ```
                    Some(format!(
                        "Command failed: {} {}",
                        request.program,
                        request.args.join(" ")
                    ))
                } else {
                    // What: `None` means the child exited with a status.
                    // Why:  A nonzero status is reported as a failed command.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // undefined
                    // ```
                    None
                };
                // What:
                //  `InstallCommandOutcome { .. }` returns the completed outcome
                //  with both streams and the translated status.
                // Why:
                //  The caller decides whether to throw or print.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { status, stdout, stderr, timedOut: false, ...(problem ? { problem } : {}) };
                // ```
                InstallCommandOutcome {
                    status,
                    stdout: stdout_text,
                    stderr: stderr_text,
                    timed_out: false,
                    problem,
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
                // What:
                //  `InstallCommandOutcome { timed_out: true, .. }` records that
                //  the deadline stopped the child with no captured output.
                // Why:
                //  The captured timeout refusal names the bound and never quotes
                //  partial output.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { status: -1, stdout: '', stderr: '', timedOut: true };
                // ```
                InstallCommandOutcome {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: true,
                    problem: None,
                }
            }
            Err(error) => {
                // What:
                //  `problem` owns the start or await error text as a `String`
                //  (sibling `&str` borrows the dropped error).
                // Why:
                //  A refused start is reported as a problem, not an exit status.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const problem = String(error);
                // ```
                let problem: String = error.to_string();
                // What: `InstallCommandOutcome` carries the problem with no output.
                // Why:  The caller wraps the problem in a refusal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { status: -1, stdout: '', stderr: '', timedOut: false, problem };
                // ```
                InstallCommandOutcome {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: false,
                    problem: Some(problem),
                }
            }
        };
    }
}

/// What:
///  `environment_with_promptless_git_settings` copies the environment pairs and
///  overlays the two promptless Git settings.
///  Its sibling would mutate the caller's vector in place.
/// Why:
///  Every Git command and install step must run without a password prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...environment, ...promptlessGitSettings }
/// ```
pub fn environment_with_promptless_git_settings(
    environment: &[(String, String)]
) -> Vec<(String, String)> {
    // What:
    //  `overlaid` owns a `Vec<(String, String)>` copy of the environment pairs
    //  (sibling slice borrows and cannot append).
    // Why:
    //  The request owns its environment and the caller's slice stays unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlaid: Array<[string, string]> = [...environment];
    // ```
    let mut overlaid: Vec<(String, String)> = environment.to_vec();
    // What: `for` appends the two promptless settings after the caller's pairs.
    // Why:
    //  Later pairs win when the child sets its environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of Object.entries(promptlessGitSettings)) overlaid.push([name, value]);
    // ```
    for (name, value) in PROMPTLESS_GIT_SETTINGS {
        // What: `.push` adds one setting pair at the end.
        // Why:  The promptless value overrides any caller value of that name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // overlaid.push([name, value]);
        // ```
        overlaid.push((String::from(name), String::from(value)));
    }
    // What: `overlaid` returns the copied environment with both settings.
    // Why:  The command runner consumes it without touching process state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return overlaid;
    // ```
    return overlaid;
}

/// What:
///  `step_name_of_command` names one command by its program and first argument.
///  Its sibling `step_name_of` in the step plan names every argument.
/// Why:
///  Refusals quote enough to identify the step without echoing every argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stepNameOf({ program, args }) {
///   return args.length === 0 ? program : `${program} ${args[0] ?? ''}`;
/// }
/// ```
pub fn step_name_of_command(
    program: &str,
    args: &[String],
) -> String {
    // What: `first` borrows the optional first argument.
    // Why:  A command with no arguments is named by its program alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = args[0];
    // ```
    let first: Option<&String> = args.first();
    // What: `match` returns the program alone or program and first word.
    // Why:  The captured sentence omits the trailing space for no arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return first === undefined ? program : `${program} ${first}`;
    // ```
    return match first {
        None => program.to_string(),
        Some(argument) => format!("{program} {argument}"),
    };
}

/// What:
///  `last_lines` returns the last ten non-whitespace lines of a failed
///  command's output,
///  trimmed.
///  Its sibling `summary_lines_of` keeps first matching lines for a report.
/// Why:
///  The captured failure sentence quotes the command's last words in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastLines(output: string): readonly string[] {
///   return output.split('\n').filter(line => line.trim() !== '').slice(-10).map(line => line.trim());
/// }
/// ```
fn last_lines(output: &str) -> Vec<String> {
    // What:
    //  `kept` owns a `Vec<String>` (sibling `Vec<&str>` borrows the temporary
    //  combined output).
    // Why:
    //  The joined refusal owns its quoted lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<String> = Vec::new();
    // What: `.split('\n')` visits every line segment including a blank tail.
    // Why:
    //  The captured filter drops blank lines and keeps the last ten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of output.split('\n')) { ... }
    // ```
    for line in output.split('\n') {
        // What: `trimmed` borrows the segment without ECMAScript whitespace.
        // Why:  The blank check and quoted text use the same trim.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = javascript_trimmed(line);
        // What: A nonempty trimmed line is kept.
        // Why:  Blank lines never appear in the refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (trimmed !== '') kept.push(trimmed);
        // ```
        if !trimmed.is_empty() {
            // What: `.to_owned()` copies the trimmed line into the vector.
            // Why:  The line outlives the input buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept.push(trimmed);
            // ```
            kept.push(trimmed.to_owned());
        }
    }
    // What:
    //  `start` is where the last ten kept lines begin, or zero when fewer.
    // Why:
    //  The captured refusal keeps at most ten lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = Math.max(0, kept.length - 10);
    // ```
    let start: usize = kept.len().saturating_sub(10);
    // What: `.split_off(start)` moves the tail into a new vector.
    // Why:
    //  Returning the tail avoids cloning the quoted lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept.slice(-10);
    // ```
    return kept.split_off(start);
}

/// What:
///  `run_command_or_throw` refuses a timed-out,
///  unstarted or nonzero command the way the captured runner does.
/// Why:
///  Install steps and Git queries turn a failed outcome into the exact refusal
///  sentence with the step name and quoted output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runGateCommandOrThrow(request): Promise<GateCommandOutcome> {
///   const outcome = await runGateCommand(request);
///   if (outcome.timedOut) throw new NativeGateError(...);
///   if (outcome.problem !== undefined) throw new NativeGateError(...);
///   if (outcome.status !== 0) throw new NativeGateError(...);
///   return outcome;
/// }
/// ```
pub fn run_command_or_throw(
    request: &InstallCommandRequest,
    outcome: InstallCommandOutcome,
) -> Result<InstallCommandOutcome, InstallationGateError> {
    // What: `step` names the command by its program and first argument.
    // Why:  Every refusal sentence begins with that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = stepNameOf({ program: request.program, args: request.args });
    // ```
    let step: String = step_name_of_command(request.program.as_str(), request.args.as_slice());
    // What: `timed_out` selects the captured deadline refusal.
    // Why:
    //  A stopped command is reported with its bound and not its silence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.timedOut) { ... }
    // ```
    if outcome.timed_out {
        // What: `bound` renders the deadline milliseconds for the sentence.
        // Why:  The captured sentence names the exact bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bound = String(request.deadlineMilliseconds);
        // ```
        let bound: u128 = request.deadline.as_millis();
        // What: `Err` wraps the captured timeout refusal.
        // Why:  A stopped command never reads as a successful answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${step} was still running after ${bound} ms, the bound it is given, so it was stopped and told nothing.`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{step} was still running after {bound} ms, the bound it is given, so it was stopped and told nothing."
        )));
    }
    // What: `Some(problem)` handles a command that could not run.
    // Why:  A refused start or signal ending has no exit status to quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.problem !== undefined) throw new NativeGateError(`${step} could not be run: ${outcome.problem}`);
    // ```
    if let Some(problem) = outcome.problem.as_deref() {
        // What: `Err` wraps the captured could-not-be-run refusal.
        // Why:  The caller reports the step and its problem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${step} could not be run: ${problem}`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{step} could not be run: {problem}"
        )));
    }
    // What: `status` is nonzero when the command exited with a failure status.
    // Why:  Only a zero status lets the output answer the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.status !== 0) { ... }
    // ```
    if outcome.status != 0 {
        // What:
        //  `combined` owns standard error then a newline then standard output,
        //  in the captured order.
        // Why:
        //  The refusal quotes both streams with standard error first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const combined = `${outcome.stderr}\n${outcome.stdout}`;
        // ```
        let combined: String = format!("{}\n{}", outcome.stderr, outcome.stdout);
        // What: `quoted` joins the last trimmed lines with `" | "`.
        // Why:  The captured refusal puts every quoted line in one sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quoted = lastLines(combined).join(' | ');
        // ```
        let quoted: String = last_lines(combined.as_str()).join(" | ");
        // What: `Err` wraps the captured failed-status refusal.
        // Why:  The caller reports the status and quoted output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${step} failed with status ${outcome.status} and said: ${quoted}`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{step} failed with status {} and said: {quoted}",
            outcome.status
        )));
    }
    // What: `Ok(outcome)` returns the successful completed command.
    // Why:  Callers read its standard output or exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome;
    // ```
    return Ok(outcome);
}
