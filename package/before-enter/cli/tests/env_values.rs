//! What:
//! Environment values with quotes,
//! spaces,
//! dollar signs,
//! backslashes and newlines,
//! for every shell.
//! Why:
//! The written line must reach the program with the exact bytes,
//! and a condition must see that same value.

use monochromatic_empty_home as _;

mod common;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// Only a real shell can show that a value comes through its quoting unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with everything the program wrote to its two outputs.
/// They are bytes and not text,
/// because a program may print anything.
/// Why:
/// What the shell printed is compared with the value byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// What:
/// A function that applies all rules to a line.
/// Why:
/// The line given to the shell has to be the one a person would get.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluate } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/applying_every_rule.ts';
/// ```
use before_enter::applying_rules_to_a_line::applying_every_rule::evaluate;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// Its line is what the shell runs,
/// and its warnings show whether a condition saw the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalResult } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// The rule is made ready once for each shell and then applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '@monochromatic-dev/before-enter/preparing_rules/rules_ready_to_run.ts';
/// ```
use before_enter::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A function that turns a typed word into the value the shell passes on.
/// Why:
/// A value that was written has to be read back as the same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeShellWord } from '@monochromatic-dev/before-enter/reading_shell_text/reading_a_quoted_word.ts';
/// ```
use before_enter::reading_shell_text::reading_a_quoted_word::decode_shell_word;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Each test goes through every shell,
/// because each quotes in its own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// What:
/// A function that reads `NAME=value`.
/// Why:
/// The same has to hold for a whole `NAME=value`,
/// also when the value is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseAssignment } from '@monochromatic-dev/before-enter/reading_shell_text/variable_assignments.ts';
/// ```
use before_enter::reading_shell_text::variable_assignments::parse_assignment;

/// What:
/// A function that writes any value as one word of a shell.
/// Why:
/// This is the function whose result the shells have to agree with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { quoteValue } from '@monochromatic-dev/before-enter/reading_shell_text/writing_a_quoted_word.ts';
/// ```
use before_enter::reading_shell_text::writing_a_quoted_word::quote_value;

fn tricky_value() -> String {
    return String::from("a b $ c \\ d \" e ' f\nnew\ttab");
}

fn json_string(value: &str) -> String {
    let mut out: String = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out.push('"');
    return out;
}

fn set_value_rule(
    name: &str,
    value: &str,
) -> String {
    return format!(
        "{{\"rules\":[{{\"name\":\"{name}\",\"when\":\"^printenv\\\\s+VALUE(?:\\\\s|$)\",\"env\":{{\"VALUE\":{}}}}}]}}",
        json_string(value)
    );
}

/// One character that is quoted wrongly can end the word and start a command.
#[test]
fn every_shell_quotes_and_reads_back_every_special_character() {
    let value: String = tricky_value();
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let quoted: String = quote_value(shell, &value);
        let assignment: String = format!("VALUE={quoted}");
        let parsed = parse_assignment(shell, &assignment).expect("assignment parses");
        assert_eq!(parsed.0, "VALUE");
        assert_eq!(parsed.1, value, "shell {shell:?} quoted {quoted:?}");
        let decoded: String = decode_shell_word(shell, &quoted);
        assert_eq!(decoded, value, "shell {shell:?}");
    }
}

/// The line stays in the history,
/// where `COLUMNS=0` is easier to read than its quoted form.
#[test]
fn simple_and_empty_values_stay_readable_or_quoted() {
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        assert_eq!(quote_value(shell, "0"), "0");
        assert_ne!(quote_value(shell, ""), "");
        let parsed = parse_assignment(shell, &format!("VALUE={}", quote_value(shell, "")))
            .expect("empty assignment parses");
        assert_eq!(parsed.1, "");
    }
}

fn shell_command(shell: Shell) -> (&'static str, Vec<&'static str>) {
    return match shell {
        Shell::Bash => ("bash", vec!["--norc", "-c"]),
        Shell::Zsh => ("zsh", vec!["-f", "-c"]),
        Shell::Fish => ("fish", vec!["--no-config", "-c"]),
        Shell::Pwsh => ("pwsh", vec!["-NoProfile", "-Command"]),
    };
}

fn run_shell(
    shell: Shell,
    line: &str,
    env: &[(&str, &str)],
) -> Output {
    let (program, flags) = shell_command(shell);
    let mut command = Command::new(program);
    command.args(flags).arg(line).env_remove("BEFORE_ENTER");
    for (name, value) in env {
        command.env(name, value);
    }
    return command.output().expect("run the shell");
}

