//! What:
//!  One committed case replayed against the split remaining-rounds command.
//! Why:
//!  Each case carries one tree and its normalized expected readings,
//!  printed lines and command outcome,
//!  and the runner compares the Rust answer including captured refusals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(runEveryRound(caseName)).toEqual(expected);
//! ```

/// Import the linter command refusal type.
use git_policy_cli_container_tests::base_image_command_error::BaseImageCommandError;
/// Import the command request and outcome records.
use git_policy_cli_container_tests::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
};
/// Import the public command contract.
use git_policy_cli_container_tests::split_remaining_command::{
    LinterRunner,
    ReadingContext,
    line_of,
    read_every_round_with_runner,
    rounds_done,
    run_command_with_runner,
    summary_line,
};
/// Import JSON values for compared records.
use serde_json::Value;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

use super::fixture_tree::{
    materialize_case,
    read_fixture_json,
};
use super::normalization::{
    compare_lines,
    compare_readings,
    compare_text,
    lines_json,
    normalize_string,
    normalize_value,
    not_done_json,
    rounds_json,
};

/// What:
///  A linter runner that answers one captured outcome.
/// Why:
///  Replaying the recorded answer checks both halves of round two without
///  starting Node or a shell stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run() { return response; } };
/// ```
pub struct StaticLinterRunner {
    response: CommandOutcome,
}

impl StaticLinterRunner {
    /// What:
    ///  Build a runner that answers one captured outcome.
    /// Why:
    ///  The corpus supplies the status and streams the linter wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { response }
    /// ```
    pub fn new(response: CommandOutcome) -> StaticLinterRunner {
        return StaticLinterRunner {
            response,
        };
    }
}

impl LinterRunner for StaticLinterRunner {
    /// What:
    ///  Return the captured outcome for every request.
    /// Why:
    ///  The reading runs round two once and the command test runs it again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return response;
    /// ```
    fn run(
        &self,
        _request: &CommandRequest<'_>,
    ) -> Result<CommandOutcome, BaseImageCommandError> {
        return Ok(self.response.clone());
    }
}

// Expand `<root>` in a captured response string.
fn expand_root(
    text: &str,
    root: &str,
) -> String {
    return text.replace("<root>", root);
}

// Build one captured linter outcome with `<root>` expanded to the tree root.
fn response_of(
    record: &Value,
    root: &str,
) -> CommandOutcome {
    let status: Option<i32> = record
        .get("status")
        .and_then(Value::as_i64)
        .map(|found| return i32::try_from(found).expect("linter status fits in i32"));
    let signal: Option<String> = record
        .get("signal")
        .and_then(Value::as_str)
        .map(|text| return expand_root(text, root));
    let stdout: String = expand_root(
        record
            .get("stdout")
            .and_then(Value::as_str)
            .unwrap_or(""),
        root,
    );
    let stderr: String = expand_root(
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

// Build the reading context a case names for its linter program.
fn context_of(
    case: &Value,
    root: &Path,
) -> ReadingContext {
    let program: &str = case["request"]["linter"]["program"]
        .as_str()
        .expect("linter program is text");
    if program == "default" {
        return ReadingContext::new(root.to_path_buf());
    }
    let full: PathBuf = root.join(program);
    return ReadingContext::new(root.to_path_buf())
        .with_lint_program(full.to_string_lossy().into_owned());
}

/// What:
///  Replay one committed fixture case and compare its normalized outcome.
/// Why:
///  Each captured case is the durable oracle for one behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: caseName, fn() { expect(rustAnswer()).toEqual(expected); } });
/// ```
pub fn check_case(case_name: &str) {
    let (temporary, root, case) = materialize_case(case_name);
    let root_text: String = root.to_string_lossy().into_owned();
    let response: CommandOutcome =
        response_of(&case["request"]["linter"]["response"], root_text.as_str());
    let runner: StaticLinterRunner = StaticLinterRunner::new(response);
    let context: ReadingContext = context_of(&case, root.as_path());
    let readings = read_every_round_with_runner(&context, &runner)
        .expect("case reading succeeds");
    let actual_readings: Value =
        normalize_value(&rounds_json(readings.as_slice()), root_text.as_str());
    compare_readings(&actual_readings, &case["expected"]["readings"], case_name);
    assert_eq!(
        not_done_json(readings.as_slice()),
        case["expected"]["notDone"],
        "not done rounds of {case_name}"
    );
    compare_lines(
        &lines_json(readings.as_slice(), root_text.as_str()),
        &case["expected"]["lines"],
        case_name,
    );
    assert_eq!(
        normalize_string(summary_line(rounds_done(readings.as_slice())).as_str(), root_text.as_str()),
        case["expected"]["summary"]
            .as_str()
            .expect("summary is text"),
        "summary of {case_name}"
    );
    let expected_status: i64 = case["expected"]["status"]
        .as_i64()
        .expect("status is a number");
    let actual_status: i64 = if rounds_done(readings.as_slice()) == 13 {
        0
    } else {
        1
    };
    assert_eq!(actual_status, expected_status, "status of {case_name}");
    if let Some(cli) = case["expected"].get("cli") {
        let argv: Vec<String> = vec![
            String::from("--repository"),
            root_text.clone(),
        ];
        let outcome = run_command_with_runner(
            argv.as_slice(),
            root.as_path(),
            root.as_path(),
            &runner,
        );
        assert_eq!(
            i64::from(outcome.status),
            cli["status"].as_i64().expect("cli status is a number"),
            "cli status of {case_name}"
        );
        compare_text(
            normalize_string(outcome.stdout.as_str(), root_text.as_str()).as_str(),
            cli["stdout"].as_str().expect("cli stdout is text"),
            &format!("cli stdout of {case_name}"),
        );
        compare_text(
            normalize_string(outcome.stderr.as_str(), root_text.as_str()).as_str(),
            cli["stderr"].as_str().expect("cli stderr is text"),
            &format!("cli stderr of {case_name}"),
        );
    }
    drop(temporary);
}

/// What:
///  Replay one committed pure line case and compare its printed line.
/// Why:
///  The pure cases freeze the line printer without a tree walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineOf(case.reading)).toBe(case.expected);
/// ```
pub fn check_pure_case(case_name: &str) {
    let document: Value = read_fixture_json("pure-cases.json");
    let cases = document["cases"]
        .as_array()
        .expect("pure cases are a list");
    let case: &Value = cases
        .iter()
        .find(|one| return one["name"].as_str() == Some(case_name))
        .expect("pure case is present");
    let reading: git_policy_cli_container_tests::split_placement_inputs::RoundReading =
        serde_json::from_value(case["reading"].clone())
            .expect("pure case reading deserializes");
    let actual: String = line_of(&reading);
    assert_eq!(
        actual,
        case["expected"].as_str().expect("pure case expected line is text"),
        "line of {case_name}"
    );
}
