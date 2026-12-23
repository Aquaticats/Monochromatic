//! What:
//!  The pure builders and messages of a mutation campaign:
//!  the container command,
//!  test selection,
//!  baseline skip,
//!  Containerfile text,
//!  exit records and failure messages.
//! Why:
//!  These values identify the campaign and its records,
//!  so their exact argument order,
//!  JSON bytes and sentences are captured before the port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as campaignFiles from './campaign-files.ts';
//! ```

/// Import the typed error for an empty filterset or missing baseline run.
use crate::campaign_files_errors::{
    CampaignFilesError,
    CampaignFilesToolingError,
};
/// Import the exit status that marks a timed-out run.
use crate::campaign_record_constants::TIMEOUT_EXIT_STATUS;
/// Import the ordered JSON object and value builders.
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the compact JSON writer used by Containerfile CMD.
use crate::campaign_record_json_write::stringify_compact;
/// Import timeout flag names and the timeout exit status.
use crate::mutation_arguments_constants::{
    BUILD_TIMEOUT_FLAG,
    TIMEOUT_FLAG,
};
/// Reuse the existing timeout defaults and bounds.
pub use crate::mutation_arguments_constants::{
    DEFAULT_BUILD_TIMEOUT_SECONDS,
    MAXIMUM_BUILD_TIMEOUT_SECONDS,
};
/// Import the repository-wide excluded mutant argument builder.
use crate::rust_module_excluded_mutants::exclusion_arguments;

/// What:
///  `CONTENT_ADDRESSED_ID_LENGTH` is the number of hexadecimal digits in a full Podman image id.
/// Why:
///  Only one full content-addressed id binds the campaign to an exact image snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contentAddressedIdLength = 64;
/// ```
const CONTENT_ADDRESSED_ID_LENGTH: usize = 64;

/// What:
///  `FILTERSET_OPTION` is the one cargo-test-arg option carrying a nextest filterset.
/// Why:
///  The expression stays one argument whatever characters it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filtersetOption = '--cargo-test-arg=--filterset=';
/// ```
const FILTERSET_OPTION: &str = "--cargo-test-arg=--filterset=";

/// What:
///  `NO_TESTS_OPTION` lets nextest succeed when a filterset selects no test.
/// Why:
///  The baseline and every mutant still reach pass two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noTestsOption = '--cargo-test-arg=--no-tests=pass';
/// ```
const NO_TESTS_OPTION: &str = "--cargo-test-arg=--no-tests=pass";

/// What:
///  `CONTAINERFILE_COMMENT` opens every campaign Containerfile.
/// Why:
///  The captured Containerfile bytes begin with this exact comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerfileComment = '# The tested image ID binds this campaign to an exact source snapshot.';
/// ```
const CONTAINERFILE_COMMENT: &str =
    "# The tested image ID binds this campaign to an exact source snapshot.";

/// What:
///  `CampaignCommandInput` carries every value that builds one campaign container command.
/// Why:
///  The argument order binds the campaign key and Containerfile,
///  so callers pass typed fields instead of positional strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { outputDirectory: string; timeoutSeconds: number; buildTimeoutSeconds: number;
///   additionalExclusions: readonly string[]; tail: readonly string[]; useProjectConfig?: boolean }
/// ```
#[derive(Debug, Clone)]
pub struct CampaignCommandInput<'a> {
    /// Report directory inside the container.
    pub output_directory: &'a str,
    /// Per-mutant test limit in seconds.
    pub timeout_seconds: u64,
    /// Per-mutant build limit in seconds.
    pub build_timeout_seconds: u64,
    /// Product-specific exclusion patterns after the repository-wide kinds.
    pub additional_exclusions: &'a [String],
    /// Product options placed after the exclusions.
    pub tail: &'a [String],
    /// Whether the crate's own cargo-mutants config applies and leaves out `--no-config`.
    pub use_project_config: bool,
}