/// Only the shell itself can show that it reads the quotes as they were meant.
#[test]
fn each_shell_passes_the_exact_value_to_a_program() {
    let value: String = tricky_value();
    let rule: String = set_value_rule("set-value", &value);
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let (home, rules) = common::home_with_rules(&[("value.jsonc", &rule)]);
        let program: CompiledProgram = common::compile_rules(&rules);
        let result: EvalResult = evaluate(&program, "printenv VALUE", shell, None);
        let output: Output = run_shell(shell, &result.line, &[]);
        assert!(
            output.status.success(),
            "shell {shell:?} line {:?} stderr {:?}",
            result.line,
            String::from_utf8_lossy(&output.stderr)
        );
        let mut expected: Vec<u8> = value.clone().into_bytes();
        expected.push(b'\n');
        assert_eq!(
            output.stdout, expected,
            "shell {shell:?} line {:?}",
            result.line
        );
        drop(home);
    }
}

/// What one rule writes has to be read back by the next one without loss.
#[test]
fn a_condition_sees_the_tricky_value_written_by_an_earlier_rule() {
    let value: String = tricky_value();
    let pattern: String = format!("^{}$", regex::escape(&value));
    let first: String = set_value_rule("set-value", &value);
    let second: String = format!(
        "{{\"rules\":[{{\"name\":\"sees-value\",\"when\":{{\"env\":\"VALUE\",\"matches\":{}}},\"rewrite\":{{\"replace\":\"^printenv\",\"with\":\"printenv\"}},\"warn\":\"saw it\"}}]}}",
        json_string(&pattern)
    );
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let result: EvalResult = common::evaluate_inline(
            &[("a-first.jsonc", &first), ("b-second.jsonc", &second)],
            "printenv VALUE",
            shell,
            None,
        );
        assert_eq!(
            result.warnings.len(),
            1,
            "shell {shell:?} line {:?}",
            result.line
        );
        let text: String = result.warnings[0].text.clone().unwrap_or_default();
        assert!(text.contains("sees-value"));
        assert!(text.contains("saw it"));
    }
}

/// An empty variable and a missing one are different things for many programs.
#[test]
fn each_shell_removes_a_variable_with_env_unset() {
    let rule: String = String::from(
        "{\"rules\":[{\"name\":\"remove-old\",\"when\":\"^printenv\\\\s+OLD(?:\\\\s|$)\",\"env\":{\"OLD\":null}}]}",
    );
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let (home, rules) = common::home_with_rules(&[("remove.jsonc", &rule)]);
        let program: CompiledProgram = common::compile_rules(&rules);
        let result: EvalResult = evaluate(&program, "printenv OLD", shell, None);
        assert!(
            result.line.contains("env --unset=OLD"),
            "shell {shell:?} {:?}",
            result.line
        );
        let output: Output = run_shell(shell, &result.line, &[("OLD", "still-here")]);
        assert!(
            output.stdout.is_empty(),
            "shell {shell:?} printed {:?}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert!(
            output.stderr.is_empty(),
            "shell {shell:?} stderr {:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        drop(home);
    }
}

/// A position inside a character ends the program,
/// and then the line runs without a check.
#[test]
fn an_escaped_character_of_several_bytes_is_read_whole() {
    assert_eq!(decode_shell_word(Shell::Fish, "\\é"), "é");
    assert_eq!(decode_shell_word(Shell::Bash, "\\é"), "é");
    // What the shells themselves print for an escape they do not know.
    assert_eq!(decode_shell_word(Shell::Bash, r"$'\q\é'"), r"\q\é");
    assert_eq!(decode_shell_word(Shell::Zsh, r"$'\q\é'"), "qé");
    assert_eq!(decode_shell_word(Shell::Bash, r"$'\xzz'"), r"\xzz");
    // A backslash at the end of a line joins it to the next one, also inside double quotes.
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        assert_eq!(
            decode_shell_word(shell, "\"a\\\nb\""),
            "ab",
            "shell {shell:?}"
        );
    }
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        for value in ["é", "日本語", "a é b", "😀"] {
            assert_eq!(
                decode_shell_word(shell, &quote_value(shell, value)),
                value,
                "shell {shell:?}"
            );
        }
    }
}

/// What a person writes for this one command says more than a rule for all of them.
#[test]
fn a_typed_variable_stays_as_typed() {
    let rule: String = String::from(
        "{\"rules\":[{\"name\":\"set-foo\",\"when\":\"^printenv\\\\s+FOO(?:\\\\s|$)\",\"env\":{\"FOO\":\"from-rule\"}}]}",
    );
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let result: EvalResult = common::evaluate_inline(
            &[("foo.jsonc", &rule)],
            "FOO=typed printenv FOO",
            shell,
            None,
        );
        assert_eq!(result.line, "FOO=typed printenv FOO", "shell {shell:?}");
    }
}
