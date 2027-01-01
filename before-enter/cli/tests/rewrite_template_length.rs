//! What:
//! Rewrite templates that use `${name.length}`:
//! group lengths by name and number,
//! an unmatched group,
//! UTF-16 counts and invalid capture names.
//! Why:
//! The token must write the same count in every program that shares the template syntax,
//! and a wrong group name must turn the rule off before a line is typed.

use monochromatic_empty_home as _;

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
fn length_counts_the_whole_match_and_named_and_numbered_groups() {
    let rules = r#"{"rules":[{"name":"count","rewrite":{
        "replace":"^echo (?<word>.*)$",
        "with":"${match[0]} ${match[0].length} ${word.length} ${match[1].length}"
    }}]}"#;
    let word = "hello world";
    let line = format!("echo {word}");
    let total = line.encode_utf16().count();
    let part = word.encode_utf16().count();
    assert_eq!(bash(&line, rules), format!("{line} {total} {part} {part}"));
}

/// An optional group that took no part still writes a decimal count,
/// which is zero.
#[test]
fn length_is_zero_for_a_group_that_did_not_take_part() {
    let rules = r#"{"rules":[{"name":"count","when":"^echo","rewrite":{"replace":"^echo (?<maybe>a)?(?<rest>.*)$","with":"echo ${maybe.length}:${rest.length}"}}]}"#;
    assert_eq!(bash("echo b", rules), "echo 0:1");
    assert_eq!(bash("echo ab", rules), "echo 1:1");
}

/// Supplementary characters take two UTF-16 code units in JavaScript.
#[test]
fn length_counts_utf16_code_units_like_javascript() {
    let rules = r#"{"rules":[{"name":"count","rewrite":{"replace":"^echo (?<word>.*)$","with":"echo ${word.length}"}}]}"#;
    for word in ["héllo😀", "e\u{301}", "👩‍💻"] {
        let expected = word.encode_utf16().count();
        assert_eq!(
            bash(&format!("echo {word}"), rules),
            format!("echo {expected}")
        );
    }
}

/// It would fail on every match,
/// so it is found before any line is typed.
#[test]
fn a_length_token_naming_a_missing_group_turns_the_rule_off() {
    let rules = r#"{"rules":[{"name":"bad-length","when":"^echo","rewrite":{"replace":"(a)","with":"${missing.length}"}}]}"#;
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

/// A migration mistake must be visible before a rewrite can affect a command.
#[test]
fn old_spellings_and_unsupported_expressions_turn_the_rule_off() {
    for template in [
        "$1",
        "$a",
        "${1}",
        "${len:a}",
        "${[...a].length}",
        "${[...new Intl.Segmenter().segment(a)].length}",
        "${match[1 + 1]}",
        "${a.length;echo injected}",
    ] {
        let rules: String = format!(
            r#"{{"rules":[{{"name":"bad-length","when":"^echo","rewrite":{{"replace":"(?<a>a)","with":"{template}"}}}}]}}"#
        );
        let (_home, folder) = common::home_with_rules(&[("bad.jsonc", &rules)]);
        let program: CompiledProgram = common::compile_rules(&folder);
        assert!(
            program
                .mistakes
                .iter()
                .any(|mistake| return mistake.message.contains("rewrite.with")),
            "template {template}: {:?}",
            program.mistakes
        );
        assert_eq!(bash("echo aa", &rules), "echo aa", "template {template}");
    }
}

/// A pattern can have an invalid name even when a template never reads it.
#[test]
fn capture_names_must_be_javascript_identifiers_in_every_pattern() {
    let rules = r#"{"rules":[
        {"name":"bad-pattern","when":"(?<a.length>echo)","warn":"bad"},
        {"name":"bad-env","when":{"env":"A","matches":"(?<class>.)"},"warn":"bad"},
        {"name":"bad-replace","rewrite":{"replace":"(?<match[1]>echo)","with":"bad"}},
        {"name":"works","rewrite":{"replace":"(?<mot>echo)","with":"say ${mot}"}}
    ]}"#;
    let (_home, folder) = common::home_with_rules(&[("bad.jsonc", rules)]);
    let program = common::compile_rules(&folder);
    for name in ["a.length", "class", "match[1]"] {
        assert!(
            program.mistakes.iter().any(|mistake| {
                return mistake.message.contains("JavaScript identifier")
                    && mistake.message.contains(name);
            }),
            "capture {name}: {:?}",
            program.mistakes
        );
    }
    assert_eq!(bash("echo hi", rules), "say echo hi");
}
