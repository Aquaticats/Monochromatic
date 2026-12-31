//! What:
//!  Round two of the crate split's linter reading.
//! Why:
//!  Round two reads the repository linter's `rust/max-lines` findings over the
//!  program crate's sources and every standing lifted package's crate folder.
//!  The linter's own exit status,
//!  processing failures and unreadable lines decide whether the count is known.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-linter-reading.ts
//! // roundTwo({ root, lintProgram, sources })
//! ```

/// Import the command outcome and request records.
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
};
/// Import the JavaScript UTF-16 slice helper for the refusal bound.
use crate::module_index_text_units::js_slice;
/// Import the shared reading context,
/// source record,
/// folder existence check and reading shapes.
use crate::split_placement_inputs::{
    CrateSources,
    LINT_CONFIGURATION,
    ReadReading,
    ReadingContext,
    RoundReading,
    exists,
};
/// Import the round error wrapping folder and command refusals.
use crate::split_scan_and_linter_rounds_error::SplitScanAndLinterRoundsError;
/// Import the linter finding record and parser.
use crate::split_scan_and_linter_rounds_linter_findings::{
    LinterFinding,
    findings_in,
};
/// Import the folders handed to the linter reader.
use crate::split_scan_and_linter_rounds_linter_folders::folders_handed_to_the_linter;
/// Import the linter runner seam and its shared supervisor default.
use crate::split_scan_and_linter_rounds_linter_runner::{
    LinterRunner,
    SharedLinterRunner,
};
/// Import the relative path naming and first-few helpers.
use crate::split_syntax_in_code_lines::{
    first_few,
    name_in_tree,
};
/// Import the ECMAScript trimming rule for the first stderr line.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import borrowed and owned paths for the configuration and handed folders.
use std::path::{
    Path,
    PathBuf,
};
/// Import the command deadline duration type.
use std::time::Duration;

/// What:
///  The linter program round two runs when the context names none.
/// Why:
///  The repository installs the linter under this name,
///  and the captured TypeScript default is the same word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lintProgram = 'monochromatic-lint';
/// ```
pub const DEFAULT_LINT_PROGRAM: &str = "monochromatic-lint";
/// What:
///  The linter rule round two counts.
/// Why:
///  The finding code and the processing failure message both name this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_LINES_RULE = 'rust/max-lines';
/// ```
pub const MAX_LINES_RULE: &str = "rust/max-lines";
/// What:
///  The linter finding code that says a rule could not run at all.
/// Why:
///  A linter that exited 2 answers only when this finding appears on its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROCESSING_FAILURE = 'core/processing-failure';
/// ```
const PROCESSING_FAILURE: &str = "core/processing-failure";
/// What:
///  Minutes the linter may read this package before its deadline ends it.
/// Why:
///  The whole-package read of 2026-12-07 took about two minutes by hand on this workstation;
///  this bound stops a hung read without waiting for one a person would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINTER_DEADLINE_MINUTES = 30;
/// ```
const LINTER_DEADLINE_MINUTES: u64 = 30;
/// What:
///  Milliseconds in one minute.
/// Why:
///  The shared command runner takes a `Duration` rather than minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_MINUTE = 60_000;
/// ```
const MILLISECONDS_PER_MINUTE: u64 = 60_000;
/// What:
///  How many UTF-16 code units of the linter's standard error a refusal prints.
/// Why:
///  The captured refusal prints the first line bounded to this many units,
///  which is enough to name the file it could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSAL_BYTES = 160;
/// ```
const REFUSAL_BYTES: isize = 160;

/// What:
///  The linter program name or path this context asks for.
/// Why:
///  The context's optional program overrides the repository linter name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lintProgram = 'monochromatic-lint'
/// ```
fn requested_program(context: &ReadingContext) -> String {
    match context.lint_program.as_deref() {
        Some(found) => return found.to_owned(),
        None => return DEFAULT_LINT_PROGRAM.to_owned(),
    }
}

/// What:
///  The complete linter argument array,
///  with the configuration first when it stands.
/// Why:
///  The linter receives every folder as its own argument,
///  with no shell interpretation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...configured ? ['--config', configuration] : [], ...handed.folders]
/// ```
fn arguments_of(
    configuration: &Path,
    configured: bool,
    folders: &[PathBuf],
) -> Vec<String> {
    // The arguments built so far.
    let mut args: Vec<String> = Vec::new();
    if configured {
        args.push("--config".to_owned());
        args.push(configuration.to_string_lossy().into_owned());
    }
    for folder in folders {
        args.push(folder.to_string_lossy().into_owned());
    }
    return args;
}

