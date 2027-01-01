//! Captured PID-namespace control word and outcome case comparisons.

use super::support::field;
use super::support::load_fixture;
use super::support::object_value;
use super::support::string_list;
use git_policy_cli_container_tests::remote_prepare_pid_control_words::{
    ACCOUNT_CONTROL_PROGRAM,
    CONTROL_DEADLINE_MILLISECONDS,
    CONTROL_FAILED_MARK,
    CONTROL_PASSED_MARK,
    CONTROLS_RAN_MARK,
    ControlProgramWords,
    NEXTEST_PASS_MARK,
    PID_NAMESPACE_CONTROLS,
    RAN_ELSEWHERE_VARIABLE,
    ROOT_CONTROL_PROGRAM,
    StatedControlCount,
    control_program_words_of,
    controls_ran_count_of,
    controls_ran_line_of,
    step_environment_words,
};
use git_policy_cli_container_tests::remote_prepare_pid_controls::{
    ControlOutcome,
    outcome_of,
    the_calls_own_reason,
};
use git_policy_cli_container_tests::rented_options_summary::{
    pid_namespace_control_lines_of,
    pid_namespace_controls_ran,
};
use serde_json::Value;

/// Convert one control outcome into the captured JSON shape.
fn outcome_value(outcome: &ControlOutcome) -> Value {
    return object_value(vec![
        ("control", Value::String(outcome.control.clone())),
        ("passed", Value::Bool(outcome.passed)),
        ("passLine", Value::String(outcome.pass_line.clone())),
        (
            "failedBecause",
            Value::String(outcome.failed_because.clone()),
        ),
    ]);
}

/// Convert the existing count enum into the captured JSON shape.
fn count_value(stated: StatedControlCount) -> Value {
    return match stated {
        StatedControlCount::Stated {
            count,
        } => object_value(vec![
            ("kind", Value::String(String::from("stated"))),
            ("count", Value::Number(count.into())),
        ]),
        StatedControlCount::Absent => {
            object_value(vec![("kind", Value::String(String::from("absent")))])
        }
    };
}

#[test]
fn pid_namespace_control_cases_match_the_committed_fixture() {
    let fixture: Value = load_fixture("pid-namespace-controls.json");
    let constants: &Value = &fixture["constants"];
    let rows: &Vec<Value> = constants["PID_NAMESPACE_CONTROLS"]
        .as_array()
        .expect("control rows");
    assert_eq!(rows.len(), PID_NAMESPACE_CONTROLS.len());
    for (index, row) in rows.iter().enumerate() {
        let expected: &Value = row;
        let actual = PID_NAMESPACE_CONTROLS[index];
        assert_eq!(
            string_list(&expected["targetWords"]),
            actual.target_words.to_vec()
        );
        assert_eq!(field(expected, "control"), actual.control);
    }
    assert_eq!(field(constants, "CONTROL_PASSED_MARK"), CONTROL_PASSED_MARK);
    assert_eq!(field(constants, "CONTROL_FAILED_MARK"), CONTROL_FAILED_MARK);
    assert_eq!(field(constants, "CONTROLS_RAN_MARK"), CONTROLS_RAN_MARK);
    assert_eq!(field(constants, "NEXTEST_PASS_MARK"), NEXTEST_PASS_MARK);
    assert_eq!(
        field(constants, "RAN_ELSEWHERE_VARIABLE"),
        RAN_ELSEWHERE_VARIABLE
    );
    assert_eq!(
        field(constants, "ROOT_CONTROL_PROGRAM"),
        ROOT_CONTROL_PROGRAM
    );
    assert_eq!(
        field(constants, "ACCOUNT_CONTROL_PROGRAM"),
        ACCOUNT_CONTROL_PROGRAM
    );
    assert_eq!(
        constants["CONTROL_DEADLINE_MILLISECONDS"].as_u64(),
        Some(CONTROL_DEADLINE_MILLISECONDS)
    );
    for case in fixture["reasonCases"].as_array().expect("reason cases") {
        let input: &str = case["input"].as_str().expect("reason input");
        assert_eq!(
            the_calls_own_reason(input),
            field(case, "expected"),
            "{}",
            field(case, "name")
        );
    }
    for case in fixture["outcomeCases"].as_array().expect("outcome cases") {
        let input: &Value = &case["input"];
        let actual: ControlOutcome = outcome_of(
            field(input, "control"),
            input["status"].as_i64().expect("status") as i32,
            field(input, "output"),
        );
        assert_eq!(
            outcome_value(&actual),
            case["expected"],
            "{}",
            field(case, "name")
        );
    }
    for case in fixture["controlsRanLineCases"]
        .as_array()
        .expect("line cases")
    {
        let passed: usize = case["passed"].as_u64().expect("passed") as usize;
        assert_eq!(controls_ran_line_of(passed), field(case, "expected"));
    }
    for case in fixture["controlsRanCountCases"]
        .as_array()
        .expect("count cases")
    {
        let text: &str = case["input"].as_str().expect("count input");
        assert_eq!(
            count_value(controls_ran_count_of(text)),
            case["expected"],
            "{}",
            field(case, "name")
        );
    }
    for case in fixture["summaryCases"].as_array().expect("summary cases") {
        let gate_text: &str = case["input"].as_str().expect("summary input");
        assert_eq!(
            pid_namespace_controls_ran(gate_text),
            case["expected"]["controlsRan"]
                .as_bool()
                .expect("controlsRan")
        );
        assert_eq!(
            pid_namespace_control_lines_of(gate_text),
            string_list(&case["expected"]["lines"]),
            "{}",
            field(case, "name")
        );
    }
    assert_eq!(
        step_environment_words(),
        string_list(&fixture["stepEnvironmentWords"])
    );
    for case in fixture["controlProgramWords"]
        .as_array()
        .expect("program cases")
    {
        let input: &Value = &case["input"];
        let index: usize = input["controlIndex"].as_u64().expect("index") as usize;
        let run_as_root: bool = input["runAsRoot"].as_bool().expect("runAsRoot");
        let expected: ControlProgramWords = ControlProgramWords {
            program: field(&case["expected"], "program").to_owned(),
            args: string_list(&case["expected"]["args"]),
        };
        assert_eq!(
            control_program_words_of(&PID_NAMESPACE_CONTROLS[index], run_as_root),
            expected,
            "{}",
            field(case, "name")
        );
    }
}
