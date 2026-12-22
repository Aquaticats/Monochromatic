//! What:
//!  The recording linter runner and request/response replay for round two.
//! Why:
//!  The corpus captures the linter's argv,
//!  status and streams;
//!  replaying them through the public `LinterRunner` seam checks both halves
//!  of round two without starting Node or a shell stand-in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const runner = { run(request) { seen.push(request); return response; } };
//! ```

/// Import the command refusal and records for the injected runner.
use git_policy_cli_container_tests::base_image_command_error::BaseImageCommandError;
use git_policy_cli_container_tests::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
};
/// Import the shared crate source reader.
use git_policy_cli_container_tests::split_placement_inputs::read_crate_sources;
/// Import the split scan and linter public contracts.
use git_policy_cli_container_tests::split_scan_and_linter_rounds::{
    CrateSources,
    DEFAULT_LINT_PROGRAM,
    LinterRunner,
    ReadingContext,
    SplitScanAndLinterRoundsError,
    round_two,
    round_two_with_runner,
};
/// Import JSON values for case records.
use serde_json::Value;
/// Import the cell that records what the injected runner received.
use std::cell::RefCell;
/// Import path types for roots.
use std::path::Path;
/// Import the linter deadline duration type.
use std::time::Duration;

use super::outcome::{
    failure_outcome,
    replace_root,
    success_outcome,
    with_root,
};

// The linter deadline the captured round passes to runCommand.
const LINTER_DEADLINE: Duration = Duration::from_secs(30 * 60);

/// What:
///  What one injected linter runner received.
/// Why:
///  The tests check the program,
///  argument array,
///  capture flags and deadline against the captured TypeScript call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeenRequest = { program: string; args: string[]; capture: boolean; allowFailure: boolean; hasEnvironment: boolean; deadline?: number };
/// ```
pub struct SeenRequest {
    program: String,
    args: Vec<String>,
    capture: bool,
    allow_failure: bool,
    has_environment: bool,
    deadline: Option<Duration>,
}

/// What:
///  A linter runner that answers one captured reply and records the request.
/// Why:
///  The runner records the requested command without starting it,
///  and a second call would fail `take_seen`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordedRunner { response; seen; }
/// ```
pub struct RecordedRunner {
    response: CommandOutcome,
    seen: RefCell<Option<SeenRequest>>,
}

impl RecordedRunner {
    /// What:
    ///  Build a runner that answers one captured outcome.
    /// Why:
    ///  The corpus supplies the status and streams the linter wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function recordedRunner(response) { return { response, seen: undefined }; }
    /// ```
    pub fn new(response: CommandOutcome) -> RecordedRunner {
        return RecordedRunner {
            response,
            seen: RefCell::new(None),
        };
    }

    /// What:
    ///  Take the request the round made.
    /// Why:
    ///  A runner called more than once would hide a duplicate invocation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const seen = runner.seen;
    /// if (seen === undefined) throw new Error('runner was not called');
    /// ```
    pub fn take_seen(&self) -> SeenRequest {
        match self.seen.borrow_mut().take() {
            Some(found) => return found,
            None => panic!("the round called its linter runner once"),
        }
    }
}

/// What:
///  The parts of a recorded request the tests compare.
/// Why:
///  Naming the fields in one public record keeps the assertions in the case
///  tests readable beside the JSON expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeenRequest = { program: string; args: string[]; capture: boolean; allowFailure: boolean; hasEnvironment: boolean; deadline?: number };
/// ```
impl SeenRequest {
    /// What:
    ///  The requested program name or path.
    /// Why:
    ///  The captured argv and program choice are part of round two's contract.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen.program
    /// ```
    pub fn program(&self) -> &str {
        return self.program.as_str();
    }

    /// What:
    ///  The complete argument array passed without a shell.
    /// Why:
    ///  The corpus records the exact linter arguments.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen.args
    /// ```
    pub fn args(&self) -> &[String] {
        return self.args.as_slice();
    }

    /// What:
    ///  Whether both output streams were requested.
    /// Why:
    ///  Round two needs captured standard output and standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen.capture
    /// ```
    pub fn capture(&self) -> bool {
        return self.capture;
    }

    /// What:
    ///  Whether a nonzero exit is evidence rather than a refusal.
    /// Why:
    ///  Round two reads status 1 and 2 itself instead of throwing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen.allowFailure
    /// ```
    pub fn allow_failure(&self) -> bool {
        return self.allow_failure;
    }

    /// What:
    ///  Whether an explicit environment was supplied.
    /// Why:
    ///  The captured TypeScript runner inherits the caller environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen.env === undefined
    /// ```
    pub fn has_environment(&self) -> bool {
        return self.has_environment;
    }

    /// What:
    ///  The requested deadline,
    ///  absent when the runner was given no bound.
    /// Why:
    ///  Round two passes its measured thirty-minute linter bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen.deadlineMilliseconds
    /// ```
    pub fn deadline(&self) -> Option<Duration> {
        return self.deadline;
    }
}