/// What:
///  The status word round two prints for one command outcome.
/// Why:
///  The TypeScript interpolates an absent status as `undefined`,
///  which differs from the shared command error's `none` spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(status)
/// ```
fn status_word(outcome: &CommandOutcome) -> String {
    match outcome.status {
        Some(code) => return code.to_string(),
        None => return String::from("undefined"),
    }
}

/// What:
///  The first line of the linter's standard error after trimming both ends.
/// Why:
///  A refusal prints only that line,
///  and an empty stream answers an empty line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcome.stderr.trim().split('\n').at(0) ?? ''
/// ```
fn first_stderr_line(stderr: &str) -> String {
    // What: `trimmed` is the stderr text without surrounding ECMAScript whitespace.
    // Why:  The captured refusal trims before splitting the first line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = outcome.stderr.trim();
    // ```
    let trimmed: &str = trim_javascript_whitespace(stderr);
    match trimmed.split('\n').next() {
        Some(found) => return found.to_owned(),
        None => return String::new(),
    }
}

/// What:
///  What a linter that answered nothing wrote on standard error,
///  or the sentence saying it wrote nothing.
/// Why:
///  The captured refusal keeps the first line bounded to its byte constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refusedText === '' ? 'it wrote nothing on standard error' : refusedText.slice(0, REFUSAL_BYTES)
/// ```
fn stderr_refusal(stderr: &str) -> String {
    let line: String = first_stderr_line(stderr);
    if line.is_empty() {
        return String::from("it wrote nothing on standard error");
    }
    return js_slice(line.as_str(), 0, REFUSAL_BYTES);
}

/// What:
///  The tool failure round two keeps apart from a tree finding.
/// Why:
///  The captured order names a signalled linter,
///  an unanswered linter,
///  an unreadable output line,
///  a failed max-lines rule and an empty source walk in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolFailure = ...;
/// ```
fn tool_failure_of(
    outcome: &CommandOutcome,
    lint_program: &str,
    answered: bool,
    refused_sentence: &str,
    this_rule_failed: bool,
    read_sources: usize,
) -> Option<String> {
    if outcome.status.is_none() && outcome.signal.is_some() {
        // What: `signal` is the signal name, or empty when absent.
        // Why:  The absent case is unreachable under the guard above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const signal = outcome.signal ?? '';
        // ```
        let signal: &str = outcome.signal.as_deref().unwrap_or_default();
        return Some(format!("{lint_program} was ended by {signal}"));
    }
    if !answered {
        let detail: String = stderr_refusal(outcome.stderr.as_str());
        return Some(format!(
            "{lint_program} ended with status {} and no processing failure on its output, so it answered nothing: {detail}",
            status_word(outcome)
        ));
    }
    if !refused_sentence.is_empty() {
        return Some(format!(
            "{lint_program} wrote a line that is not a finding: {refused_sentence}"
        ));
    }
    if this_rule_failed {
        return Some(format!(
            "{lint_program} could not run {MAX_LINES_RULE}, so the count is unknown"
        ));
    }
    if read_sources == 0 {
        return Some(String::from(
            "no Rust source stands under the crate or a lifted package, so nothing was read",
        ));
    }
    return None;
}

/// What:
///  The reason sentence round two prints.
/// Why:
///  A tool failure never claims the tree has no file over the budget;
///  an answered run prints its finding count or its over-budget files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = toolFailure === '' ? overBudget.length === 0 ? ... : ... : ...;
/// ```
fn reason_of(
    lint_program: &str,
    tool_failure: &Option<String>,
    outcome: &CommandOutcome,
    over_budget: &[&LinterFinding],
    processing_failures: &[&LinterFinding],
    findings_count: usize,
    read_folders: &str,
) -> String {
    if tool_failure.is_some() {
        return format!(
            "{lint_program} could not answer this reading, so no count of the files over the code-line budget is known in {read_folders}"
        );
    }
    if over_budget.is_empty() {
        let finding_word: &str = if findings_count == 1 {
            "finding"
        } else {
            "findings"
        };
        return format!(
            "{lint_program} reports no file over the budget in {read_folders}, and it exited {} with {findings_count} {finding_word} of every rule",
            status_word(outcome)
        );
    }
    let filenames: Vec<String> = over_budget
        .iter()
        .map(|finding| return finding.filename.clone())
        .collect();
    let failure_word: &str = if processing_failures.len() == 1 {
        "processing failure"
    } else {
        "processing failures"
    };
    return format!(
        "{} files are over the code-line budget, and the linter exited {} with {} {failure_word}: {}",
        over_budget.len(),
        status_word(outcome),
        processing_failures.len(),
        first_few(filenames.as_slice())
    );
}

