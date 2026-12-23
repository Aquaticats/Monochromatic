//! What:
//! Rewrite templates that use `${len:name}`:
//! group lengths by name and number,
//! an unmatched group,
//! multi-byte text and hostile group names.
//! Why:
//! The token must write the same count in every program that shares the template syntax,
//! and a wrong group name must turn the rule off before a line is typed.

mod common;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// The refusal tests look at the mistakes found while the rules are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '@monochromatic-dev/before-enter/preparing_rules/rules_ready_to_run.ts';
/// ```
use before_enter::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Rewrite templates do not depend on the shell,
/// so bash stands for all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// What:
/// Applies the given rules to one line in bash and gives back the changed line.
/// Why:
/// Most tests here only compare the resulting line with what the token should write.
fn bash(
    line: &str,
    rules: &str,
) -> String {
    return common::evaluate_inline(&[("rules.jsonc", rules)], line, Shell::Bash, None).line;
}

/// Named and numbered groups both write their matched length as decimal digits.
#[test]
fn length_token_counts_named_and_numbered_groups() {
    let named = r#"{"rules":[{"name":"count","when":"^echo","rewrite":{"replace":"^echo (?<word>.*)$","with":"echo ${len:word}"}}]}"#;
    assert_eq!(bash("echo hello world", named), "echo 11");
    let numbered = r#"{"rules":[{"name":"count","when":"^echo","rewrite":{"replace":"^echo (.*)$","with":"echo [${len:1}]"}}]}"#;
    assert_eq!(bash("echo hello", numbered), "echo [5]");
}

/// An optional group that took no part still writes a decimal count,
/// which is zero.
#[test]
fn length_token_writes_zero_for_a_group_that_did_not_take_part() {
    let rules = r#"{"rules":[{"name":"count","when":"^echo","rewrite":{"replace":"^echo (?<maybe>a)?(?<rest>.*)$","with":"echo ${len:maybe}:${len:rest}"}}]}"#;
    assert_eq!(bash("echo b", rules), "echo 0:1");
    assert_eq!(bash("echo ab", rules), "echo 1:1");
}

/// The count is Unicode scalar values,
/// as the pattern's `.` counts them,
/// not bytes.
#[test]
fn length_token_counts_unicode_scalar_values_not_bytes() {
    let rules = r#"{"rules":[{"name":"count","when":"^echo","rewrite":{"replace":"^echo (?<word>.*)$","with":"echo ${len:word}"}}]}"#;
    assert_eq!(bash("echo héllo😀", rules), "echo 6");
    assert_eq!(bash("echo e\u{301}", rules), "echo 2");
}

/// It would fail on every match,
/// so it is found before any line is typed.
#[test]
fn a_length_token_naming_a_missing_group_turns_the_rule_off() {
    let rules = r#"{"rules":[{"name":"bad-length","when":"^echo","rewrite":{"replace":"(a)","with":"${len:missing}"}}]}"#;
    let (home, folder) = common::home_with_rules(&[("bad.jsonc", rules)]);
    let program: CompiledProgram = common::compile_rules(&folder);
    let joined: String = program
        .mistakes
        .iter()
        .map(|mistake| return mistake.message.clone())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(joined.contains("does not exist"), "{joined}");
    assert!(joined.contains("\"missing\""), "{joined}");
    assert_eq!(bash("echo aa", rules), "echo aa");
    drop(home);
}

/// A hostile group name is refused like any other missing group,
/// never accepted or fatal.
#[test]
fn length_token_refuses_hostile_group_names() {
    let hostile: [&str; 6] = [
        "${len:}",
        "${len:1x}",
        "${len:a:b}",
        "${len:a b}",
        "${len:missing}",
        "${len:999999999999999999999999}",
    ];
    for template in hostile {
        let rules: String = format!(
            r#"{{"rules":[{{"name":"bad-length","when":"^echo","rewrite":{{"replace":"(?<a>a)","with":"{template}"}}}}]}}"#
        );
        let (home, folder) = common::home_with_rules(&[("bad.jsonc", &rules)]);
        let program: CompiledProgram = common::compile_rules(&folder);
        let joined: String = program
            .mistakes
            .iter()
            .map(|mistake| return mistake.message.clone())
            .collect::<Vec<String>>()
            .join("\n");
        assert!(
            joined.contains("does not exist"),
            "template {template}: {joined}"
        );
        assert_eq!(bash("echo aa", &rules), "echo aa", "template {template}");
        drop(home);
    }
}