/// What:
///  `is_content_addressed_id(text)` accepts exactly one full lowercase hexadecimal Podman id.
/// Why:
///  A short,
///  uppercase or non-hexadecimal id must not bind a campaign to an inexact snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.length === 64 && [...text].every((c) => '0123456789abcdef'.includes(c));
/// ```
pub fn is_content_addressed_id(text: &str) -> bool {
    if text.len() != CONTENT_ADDRESSED_ID_LENGTH {
        // What: Reject a text of another byte length.
        // Why:  A full id has exactly sixty-four digits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (text.length !== 64) return false;
        // ```
        return false;
    }
    // What: Check every byte is a lowercase hexadecimal digit.
    // Why:  Uppercase and non-hex characters do not name a Podman id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) if (!'0123456789abcdef'.includes(character)) return false;
    // ```
    let all_lower_hex: bool = text
        .bytes()
        .all(|byte| return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    return all_lower_hex;
}

/// What:
///  `campaign_command(input)` builds the cargo-mutants arguments a campaign container runs.
/// Why:
///  The fixed options,
///  nextest tool,
///  offline locked Cargo,
///  exclusions and product tail appear in the pinned order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// campaignCommand({ outputDirectory, timeoutSeconds, buildTimeoutSeconds, additionalExclusions, tail, useProjectConfig });
/// ```
pub fn campaign_command(input: &CampaignCommandInput<'_>) -> Vec<String> {
    // What: Create the ordered argument list.
    // Why:  The caller and manifest record every argument in this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = [];
    // ```
    let mut arguments: Vec<String> = Vec::new();
    // What: Append the fixed cargo-mutants options first.
    // Why:  The pinned scripts placed these before any product option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push('cargo', 'mutants', '--in-place', '--baseline', 'run', '--iterate');
    // ```
    for word in [
        "cargo",
        "mutants",
        "--in-place",
        "--baseline",
        "run",
        "--iterate",
    ] {
        arguments.push(String::from(word));
    }
    // What: Append the build and test timeout flags with their decimal values.
    // Why:  The command records the exact limits the campaign requested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push('--build-timeout', String(buildTimeoutSeconds), '--timeout', String(timeoutSeconds));
    // ```
    arguments.push(String::from(BUILD_TIMEOUT_FLAG));
    arguments.push(input.build_timeout_seconds.to_string());
    arguments.push(String::from(TIMEOUT_FLAG));
    arguments.push(input.timeout_seconds.to_string());
    if !input.use_project_config {
        // What: Leave out the project config unless the caller opted in.
        // Why:  Other products pass every option on the command line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ...(useProjectConfig ? [] : ['--no-config']);
        // ```
        arguments.push(String::from("--no-config"));
    }
    // What: Append the shuffle,
    //  tool,
    //  output and offline locked flags.
    // Why:  They identify the report directory and the reproducible test tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push('--no-shuffle', '--test-tool', 'nextest', '--output', outputDirectory,
    //   '--cargo-arg=--offline', '--cargo-arg=--locked');
    // ```
    for word in [
        "--no-shuffle",
        "--test-tool",
        "nextest",
        "--output",
        input.output_directory,
        "--cargo-arg=--offline",
        "--cargo-arg=--locked",
    ] {
        arguments.push(String::from(word));
    }
    // What: Append repository-wide and product exclusions.
    // Why:  Product exclusions follow the repository-wide kinds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push(...exclusionArguments(additionalExclusions));
    // ```
    arguments.extend(exclusion_arguments(input.additional_exclusions));
    // What: Append the product tail last.
    // Why:  Product scopes and filters follow every shared option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push(...tail);
    // ```
    for word in input.tail {
        arguments.push(word.clone());
    }
    return arguments;
}

/// What:
///  `select_tests_arguments(command, filterset)` adds one filterset and `--no-tests=pass` before `--`.
/// Why:
///  A campaign can restrict which nextest tests run while the expression stays one argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// selectTestsArguments({ command, filterset });
/// ```
pub fn select_tests_arguments(
    command: &[String],
    filterset: &str,
) -> Result<Vec<String>, CampaignFilesError> {
    if filterset.trim().is_empty() {
        // What: Refuse an empty or whitespace-only filterset.
        // Why:  An empty selection has no meaning to nextest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (filterset.trim() === '') throw new CargoMutantsToolingError(...);
        // ```
        return Err(CampaignFilesToolingError::EmptyFilterset.into());
    }
    // What: Find the first bare `--` argument position.
    // Why:  Options meant for nextest go before arguments forwarded to test binaries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dashesAt = command.includes('--') ? command.indexOf('--') : command.length;
    // ```
    let dashes_at: usize = command
        .iter()
        .position(|argument| return argument == "--")
        .unwrap_or(command.len());
    // What: Build the result with the original prefix,
    //  the two options,
    //  and the original suffix.
    // Why:  The input command is not changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...command.slice(0, dashesAt), `${filtersetOption}${filterset}`, noTestsOption, ...command.slice(dashesAt)];
    // ```
    let mut result: Vec<String> = Vec::new();
    for argument in &command[..dashes_at] {
        result.push(argument.clone());
    }
    result.push(format!("{FILTERSET_OPTION}{filterset}"));
    result.push(String::from(NO_TESTS_OPTION));
    for argument in &command[dashes_at..] {
        result.push(argument.clone());
    }
    return Ok(result);
}

/// What:
///  `skip_baseline_arguments(command)` replaces `--baseline run` by `--baseline skip`.
/// Why:
///  Only a command that runs the baseline can have that decision changed into a skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// skipBaselineArguments(command);
/// ```
pub fn skip_baseline_arguments(command: &[String]) -> Result<Vec<String>, CampaignFilesError> {
    // What: Find the baseline flag position.
    // Why:  The strategy word directly follows the first flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flagAt = command.indexOf('--baseline');
    // ```
    let flag_at: Option<usize> = command
        .iter()
        .position(|argument| return argument == "--baseline");
    // What: Require a `run` word immediately after the flag.
    // Why:  A skip must replace a decision the command made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (flagAt === -1 || command[flagAt + 1] !== 'run') throw new CargoMutantsToolingError(...);
    // ```
    let Some(index) = flag_at else {
        return Err(CampaignFilesToolingError::NoBaselineRun.into());
    };
    if command.get(index + 1).map(String::as_str) != Some("run") {
        return Err(CampaignFilesToolingError::NoBaselineRun.into());
    }
    // What: Clone every argument and replace only the strategy word.
    // Why:  Every other argument stays in place and the input is unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.map((argument, at) => at === flagAt + 1 ? 'skip' : argument);
    // ```
    let mut result: Vec<String> = Vec::with_capacity(command.len());
    for (position, argument) in command.iter().enumerate() {
        if position == index + 1 {
            result.push(String::from("skip"));
        } else {
            result.push(argument.clone());
        }
    }
    return Ok(result);
}

/// What:
///  `campaign_containerfile(base_image, command)` builds the layering Containerfile text.
/// Why:
///  The tested image id binds the campaign and the command is the image's default command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// campaignContainerfile({ baseImage, command });
/// ```
pub fn campaign_containerfile(
    base_image: &str,
    command: &[String],
) -> String {
    // What: Render the command array as compact JSON.
    // Why:
    //  The Containerfile CMD carries one JSON array with the exact argument spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const encoded = JSON.stringify(command);
    // ```
    let encoded: String = stringify_compact(&JsValue::strings(command));
    // What: Join the fixed Containerfile lines and one final newline.
    // Why:  The captured file ends with a newline after the CMD line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [comment, `FROM ${baseImage}`, ..., `CMD ${encoded}`, ''].join('\n');
    // ```
    return format!(
        "{CONTAINERFILE_COMMENT}\nFROM {base_image}\nCOPY cargo-mutants /usr/local/cargo/bin/cargo-mutants\nRUN [\"cargo\", \"mutants\", \"--version\"]\nENV CARGO_NET_OFFLINE=true\nCMD {encoded}\n"
    );
}

/// What:
///  `ExitRecordInput` carries the fields of one `exit.json` record.
/// Why:
///  Optional fields are omitted when absent while status and signal always serialize as null or a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: unknown; signal: unknown; reportCopied: boolean; reportCopyError?: string;
///   attempt?: number; skippedMutants?: number; passes?: unknown }
/// ```
#[derive(Debug, Clone)]
pub struct ExitRecordInput<'a> {
    /// Container exit status when the process API reported one.
    pub status: Option<&'a JsValue>,
    /// Signal that ended the process when one did.
    pub signal: Option<&'a JsValue>,
    /// Whether the report was copied out of the container.
    pub report_copied: bool,
    /// Report copy error text when the report was not composed.
    pub report_copy_error: Option<&'a str>,
    /// Attempt number counted from one.
    pub attempt: Option<u64>,
    /// Mutants earlier attempts scored that this attempt left out.
    pub skipped_mutants: Option<u64>,
    /// Per-pass endings of a two-pass campaign.
    pub passes: Option<&'a JsValue>,
}

