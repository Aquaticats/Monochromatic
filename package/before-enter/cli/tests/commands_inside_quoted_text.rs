//! What:
//! Rules and the commands in a text that another shell runs,
//! as in `bash -c '...'` and `eval '...'`.
//! Why:
//! A program hands its whole command over in such a text,
//! so a rule that does not look inside never acts there.

use monochromatic_empty_home as _;

mod common;

/// What:
/// What the rules made of a line.
/// Why:
/// The tests compare it.
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// The shells.
/// Why:
/// A line is always read as one of them.
use before_enter::reading_shell_text::shell_names::Shell;

/// One rule that asks,
/// one that changes a command,
/// and one that only warns.
const RULES: &str = r#"{"rules":[
  {"name":"held","when":"^rm\\s.*\\$","hold":true},
  {"name":"changed","rewrite":{"replace":"^npm(?<rest>\\s|$)","with":"pnpm#{rest}"}},
  {"name":"told","when":"^make(?:\\s|$)","warn":"slow"}
]}"#;

fn checked(line: &str) -> EvalResult {
    let rules: String = RULES.replace('#', "$");
    return common::evaluate_inline(&[("r.jsonc", &rules)], line, Shell::Bash, None);
}

/// The last one is how Claude Code 2.1.358 starts a command,
/// with the long middle part left out.
#[test]
fn a_command_in_the_text_is_held() {
    for line in [
        "eval 'rm \"$x\"'",
        "bash -c 'rm \"$x\"'",
        "/usr/bin/bash -euo pipefail -c 'cd /tmp && rm \"$x\"'",
        "sh -c 'rm \"$x\"'",
        "zsh -c 'rm \"$x\"'",
        "FOO=1 timeout 3 bash -lc 'rm \"$x\"' name",
        "systemd-run --user --scope -- bash -c 'bash -c '\\''rm \"$x\"'\\'''",
        "source /home/me/.claude/shell-snapshots/one.sh 2>/dev/null || true && \\builtin shopt -u extglob \
         2>/dev/null || true && eval 'rm \"$x\"' < /dev/null && pwd -P >| /tmp/claude-cwd",
    ] {
        assert!(checked(line).hold, "{line}");
    }
}

/// None of these runs the text as a command.
#[test]
fn a_text_that_no_shell_runs_is_left_alone() {
    for line in [
        "git commit --message 'rm \"$x\"'",
        "bash script.sh -c 'rm \"$x\"'",
        "bash --rcfile 'rm \"$x\"'",
        "echo \"eval 'rm \\$x'\"",
        "bash -c",
        "eval",
        "eval ''",
    ] {
        let result: EvalResult = checked(line);
        assert!(!result.hold, "{line}");
        assert_eq!(result.line, line);
    }
}

/// The quotes around the changed text have to be right again.
#[test]
fn a_changed_command_is_written_back_as_one_word() {
    for (line, wanted) in [
        ("bash -c 'npm i'", "bash -c $'pnpm i'"),
        (
            "eval 'npm i \"a b\"; echo it'\\''s'",
            "eval $'pnpm i \"a b\"; echo it\\'s'",
        ),
        (
            "bash -c 'npm i' one && bash -c 'npm t' && npm x",
            "bash -c $'pnpm i' one && bash -c $'pnpm t' && pnpm x",
        ),
        (
            "bash -c 'bash -c \"npm i\"'",
            "bash -c $'bash -c $\\'pnpm i\\''",
        ),
    ] {
        let result: EvalResult = checked(line);
        assert_eq!(result.line, wanted, "{line}");
        assert!(!result.hold, "{line}");
        assert_eq!(result.offers.len(), 1, "{line}");
    }
}

/// The outer shell fills in `$dir` before the inner one starts,
/// and quotes that are written anew would stop that.
#[test]
fn a_text_the_outer_shell_fills_in_is_not_changed() {
    let line = "bash -c \"npm i $dir\"";
    let result: EvalResult = checked(line);
    assert_eq!(result.line, line);
    assert!(checked("bash -c \"rm $dir\"").hold);
}

/// The person reads it once,
/// however often the command stands there.
#[test]
fn a_warning_from_inside_comes_once() {
    let result: EvalResult = checked("bash -c 'make a; make b' && make c");
    assert_eq!(result.warnings.len(), 1);
}