/// What:
///  Record the complete request and answer the captured outcome.
/// Why:
///  The production supervisor is replaced only for corpus replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// seen = request;
/// return response;
/// ```
impl LinterRunner for RecordedRunner {
    /// What:
    ///  Store the request fields and return the captured outcome.
    /// Why:
    ///  The case test checks the recorded request after the round returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen = request; return response;
    /// ```
    fn run(
        &self,
        request: &CommandRequest<'_>
    ) -> Result<CommandOutcome, BaseImageCommandError> {
        // What: `seen` is the copy of the request fields the test asserts on.
        // Why:  The request borrows strings that may not outlive this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seen = { ...request };
        // ```
        let seen: SeenRequest = SeenRequest {
            program: request.program.to_owned(),
            args: request.args.to_vec(),
            capture: request.capture,
            allow_failure: request.allow_failure,
            has_environment: request.environment.is_some(),
            deadline: request.deadline,
        };
        let _previous = self.seen.replace(Some(seen));
        return Ok(self.response.clone());
    }
}

// Build the reading context a case names for its linter program kind.
pub(super) fn context_for(
    root: &Path,
    kind: &str,
) -> ReadingContext {
    match kind {
        "default" => return ReadingContext::new(root.to_path_buf()),
        "stand-in-linter" => {
            return ReadingContext::new(root.to_path_buf())
                .with_lint_program(root.join("stand-in-linter").to_string_lossy().into_owned());
        }
        "missing-linter" => {
            return ReadingContext::new(root.to_path_buf())
                .with_lint_program(root.join("missing-linter").to_string_lossy().into_owned());
        }
        other => panic!("unknown linterProgram {other}"),
    }
}

// Build one captured linter outcome with `<root>` replaced by the tree root.
pub(super) fn response_of(
    record: &Value,
    root: &str,
) -> CommandOutcome {
    // What: `status` is the captured exit code, absent for a signalled child.
    // Why:  Node omits status when a signal ended the child and Rust keeps it optional.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // status: number | undefined
    // ```
    let status: Option<i32> = record
        .get("status")
        .and_then(Value::as_i64)
        .map(|found| return i32::try_from(found).expect("linter status fits in i32"));
    let signal: Option<String> = record
        .get("signal")
        .and_then(Value::as_str)
        .map(|text| return with_root(text, root));
    let stdout: String = with_root(
        record
            .get("stdout")
            .and_then(Value::as_str)
            .unwrap_or(""),
        root,
    );
    let stderr: String = with_root(
        record
            .get("stderr")
            .and_then(Value::as_str)
            .unwrap_or(""),
        root,
    );
    return CommandOutcome {
        status,
        signal,
        stdout,
        stderr,
    };
}

// Build the JSON array of normalized arguments for one captured request.
fn normalized_arguments(
    args: &[String],
    root: &str,
) -> Value {
    return Value::Array(
        args.iter()
            .map(|arg| return Value::String(replace_root(arg.as_str(), root)))
            .collect(),
    );
}

// The program string the round asks for under one captured program kind.
fn expected_program(
    root: &Path,
    kind: &str,
) -> String {
    match kind {
        "default" => return DEFAULT_LINT_PROGRAM.to_owned(),
        "stand-in-linter" => {
            return root.join("stand-in-linter").to_string_lossy().into_owned();
        }
        other => panic!("unexpected fake-runner program kind {other}"),
    }
}

// Check the request the round passed to the recording runner.
fn check_recorded_request(
    runner: &RecordedRunner,
    record: &Value,
    root: &Path,
    root_text: &str,
    kind: &str,
) {
    // What: `seen` is the single request the round handed its runner.
    // Why:  Every assertion reads one recorded call instead of a mutable log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = runner.takeSeen();
    // ```
    let seen: SeenRequest = runner.take_seen();
    assert_eq!(seen.program(), expected_program(root, kind), "linter program");
    assert!(seen.capture(), "linter captures both streams");
    assert!(seen.allow_failure(), "linter allows a nonzero exit");
    assert!(
        !seen.has_environment(),
        "linter inherits the caller environment"
    );
    assert_eq!(seen.deadline(), Some(LINTER_DEADLINE), "linter deadline");
    let actual_args: Value = normalized_arguments(seen.args(), root_text);
    let expected_args: &Value = &record["linter"]["arguments"];
    assert_eq!(&actual_args, expected_args, "linter arguments");
}

// Run one roundTwo tree case through the fake runner or the missing program.
pub(super) fn evaluate_round_two(
    record: &Value,
    root: &Path,
    root_text: &str,
) -> Value {
    let kind: &str = record["request"]["linterProgram"]
        .as_str()
        .expect("linterProgram is a string");
    let context: ReadingContext = context_for(root, kind);
    let sources: CrateSources = match read_crate_sources(&context) {
        Ok(found) => found,
        Err(error) => {
            let refusal: SplitScanAndLinterRoundsError =
                SplitScanAndLinterRoundsError::from(error);
            return failure_outcome(&refusal, root_text);
        }
    };
    if kind == "missing-linter" || record["linter"]["response"].is_null() {
        return match round_two(&context, &sources) {
            Ok(reading) => {
                let value: Value =
                    serde_json::to_value(&reading).expect("round reading serializes");
                success_outcome(value, root_text)
            }
            Err(error) => failure_outcome(&error, root_text),
        };
    }
    let response: CommandOutcome = response_of(&record["linter"]["response"], root_text);
    let runner: RecordedRunner = RecordedRunner::new(response);
    let result = round_two_with_runner(&context, &sources, &runner);
    check_recorded_request(&runner, record, root, root_text, kind);
    return match result {
        Ok(reading) => {
            let value: Value =
                serde_json::to_value(&reading).expect("round reading serializes");
            success_outcome(value, root_text)
        }
        Err(error) => failure_outcome(&error, root_text),
    };
}