/// What:
///  `exit_record(input)` builds the ordered exit record with the TypeScript field order and omissions.
/// Why:
///  Evidence files compare byte for byte after evidence JSON rendering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// exitRecord({ status, signal, reportCopied, reportCopyError, attempt, skippedMutants, passes });
/// ```
pub fn exit_record(input: &ExitRecordInput<'_>) -> JsObject {
    // What: Create an empty ordered object for the fixed first fields.
    // Why:  JSON field order follows insertion and the evidence writer preserves it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = {};
    // ```
    let mut record = JsObject::new();
    // What: Store status or JSON null.
    // Why:  Absent and null status both write null through `?? null`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.status = status ?? null;
    // ```
    let status_value: JsValue = match input.status {
        Some(value) => value.clone(),
        None => JsValue::Null,
    };
    record.set(String::from("status"), status_value);
    // What: Store signal or JSON null.
    // Why:  Absent and null signal both write null through `?? null`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.signal = signal ?? null;
    // ```
    let signal_value: JsValue = match input.signal {
        Some(value) => value.clone(),
        None => JsValue::Null,
    };
    record.set(String::from("signal"), signal_value);
    // What: Store the required reportCopied boolean.
    // Why:  Every exit record says whether the report was copied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.reportCopied = reportCopied;
    // ```
    record.set(
        String::from("reportCopied"),
        JsValue::Bool(input.report_copied),
    );
    if let Some(message) = input.report_copy_error {
        // What: Add reportCopyError only when present.
        // Why:  A missing error text is left out of the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ...(reportCopyError === undefined ? {} : { reportCopyError });
        // ```
        record.set(String::from("reportCopyError"), JsValue::string(message));
    }
    if let Some(attempt) = input.attempt {
        // What: Add attempt only when present.
        // Why:  Older records carry no attempt field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ...(attempt === undefined ? {} : { attempt });
        // ```
        record.set(
            String::from("attempt"),
            JsValue::number_from_integer(attempt as i64),
        );
    }
    if let Some(skipped) = input.skipped_mutants {
        // What: Add skippedMutants only when present.
        // Why:  The field appears when the caller supplies its count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ...(skippedMutants === undefined ? {} : { skippedMutants });
        // ```
        record.set(
            String::from("skippedMutants"),
            JsValue::number_from_integer(skipped as i64),
        );
    }
    if let Some(passes) = input.passes {
        // What: Add passes only when present.
        // Why:  A one-pass campaign writes no passes field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ...(passes === undefined ? {} : { passes });
        // ```
        record.set(String::from("passes"), passes.clone());
    }
    return record;
}

