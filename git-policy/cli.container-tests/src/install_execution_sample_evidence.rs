//! What:
//!  Prints the wrapper's newest commit timing line and the service journal of one sample commit.
//! Why:
//!  An install's evidence must come from the released wrapper's own record and
//!  the bounded journal read of the commit's service work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-install.ts printSampleEvidence
//! ```

/// Import the command request,
/// outcome and runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommand } from './native-gate-run.ts';
/// ```
use crate::install_execution_command::{
    InstallCommandOutcome,
    InstallCommandRequest,
    InstallCommandRunner,
};
/// Import the bounded Git common-directory query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitCommonDirectory } from './native-install-steps.ts';
/// ```
use crate::install_execution_git_query::git_common_directory_with;
/// Import the captured journal deadline and start margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // journalDeadlineMilliseconds, journalStartMarginMilliseconds
/// ```
use crate::install_execution_paths::{
    JOURNAL_DEADLINE_MILLISECONDS,
    JOURNAL_START_MARGIN_MILLISECONDS,
};
/// Import the refusal type for an unreadable timing record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the UTC journal timestamp formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalSince } from './native-install-steps.ts';
/// ```
use crate::installation_journal_since::journal_since;
/// Import the timing file name and the two service identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMIT_TIMING_FILE_NAME, journalIdentifiers } from './native-install-steps.ts';
/// ```
use crate::installation_release_version::{
    COMMIT_TIMING_FILE_NAME,
    JOURNAL_IDENTIFIERS,
};
/// Import the timing record reader and report line builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newestTimingLine, timingReportLine } from './native-install-steps.ts';
/// ```
use crate::installation_steps::{
    newest_timing_line,
    read_or_empty,
    timing_report_line,
};
/// Import the JavaScript-compatible end trim for the journal answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // answer.trimEnd()
/// ```
use monochromatic_javascript_text::trim_javascript_end as javascript_trim_end;
/// Import `Path` for the installer working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // workingDirectory
/// ```
use std::path::Path;
/// Import `Duration` for the journal read bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: journalDeadlineMilliseconds
/// ```
use std::time::Duration;

