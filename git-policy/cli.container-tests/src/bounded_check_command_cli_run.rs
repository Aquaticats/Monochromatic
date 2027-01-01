//! What:
//!  The verification-checks command body:
//!  run every named check in its own bounded scope,
//!  print the commit and one result per check,
//!  and leave answers when asked.
//! Why:
//!  This is the Rust equivalent of the `native-ts-checks` entry point,
//!  keeping the existing command's arguments,
//!  outcomes and answer files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await runGateMain({ main });
//! ```

/// Import the parsed option reader and settings builder.
///
/// What:
///     `parse_verification_checks_options`,
///     `verification_checks_settings` and `named_checks_of_settings` turn the command line into named checks.
/// Why:
///     options and defaults are resolved before any scope starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions, ... } from './native-gate-arguments.ts';
/// ```
use crate::bounded_check_command_cli_arguments::{
    VerificationChecksSettings,
    named_checks_of_settings,
    parse_verification_checks_options,
    verification_checks_settings,
    write_answer_for_check,
    write_ended_record,
};
/// Import the bounded commit line reader.
///
/// What:
///     `commit_lines_of_for_verification_checks` prints the checkout and commit the checks ran on.
/// Why:
///     a log then says which checkout and commit was checked with the shared bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitLinesOf } from './native-check-commit-line.ts';
/// ```
use crate::bounded_check_command_commit_query::commit_lines_of_for_verification_checks;
/// Import the check result builder and its records.
///
/// What:
///     `CheckRun`,
///     `CheckResult` and `result_lines_of` decide and print one check's lines and verdict.
/// Why:
///     the command prints these lines and writes the same verdict into the answer file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resultLinesOf } from './native-ts-checks.ts';
/// ```
use crate::bounded_check_command_results::{
    CheckResult,
    CheckRun,
    result_lines_of,
};
/// Import the scope name and run token helpers.
///
/// What:
///     `check_scope_name` and `run_token_of_scopes` give each check a unique scope name.
/// Why:
///     two runs of one check in the same second must not share a unit name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkScopeName, runTokenOfScopes } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_names::{
    CHECK_FAILED_EXIT_CODE,
    check_scope_name,
    run_token_of_scopes,
};
/// Import the scope runner and its input.
///
/// What:
///     `ScopeRunInput` and `run_in_capped_scope` run one command in its capped scope.
/// Why:
///     each check task runs through the portable scope runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInCappedScope } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_run::{
    ScopeRunInput,
    run_in_capped_scope,
};
/// Import the local moment record.
///
/// What:
///     `LocalMoment` carries the run's start moment for every scope stamp.
/// Why:
///     all scopes of one run carry the same second-precise stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date()
/// ```
use crate::gate_scope_unit_name::{
    LocalMoment,
    local_stamp,
};
/// Import the refusal type.
///
/// What:
///     `NativeGateError` is the command's one refusal error.
/// Why:
///     the run boundary prints it as one sentence and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the ordered environment map.
///
/// What:
///     `BTreeMap<String, String>` is the complete child environment.
/// Why:
///     every check scope receives the run's environment explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NodeJS.ProcessEnv
/// ```
use std::collections::BTreeMap;
/// Import path type for the scope working directory.
///
/// What:
///     `Path` borrows the checkout folder a check runs in.
/// Why:
///     the scope start sets its working directory without changing the process directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workingDirectory
/// ```
use std::path::Path;

/// One checklist of the verification-checks command and its run environment.
///
/// What:
///     `VerificationChecksRunInput` borrows the arguments,
///     environment,
///     working directory,
///     clock moment and line printer;
///     its sibling positional arguments would let a caller swap environment and directory.
/// Why:
///     the binary and in-process tests build one named input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { argv, environment, workingDirectory, moment, print }
/// ```
pub struct VerificationChecksRunInput<'a> {
    /// Arguments after the program name.
    pub argv: &'a [String],
    /// The complete environment every check receives.
    pub environment: &'a BTreeMap<String, String>,
    /// The folder the checks run in when the worktree option is absent.
    pub working_directory: &'a str,
    /// The moment every scope name is stamped with.
    pub moment: LocalMoment,
    /// Prints one product line to standard output.
    pub print: &'a mut dyn FnMut(&str),
}