/// What:
///  `campaign_failure_message(status, report_copied, evidence)` builds the nonzero-exit diagnostic.
/// Why:
///  A timeout status names both limits that can cause it and where the evidence lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// campaignFailureMessage({ status, reportCopied, evidence });
/// ```
pub fn campaign_failure_message(
    status: i32,
    report_copied: bool,
    evidence: &str,
) -> String {
    // What: Choose the report wording from whether it was copied.
    // Why:
    //  The message says where to look and whether a report exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = reportCopied ? 'copied' : 'not generated or not copied';
    // ```
    let report: &str = if report_copied {
        "copied"
    } else {
        "not generated or not copied"
    };
    if status == TIMEOUT_EXIT_STATUS {
        // What: Name both timeout limits when the status is the timeout status.
        // Why:  Cargo-mutants reports build and test timeouts with the same status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `Mutation campaign exited ${status} (a mutant timed out ... --build-timeout or --timeout ...); report ${report}; inspect ${evidence}.`;
        // ```
        return format!(
            "Mutation campaign exited {status} (a mutant timed out in its build or in its tests; the TIMEOUT lines name the phase, and {BUILD_TIMEOUT_FLAG} or {TIMEOUT_FLAG} raises the limit); report {report}; inspect {evidence}."
        );
    }
    // What: Otherwise name only the exit status.
    // Why:  Another failure is not described as a timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Mutation campaign exited ${status}; report ${report}; inspect ${evidence}.`;
    // ```
    return format!("Mutation campaign exited {status}; report {report}; inspect {evidence}.");
}