/// What:
///  Round two with an injected linter runner.
/// Why:
///  The same reading serves the shared supervisor runner and a fixture answer
///  that records the requested program,
///  arguments and deadline without starting a stand-in program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function roundTwo({ root, lintProgram, sources }): Promise<RoundReading>
/// ```
pub fn round_two_with_runner(
    context: &ReadingContext,
    sources: &CrateSources,
    runner: &dyn LinterRunner,
) -> Result<RoundReading, SplitScanAndLinterRoundsError> {
    // The linter configuration path inside this repository root.
    let configuration: PathBuf = context.root.join(LINT_CONFIGURATION);
    let configured: bool = exists(configuration.as_path());
    // The folders handed to the linter and the lifted source count.
    let handed = folders_handed_to_the_linter(context)?;
    // Every Rust source the linter walked.
    let read_sources: usize = sources.sources.len() + handed.lifted_sources;
    // The folders as a reader opens them from the repository root.
    let read_folders: String = handed
        .folders
        .iter()
        .map(|folder| return name_in_tree(context.root.as_path(), folder.as_path()))
        .collect::<Vec<String>>()
        .join(", ");
    // The program name or path this round starts.
    let lint_program: String = requested_program(context);
    // The complete argument array passed without a shell.
    let args: Vec<String> = arguments_of(
        configuration.as_path(),
        configured,
        handed.folders.as_slice(),
    );
    // What: `request` is the complete linter command and its bound.
    // Why:  The runner receives the exact request a person can inspect in tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { command: lintProgram, args, capture: true, allowFailure: true, deadlineMilliseconds: ... };
    // ```
    let request = CommandRequest {
        program: lint_program.as_str(),
        args: args.as_slice(),
        capture: true,
        allow_failure: true,
        environment: None,
        deadline: Some(Duration::from_millis(
            LINTER_DEADLINE_MINUTES * MILLISECONDS_PER_MINUTE,
        )),
    };
    // What: `outcome` is the linter's captured status and streams.
    // Why:  A start or deadline refusal propagates rather than becoming a tree reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runCommand(request);
    // ```
    let outcome: CommandOutcome = match runner.run(&request) {
        Ok(found) => found,
        Err(error) => return Err(SplitScanAndLinterRoundsError::from(error)),
    };
    // The findings parsed from standard output and its first refusal.
    let parsed_output = findings_in(outcome.stdout.as_str());
    // The findings of the max-lines rule round two counts.
    let over_budget: Vec<&LinterFinding> = parsed_output
        .findings
        .iter()
        .filter(|finding| return finding.code == MAX_LINES_RULE)
        .collect();
    // Whether a processing failure names the max-lines rule.
    let this_rule_failed: bool = parsed_output.findings.iter().any(|finding| {
        return finding.code == PROCESSING_FAILURE && finding.message.contains(MAX_LINES_RULE);
    });
    // Every processing failure the linter wrote.
    let processing_failures: Vec<&LinterFinding> = parsed_output
        .findings
        .iter()
        .filter(|finding| return finding.code == PROCESSING_FAILURE)
        .collect();
    // Whether the linter answered: status 0 or 1,
    // or status 2 with a processing failure.
    let answered: bool = outcome.status == Some(0)
        || outcome.status == Some(1)
        || (outcome.status == Some(2) && !processing_failures.is_empty());
    // What went wrong with the tool itself, absent when it answered cleanly.
    let tool_failure: Option<String> = tool_failure_of(
        &outcome,
        lint_program.as_str(),
        answered,
        parsed_output.refused.as_str(),
        this_rule_failed,
        read_sources,
    );
    let reason: String = reason_of(
        lint_program.as_str(),
        &tool_failure,
        &outcome,
        over_budget.as_slice(),
        processing_failures.as_slice(),
        parsed_output.findings.len(),
        read_folders.as_str(),
    );
    return Ok(RoundReading {
        number: 2,
        round: "split-oversized-files".to_owned(),
        done: tool_failure.is_none() && over_budget.is_empty(),
        read: ReadReading {
            count: read_sources,
            noun: "source files".to_owned(),
        },
        reason,
        tool_failure,
    });
}

/// What:
///  Round two using the shared supervisor as its linter runner.
/// Why:
///  This is the production entry point the command calls for round two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function roundTwo({ root, lintProgram, sources }): Promise<RoundReading>
/// ```
pub fn round_two(
    context: &ReadingContext,
    sources: &CrateSources,
) -> Result<RoundReading, SplitScanAndLinterRoundsError> {
    return round_two_with_runner(context, sources, &SharedLinterRunner);
}
