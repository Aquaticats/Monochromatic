//! What:
//!  Fixture comparisons for the removal-lineage arm table,
//!  command lines,
//!  outcome reader,
//!  refused logs,
//!  guest scripts and the TypeScript unit-test expectations.
//! Why:
//!  The captured TypeScript corpus is the durable oracle for the pure group,
//!  and each test named by the old unit test keeps a Rust control.

use super::support;

use git_policy_cli_e2e::check_guest_removal_lineage_arm_log::{
    ArmOutcome,
    arm_outcome_in,
    require_the_arms_lines,
};
use git_policy_cli_e2e::check_guest_removal_lineage_arm_scripts::{
    ARM_LOG,
    CRATE_DIR,
    SKIP_WORD,
    arm_script,
    build_script,
};
use git_policy_cli_e2e::check_guest_removal_lineage_arm_table::{
    RemovalLineageArm,
    RemovalLineageBinary,
    arm_command_line,
    expected_markers,
    filterset_of,
    removal_lineage_arms,
    suite_of,
};
use serde_json::Value;

/// Build the JSON table shape captured in `arms.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// REMOVAL_LINEAGE_ARMS.map(arm => ({ binary: arm.binary, test: arm.test, lines: [...arm.lines] }));
/// ```
fn table_value(arms: &[RemovalLineageArm]) -> Value {
    // Project each arm's binary word, test name and lines into fixture shape.
    // Why: The fixture pins the complete seven-arm table in run order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arms.map(arm => ({ binary: arm.binary, test: arm.test, lines: arm.lines }));
    // ```
    let mut rows: Vec<Value> = Vec::new();
    for arm in arms {
        let lines: Vec<Value> = arm
            .lines
            .iter()
            .map(|line| return Value::String(line.clone()))
            .collect();
        rows.push(support::object_of(vec![
            ("binary", Value::String(arm.binary.word().to_owned())),
            ("test", Value::String(arm.test.clone())),
            ("lines", Value::Array(lines)),
        ]));
    }
    return Value::Array(rows);
}

/// Find one arm by a word in its test name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// REMOVAL_LINEAGE_ARMS.find(arm => arm.test.includes(word));
/// ```
fn arm_named(
    arms: &[RemovalLineageArm],
    word: &str,
) -> RemovalLineageArm {
    // Return the first arm whose test path contains the word.
    // Why: Controls avoid depending on a table index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = arms.find(arm => arm.test.includes(word));
    // ```
    let found: Option<&RemovalLineageArm> = arms.iter().find(|arm| return arm.test.contains(word));
    return match found {
        Some(arm) => arm.clone(),
        None => panic!("no arm holds {word}"),
    };
}

#[test]
fn arm_table_and_command_lines_match_the_reference_corpus() {
    // Compare the table, filtersets, command lines and markers with captured values.
    // Why: Any renamed arm or changed nextest option must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(REMOVAL_LINEAGE_ARMS).toEqual(fixture.table);
    // expect(armCommandLine({ binary: 'lib' })).toBe(fixture.commandLines.lib);
    // ```
    let document: Value = support::fixture("arms.json");
    let arms: Vec<RemovalLineageArm> = removal_lineage_arms();
    assert_eq!(table_value(arms.as_slice()), document["table"]);
    assert_eq!(
        Value::String(filterset_of(RemovalLineageBinary::Lib)),
        document["filtersets"]["lib"]
    );
    assert_eq!(
        Value::String(filterset_of(RemovalLineageBinary::NativeBinary)),
        document["filtersets"]["native_binary"]
    );
    assert_eq!(
        Value::String(arm_command_line(RemovalLineageBinary::Lib)),
        document["commandLines"]["lib"]
    );
    assert_eq!(
        Value::String(arm_command_line(RemovalLineageBinary::NativeBinary)),
        document["commandLines"]["native_binary"]
    );
    let markers: Vec<Value> = expected_markers().into_iter().map(Value::String).collect();
    assert_eq!(Value::Array(markers), document["expectedMarkers"]);
}

#[test]
fn arm_outcome_and_refusal_cases_match_the_reference_corpus() {
    // Compare every captured status reader and refused arm log.
    // Why: Status tags, arm names and multi-arm sentence order are the oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of fixture.armOutcomes) expect(armOutcomeIn(testCase)).toBe(testCase.expected);
    // ```
    let document: Value = support::fixture("arms.json");
    let arms: Vec<RemovalLineageArm> = removal_lineage_arms();
    let outcomes: &Vec<Value> = document["armOutcomes"]
        .as_array()
        .expect("arm outcome cases");
    for test_case in outcomes {
        let log: &str = test_case["log"].as_str().expect("log text");
        let test_name: &str = test_case["armTest"].as_str().expect("arm test name");
        let arm: RemovalLineageArm = arms
            .iter()
            .find(|item| return item.test == test_name)
            .expect("arm named by outcome case")
            .clone();
        assert_eq!(
            Value::String(arm_outcome_in(log, &arm).word().to_owned()),
            test_case["expected"],
            "outcome case {}",
            test_case["name"]
        );
    }
    let refusals: &Vec<Value> = document["armLogRefusals"]
        .as_array()
        .expect("arm log refusal cases");
    for test_case in refusals {
        let log: &str = test_case["log"].as_str().expect("log text");
        let actual: Value = match require_the_arms_lines(log) {
            Ok(()) => support::object_of(vec![("ok", Value::Bool(true))]),
            Err(refusal) => support::object_of(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    support::object_of(vec![
                        ("name", Value::String(refusal.name().to_owned())),
                        ("message", Value::String(refusal.message().to_owned())),
                    ]),
                ),
            ]),
        };
        assert_eq!(
            actual, test_case["expected"],
            "refusal case {}",
            test_case["name"]
        );
    }
}