/// Run every check at once,
/// print their results,
/// and answer the exit status.
///
/// What:
///     parses settings,
///     starts one scope per named check concurrently,
///     writes each answer as that check ends,
///     prints the commit line then every result line in input order,
///     and records the ended status when an answer folder was given.
/// Why:
///     the existing CLI runs the checks of a change in capped scopes and exits 0 or 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<number>
/// ```
pub fn run_verification_checks(
    input: VerificationChecksRunInput<'_>
) -> Result<i32, NativeGateError> {
    // What: destructuring splits the borrowed input fields.
    // Why:  the threads borrow the environment and settings while the printer stays on this thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { argv, environment, workingDirectory, moment, print } = input;
    // ```
    let VerificationChecksRunInput {
        argv,
        environment,
        working_directory,
        moment,
        print,
    } = input;
    // What: `options` parses the command line.
    // Why:  bad options or caps stop the run before any scope starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = gateOptions({ argv, knownOptions });
    // ```
    let options = parse_verification_checks_options(argv)?;
    // What: `settings` resolves defaults and validates caps.
    // Why:  one checked record serves every check of the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = textOption(...); const deadlineMilliseconds = ...; const caps = checkCapsFromOptions(...); const tasks = ...;
    // ```
    let settings: VerificationChecksSettings =
        verification_checks_settings(&options, working_directory)?;
    // What: `named` pairs every task with a unique label.
    // Why:  each check's scope name and answer file derive from its label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = namedChecks({ tasks });
    // ```
    let named = named_checks_of_settings(&settings)?;
    // What: `stamp` is the one second-precise local moment all scope names share.
    // Why:  every check of one run belongs to one stamped run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamp = localStamp({ moment });
    // ```
    let stamp: String = local_stamp(moment)?;
    // What: `run_token` is the run identity every scope name carries.
    // Why:  another run of the same checks in the same second gets other unit names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runToken = runTokenOfScopes();
    // ```
    let run_token: String = run_token_of_scopes();
    // What: `results_directory` is the optional answer folder as a borrowed text.
    // Why:  threads copy this small option without owning the settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultsDirectory = options.values.get(resultsDirectoryOption);
    // ```
    let results_directory: Option<&str> = settings.results_directory.as_deref();
    // What: `checked` holds every check and its result in input order after joining.
    // Why:  the command prints results in the order the caller named them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checked = await Promise.all(named.map(...));
    // ```
    let mut checked: Vec<(CheckRun, CheckResult)> = Vec::new();
    // What: `failure` holds the first refusal returned by a check thread.
    // Why:  a failed check setup still joins the remaining threads before answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Promise.all rejects with the first error
    // ```
    let mut failure: Option<NativeGateError> = None;
    // What: `thread::scope` bounds the concurrent check threads to this block.
    // Why:  threads borrow the settings and environment without owning copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(...)
    // ```
    std::thread::scope(|scope| {
        // What: `handles` keeps one join handle per named check in input order.
        // Why:  joining in this order restores the caller's output order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handles = named.map((one) => runOne(one));
        // ```
        let mut handles = Vec::new();
        // What: `for` starts one thread per named check.
        // Why:  all checks start at once as the TypeScript's Promise.all does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const one of named) { handles.push(runOne(one)); }
        // ```
        for one in &named {
            // What: `caps` borrows the validated cap record for the thread.
            // Why:  each scope start reads the same bounds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const caps = settings.caps;
            // ```
            let caps = &settings.caps;
            // What: `deadline` copies the resolved millisecond bound.
            // Why:  the scope input takes a plain number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const deadlineMilliseconds = settings.deadlineMilliseconds;
            // ```
            let deadline: u64 = settings.deadline_milliseconds;
            // What: `worktree` borrows the resolved checkout text.
            // Why:  every check runs in that directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const worktree = settings.worktree;
            // ```
            let worktree: &str = settings.worktree.as_str();
            // What: `stamp_text` and `token_text` borrow the shared name parts.
            // Why:  the thread builds its one scope name from them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stampText = stamp; const tokenText = runToken;
            // ```
            let stamp_text: &str = stamp.as_str();
            let token_text: &str = run_token.as_str();
            // What: `handle` spawns the thread that runs one check and writes its answer.
            // Why:  checks overlap while answers are written as each ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // handles.push(scope.spawn(move || runOne(one)));
            // ```
            let handle = scope.spawn(
                move || -> Result<(CheckRun, CheckResult), NativeGateError> {
                    // What: `scope_name` names this check's scope.
                    // Why:  the start, stop and answer all carry the same name.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const scope = checkScopeName({ label: one.label, stamp, runToken });
                    // ```
                    let scope_name: String =
                        check_scope_name(one.label.as_str(), stamp_text, token_text);
                    // What: `task_words` holds the pants export-codegen task arguments.
                    // Why:  the check runs the task the caller named in a scope.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // args: ['--no-pantsd', 'export-codegen', one.task]
                    // ```
                    let task_words: Vec<String> = vec![
                        String::from("--no-pantsd"),
                        String::from("export-codegen"),
                        one.task.clone(),
                    ];
                    // What: `outcome` runs the task in its capped scope.
                    // Why:  the scope reports status, streams, bounds and leftovers.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const outcome = await runInCappedScope({ name: scope, caps, program: 'pants', args, deadlineMilliseconds, workingDirectory: worktree });
                    // ```
                    let outcome = run_in_capped_scope(ScopeRunInput {
                        name: scope_name.as_str(),
                        caps,
                        program: "pants",
                        args: task_words.as_slice(),
                        deadline_milliseconds: deadline,
                        working_directory: Some(Path::new(worktree)),
                        environment: Some(environment),
                        scope_program: None,
                        stop_program: None,
                        scope_root: None,
                        poll_milliseconds: None,
                    })?;
                    // What: `check` pairs the task and scope with its outcome.
                    // Why:  the result lines and answer file read one record.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const check = { task: one.task, scope, outcome };
                    // ```
                    let check = CheckRun {
                        task: one.task.clone(),
                        scope: scope_name,
                        outcome,
                    };
                    // What: `result` decides the lines and pass verdict of the check.
                    // Why:  a passing status without proof does not count as passed.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const result = await resultLinesOf({ check, worktree });
                    // ```
                    let result = result_lines_of(&check, worktree)?;
                    // What: `if let Some(directory)` writes this check's answer as it ends.
                    // Why:  a fast check is readable while a slow check still runs.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (resultsDirectory !== undefined) await writeCheckAnswerFile({ directory: resultsDirectory, label: one.label, answer });
                    // ```
                    if let Some(directory) = results_directory {
                        // What: `write_answer_for_check(...)` writes the atomic answer record.
                        // Why:  a write failure refuses the run.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // await writeCheckAnswerFile({ directory, label: one.label, answer: { task: one.task, scope, passed: result.passed, lines: result.lines } });
                        // ```
                        write_answer_for_check(directory, one.label.as_str(), &check, &result)?;
                    }
                    // What: `return Ok((check, result))` hands this check's answer to the main thread.
                    // Why:  printing waits for every check and then keeps caller order.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { check, result };
                    // ```
                    return Ok((check, result));
                },
            );
            // What: `.push(handle)` keeps the join handle in input order.
            // Why:  results are joined and printed in that order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // handles.push(handle);
            // ```
            handles.push(handle);
        }
        // What: `for handle in handles` joins every check thread.
        // Why:  no check outlives the run and the first refusal is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const handle of handles) await handle;
        // ```
        for handle in handles {
            // What: `joined` is the thread outcome.
            // Why:  a panic becomes a refusal instead of leaving checks unreported.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const joined = await handle;
            // ```
            match handle.join() {
                Ok(Ok(pair)) => {
                    // What: `.push(pair)` keeps the completed check in order.
                    // Why:  the main thread prints it after commit lines.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // checked.push(pair);
                    // ```
                    checked.push(pair);
                }
                Ok(Err(error)) => {
                    // What: `if failure.is_none()` keeps the first check refusal.
                    // Why:  one refusal sentence is reported.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (failure === undefined) failure = error;
                    // ```
                    if failure.is_none() {
                        // What: `failure = Some(error)` stores this refusal.
                        // Why:  it is returned after every thread has joined.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // failure = error;
                        // ```
                        failure = Some(error);
                    }
                }
                Err(_panic) => {
                    // What: `if failure.is_none()` builds a refusal for a panicked check thread.
                    // Why:  a defect never reads as a passing run.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (failure === undefined) failure = new NativeGateError('a check thread panicked');
                    // ```
                    if failure.is_none() {
                        // What: `failure = Some(NativeGateError::new(...))` stores the panic refusal.
                        // Why:  the command exits one with a sentence.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // failure = new NativeGateError('a check thread panicked');
                        // ```
                        failure = Some(NativeGateError::new("a check thread panicked"));
                    }
                }
            }
        }
    });
    // What: `if let Some(error) = failure` returns the first refusal.
    // Why:  the run refuses after joining every check thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (failure !== undefined) throw failure;
    // ```
    if let Some(error) = failure {
        // What: `return Err(error)` hands the refusal to the command boundary.
        // Why:  the boundary prints it and returns status one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        return Err(error);
    }
    // What: `commit_lines` reads and formats the checkout commit line.
    // Why:  a log says which checkout and commit the checks ran on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commitLines = await commitLinesOf({ worktree });
    // ```
    let commit_lines: Vec<String> =
        commit_lines_of_for_verification_checks(settings.worktree.as_str())?;
    // What: `for` prints the commit lines before any check result.
    // Why:  the captured output starts with the checkout line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of commitLines) printLine(line);
    // ```
    for line in &commit_lines {
        // What: `print(line.as_str())` writes one product line.
        // Why:  the callback owns terminal output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(line);
        // ```
        print(line.as_str());
    }
    // What: `all_passed` starts true and records any check that did not pass.
    // Why:  the run status is zero only when every check passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = checked.every((answered) => answered.result.passed) ? 0 : checkFailedExitCode;
    // ```
    let mut all_passed: bool = true;
    // What: `for` prints every check's result lines in caller order.
    // Why:  output order is the order the caller named the tasks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const answered of checked) for (const line of answered.result.lines) printLine(line);
    // ```
    for (_check, result) in &checked {
        // What: `if !result.passed` records that the run failed.
        // Why:  one failing or refused check makes the whole run exit two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!result.passed) allPassed = false;
        // ```
        if !result.passed {
            // What: `all_passed = false` marks the run failed.
            // Why:  the status below becomes the failed-check exit code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // allPassed = false;
            // ```
            all_passed = false;
        }
        // What: `for line in &result.lines` prints each result line.
        // Why:  every check's status and details appear in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const line of result.lines) printLine(line);
        // ```
        for line in &result.lines {
            // What: `print(line.as_str())` writes one product line.
            // Why:  the callback owns terminal output.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // printLine(line);
            // ```
            print(line.as_str());
        }
    }
    // What: `status` is zero when every check passed and two otherwise.
    // Why:  a failing check is distinct from a refusal's exit one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = allPassed ? 0 : checkFailedExitCode;
    // ```
    let status: i32 = if all_passed {
        0
    } else {
        CHECK_FAILED_EXIT_CODE
    };
    // What: `if let Some(directory)` writes the ended record.
    // Why:  the verdict reader knows the run finished with this status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (resultsDirectory !== undefined) await writeAnswersEnded({ directory: resultsDirectory, status });
    // ```
    if let Some(directory) = results_directory {
        // What: `write_ended_record(directory, status)?` writes the atomic ended record.
        // Why:  a write failure refuses the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeAnswersEnded({ directory, status });
        // ```
        write_ended_record(directory, status)?;
    }
    // What: `return Ok(status)` answers the process status.
    // Why:  the binary forwards it to the process exit code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return status;
    // ```
    return Ok(status);
}