/// What:
///  `print_sample_evidence_with` reads the newest timing line beside the common Git directory and prints it,
///  then reads and prints the service journal since the sample commit began.
/// Why:
///  The released wrapper's timing record and the service journal are the evidence of a sample commit,
///  and both are read bounded without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function printSampleEvidence({ repository, started }): Promise<void> {
///   const timing = newestTimingLine({ text: await readOrEmpty({ path: join(await gitCommonDirectory({ repository }), commitTimingFileName) }) });
///   printLine(timingReportLine({ timing }));
///   const journal = await runGateCommand({ program: 'journalctl', args: ['--user', `--since=${journalSince({ moment: new Date(started.getTime() - 2_000) })}`, '--no-pager', '--output=short-iso-precise', ...journalIdentifiers.flatMap(name => ['--identifier', name])], deadlineMilliseconds: 60_000 });
///   printLine('== service journal since the sample commit began');
///   printLine(journal.timedOut ? `the journal did not answer within 60000 ms` : `${journal.stdout}${journal.stderr}`.trimEnd());
/// }
/// ```
pub fn print_sample_evidence_with(
    runner: &mut dyn InstallCommandRunner,
    repository: &str,
    started_unix_milliseconds: i64,
    environment: &[(String, String)],
    working_directory: &Path,
    print_line: &mut dyn FnMut(&str),
) -> Result<(), InstallationGateError> {
    // What: `common_directory` is the checkout's absolute common Git directory.
    // Why:
    //  A linked worktree's timing record sits beside the main checkout's common
    //  directory rather than inside the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const common = await gitCommonDirectory({ repository });
    // ```
    let common_directory: String =
        git_common_directory_with(runner, repository, environment, working_directory)?;
    // What: `timing_path` joins the common directory and the timing file name.
    // Why:
    //  The wrapper writes its timing record beside that directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timingPath = join(common, commitTimingFileName);
    // ```
    let timing_path = Path::new(common_directory.as_str()).join(COMMIT_TIMING_FILE_NAME);
    // What: `timing_text` is the timing record's text, empty when absent.
    // Why:
    //  A commit answered without a record is not an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timingText = await readOrEmpty({ path: timingPath });
    // ```
    let timing_text: String = read_or_empty(timing_path.as_path())?;
    // What: `timing` holds the newest nonempty line and the line count.
    // Why:
    //  The report prints both or the empty-record sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timing = newestTimingLine({ text: timingText });
    // ```
    let timing = newest_timing_line(timing_text.as_str());
    // What: `report_line` is the captured timing report line.
    // Why:
    //  The install prints it before the service journal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reportLine = timingReportLine({ timing });
    // ```
    let report_line: String = timing_report_line(&timing);
    // What: `print_line` writes the timing report line.
    // Why:
    //  The timing record is part of the install's product output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // printLine(reportLine);
    // ```
    print_line(report_line.as_str());
    // What:
    //  `since_milliseconds` moves the journal start back by the captured margin
    //  with saturation.
    // Why:
    //  The journal must include the whole service work of the sample commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sinceMilliseconds = started.getTime() - journalStartMarginMilliseconds;
    // ```
    let since_milliseconds: i64 =
        started_unix_milliseconds.saturating_sub(JOURNAL_START_MARGIN_MILLISECONDS);
    // What: `since` is the UTC stamp `journalctl --since` reads.
    // Why:
    //  The captured journal timestamp has second precision and a ` UTC` suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const since = journalSince({ moment: new Date(sinceMilliseconds) });
    // ```
    let since: String = journal_since(since_milliseconds)?;
    // What:
    //  `journal_arguments` owns the fixed journal arguments followed by both
    //  identifier pairs.
    // Why:
    //  The journal query reads this release's service name and the earlier one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const journalArguments = ['--user', `--since=${since}`, '--no-pager', '--output=short-iso-precise', ...journalIdentifiers.flatMap(name => ['--identifier', name])];
    // ```
    let mut journal_arguments: Vec<String> = vec![
        String::from("--user"),
        format!("--since={since}"),
        String::from("--no-pager"),
        String::from("--output=short-iso-precise"),
    ];
    // What: `for` appends the identifier option pair for each service name.
    // Why:
    //  Both the current and earlier service identifiers select the same service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of journalIdentifiers) journalArguments.push('--identifier', name);
    // ```
    for identifier in JOURNAL_IDENTIFIERS {
        // What: `.push` adds the option name then its value.
        // Why:  The journal command takes each identifier as two arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // journalArguments.push('--identifier', identifier);
        // ```
        journal_arguments.push(String::from("--identifier"));
        journal_arguments.push(String::from(identifier));
    }
    // What: `request` owns the journal command with the captured deadline.
    // Why:
    //  The journal read is bounded and receives the run environment without
    //  the Git promptless settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { program: 'journalctl', args: journalArguments, deadlineMilliseconds: 60_000, environment, workingDirectory: process.cwd() };
    // ```
    let request: InstallCommandRequest = InstallCommandRequest {
        program: String::from("journalctl"),
        args: journal_arguments,
        deadline: Duration::from_millis(JOURNAL_DEADLINE_MILLISECONDS),
        environment: environment.to_vec(),
        working_directory: working_directory.to_path_buf(),
    };
    // What: `outcome` is the runner's captured result for the journal read.
    // Why:
    //  The captured command prints a timeout sentence or the journal output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const journal = await runGateCommand(request);
    // ```
    let outcome: InstallCommandOutcome = runner.run(&request);
    // What: `print_line` writes the captured journal heading.
    // Why:  The lines after the heading are the journal's own text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // printLine('== service journal since the sample commit began');
    // ```
    print_line("== service journal since the sample commit began");
    if outcome.timed_out {
        // What: `message` is the captured timeout sentence with the exact bound.
        // Why:
        //  A journal that did not answer says so instead of printing silence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const message = `the journal did not answer within ${journalDeadlineMilliseconds} ms`;
        // ```
        let message: String =
            format!("the journal did not answer within {JOURNAL_DEADLINE_MILLISECONDS} ms");
        // What: `print_line` writes the timeout sentence.
        // Why:  The install reports the missing journal read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(message);
        // ```
        print_line(message.as_str());
    } else {
        // What: `combined` owns standard output then standard error.
        // Why:
        //  The captured report prints both streams together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const combined = `${journal.stdout}${journal.stderr}`;
        // ```
        let combined: String = format!("{}{}", outcome.stdout, outcome.stderr);
        // What: `trimmed` borrows the combined text without trailing whitespace.
        // Why:
        //  The captured report ends with `.trimEnd()`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = combined.trimEnd();
        // ```
        let trimmed: &str = javascript_trim_end(combined.as_str());
        // What: `print_line` writes the trimmed journal answer.
        // Why:  The journal text is part of the install's product output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(trimmed);
        // ```
        print_line(trimmed);
    }
    // What: `Ok(())` reports the evidence fully printed.
    // Why:  The install flow continues to its final sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