#[test]
fn arm_scripts_match_the_reference_corpus() {
    // Compare the build script, two arm scripts and exported constants.
    // Why: The guest command data is pinned byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buildScript()).toBe(fixture.buildScript);
    // expect(armScript({ name })).toBe(fixture.armScripts[name].script);
    // ```
    let document: Value = support::fixture("arm-scripts.json");
    assert_eq!(document["constants"]["CRATE_DIR"], CRATE_DIR);
    assert_eq!(document["constants"]["ARM_LOG"], ARM_LOG);
    assert_eq!(document["constants"]["SKIP_WORD"], SKIP_WORD);
    assert_eq!(Value::String(build_script()), document["buildScript"]);
    for test_case in document["armScripts"].as_array().expect("arm scripts") {
        let name: &str = test_case["name"].as_str().expect("script name");
        assert_eq!(
            Value::String(arm_script(name)),
            test_case["script"],
            "arm script for {name}"
        );
    }
}

#[test]
fn ported_unit_expectations_hold() {
    // Keep the descriptive checks that the old TypeScript unit test made.
    // Why: The fixture pins equality and these controls pin each named property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(REMOVAL_LINEAGE_ARMS).toHaveLength(7);
    // expect(armCommandLine({ binary: 'lib' })).toContain('--no-fail-fast');
    // ```
    let arms: Vec<RemovalLineageArm> = removal_lineage_arms();
    assert_eq!(arms.len(), 7);
    for arm in &arms {
        assert!(arm.test.contains("::"));
        assert!(!arm.test.contains(":: "));
        assert!(!arm.lines.is_empty());
    }
    let mut all_lines: Vec<String> = expected_markers();
    let line_count: usize = all_lines.len();
    all_lines.sort();
    all_lines.dedup();
    assert_eq!(all_lines.len(), line_count);
    let lineage: RemovalLineageArm = arm_named(arms.as_slice(), "the_removal_lineage_guest_arms");
    assert!(
        lineage
            .lines
            .iter()
            .any(|line| return line == "REMOVAL bookmark-count=one-refused")
    );
    assert!(
        lineage
            .lines
            .iter()
            .any(|line| return line == "REMOVAL bookmark-count=two-passed")
    );
    let resume: RemovalLineageArm = arm_named(arms.as_slice(), "the_removal_resume_guest_arms");
    for expected in [
        "RESUME no-force=refused",
        "RESUME one-force=refused",
        "RESUME two-forces=adopted",
    ] {
        assert!(resume.lines.iter().any(|line| return line == expected));
    }
    let mut table_lines: Vec<String> = Vec::new();
    for arm in &arms {
        table_lines.extend(arm.lines.iter().cloned());
    }
    assert_eq!(expected_markers(), table_lines);
    let library: String = arm_command_line(RemovalLineageBinary::Lib);
    let target: String = arm_command_line(RemovalLineageBinary::NativeBinary);
    for command in [library.as_str(), target.as_str()] {
        assert!(command.contains("--no-fail-fast"));
        assert!(command.contains("--status-level pass"));
    }
    assert!(library.contains("--no-capture"));
    assert!(library.contains("--lib --run-ignored all"));
    assert!(target.contains("--test native_binary"));
    assert!(library.contains(filterset_of(RemovalLineageBinary::Lib).as_str()));
    assert!(
        !library.contains(
            arm_named(arms.as_slice(), "zfs_removal_refusal_guest")
                .test
                .as_str()
        )
    );
    assert!(target.contains(filterset_of(RemovalLineageBinary::NativeBinary).as_str()));
    assert!(!target.contains(lineage.test.as_str()));
    assert_eq!(
        suite_of(RemovalLineageBinary::Lib),
        "monochromatic-git-policy-cli"
    );
    assert_eq!(
        suite_of(RemovalLineageBinary::NativeBinary),
        "monochromatic-git-policy-cli::native_binary"
    );
    let script: String = arm_script("guest-a");
    let mut previous: usize = script.find(SKIP_WORD).expect("skip check");
    for marker in expected_markers() {
        let needle: String = format!(
            "grep --quiet --fixed-strings {} /root/{ARM_LOG}",
            git_policy_cli_container_tests::guest_script_script_text::shell_quote(marker.as_str())
        );
        let at: usize = script.find(needle.as_str()).expect("marker grep");
        assert!(at > previous);
        previous = at;
    }
    assert!(
        build_script().contains(
            "cargo build --release --tests --locked --features test-only-switches --jobs 1"
        )
    );
    // Count in the code alone:
    // a description may name the function it explains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = text.split('\n').filter((line) => !line.trimStart().startsWith('//')).join('\n');
    // ```
    let source: String = include_str!("../../src/check_guest_removal_lineage_arm_scripts.rs")
        .lines()
        .filter(|line| return !line.trim_start().starts_with("//"))
        .collect::<Vec<&str>>()
        .join("\n");
    assert!(!source.contains("cargo nextest run"));
    assert_eq!(source.matches("arm_command_line(").count(), 2);
    assert_eq!(source.matches("expected_markers()").count(), 1);
    let grep_lines: Vec<&str> = source
        .lines()
        .filter(|line| {
            return line.contains("--fixed-strings");
        })
        .collect();
    assert_eq!(grep_lines.len(), 1);
}

#[test]
fn named_refusal_messages_match_the_old_controls() {
    // Check the captured failure branches by name.
    // Why: Each old assertion about cancelled, failed, passed, skipped and partial arms stays explicit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.message).toContain('nextest never reported the arm ...');
    // ```
    let arms: Vec<RemovalLineageArm> = removal_lineage_arms();
    let lineage: RemovalLineageArm = arm_named(arms.as_slice(), "the_removal_lineage_guest_arms");
    let far_arm: RemovalLineageArm = arm_named(arms.as_slice(), "zfs_removal_refusal_guest");
    let document: Value = support::fixture("arms.json");
    for test_case in document["armLogRefusals"].as_array().expect("refusals") {
        let name: &str = test_case["name"].as_str().expect("name");
        let log: &str = test_case["log"].as_str().expect("log");
        let result = require_the_arms_lines(log);
        match name {
            "every-arm-line-present" => assert!(result.is_ok()),
            "lineage-failed-without-lines" => {
                let message: String = result.expect_err("failed arm refuses").message().to_owned();
                assert!(
                    message
                        .contains(format!("the arm {} failed in nextest", lineage.test).as_str())
                );
                for line in &lineage.lines {
                    assert!(message.contains(line.as_str()));
                }
            }
            "cancelled-before-lineage" => {
                let message: String = result
                    .expect_err("cancelled arm refuses")
                    .message()
                    .to_owned();
                assert!(
                    message.contains(
                        format!("nextest never reported the arm {}", lineage.test).as_str()
                    )
                );
                assert!(message.contains("--no-fail-fast"));
            }
            "lineage-passed-without-lines" => {
                let message: String = result
                    .expect_err("passed arm without lines refuses")
                    .message()
                    .to_owned();
                assert!(
                    message
                        .contains(format!("the arm {} passed in nextest", lineage.test).as_str())
                );
            }
            "lineage-skipped-without-lines" => {
                let message: String = result
                    .expect_err("skipped arm refuses")
                    .message()
                    .to_owned();
                assert!(
                    message.contains(
                        format!("the arm {} was skipped in nextest", lineage.test).as_str()
                    )
                );
            }
            "two-red-arms-in-table-order" => {
                let message: String = result.expect_err("two arms refuse").message().to_owned();
                let lineage_at: usize = message.find(lineage.test.as_str()).expect("lineage named");
                let refusal_at: usize = message.find(far_arm.test.as_str()).expect("refusal named");
                assert!(lineage_at < refusal_at);
                assert!(
                    message
                        .contains(format!("the arm {} failed in nextest", far_arm.test).as_str())
                );
            }
            "lineage-printed-one-line-and-failed" => {
                let message: String = result
                    .expect_err("partial arm refuses")
                    .message()
                    .to_owned();
                assert!(message.contains("1 of its"));
            }
            "refusal-arm-failed-with-every-line" => {
                let message: String = result
                    .expect_err("failed with every line refuses")
                    .message()
                    .to_owned();
                assert!(
                    message
                        .contains(format!("the arm {} failed in nextest", far_arm.test).as_str())
                );
                assert!(message.contains("holds 0 of its 6 lines"));
            }
            "empty-log" => assert!(result.is_err()),
            "lineage-markers-present-but-failed-status" => {
                let message: String = result
                    .expect_err("failed status refuses")
                    .message()
                    .to_owned();
                assert_eq!(
                    message,
                    format!(
                        "the pulled arm log does not hold what its arms print: the arm {} failed in nextest; the guest ran the arm without performing it",
                        lineage.test
                    )
                );
            }
            other => panic!("unexpected refusal case {other}"),
        }
    }
    for arm in &arms {
        let _ = matches!(arm_outcome_in("", arm), ArmOutcome::Unreported);
    }
}
