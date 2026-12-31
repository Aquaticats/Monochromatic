//! What:
//! The owner's first wanted rules,
//! copied from the design,
//! checked against every stated match and non-match line.
//! Why:
//! These are the rules that must work in daily use;
//! each stated line is a test fixture.

use monochromatic_empty_home as _;

mod common;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The rule files the owner asked for are kept beside the tests,
/// and this leads to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// A function that applies all rules to a line.
/// Why:
/// Every line of the owner's examples goes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluate } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/applying_every_rule.ts';
/// ```
use before_enter::applying_rules_to_a_line::applying_every_rule::evaluate;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// The tests compare its line,
/// its hold and its warnings with what the owner asked for.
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
/// All of the owner's rules are loaded together,
/// as they are in daily use.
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
/// The owner uses these rules in every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

fn owner_rules() -> CompiledProgram {
    let directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("owner-rules");
    return common::compile_rules(&directory);
}

fn shells() -> [Shell; 3] {
    return [Shell::Bash, Shell::Zsh, Shell::Fish];
}

/// The word is a habit from other tools,
/// and these are the ways it gets typed.
#[test]
fn claude_yolo_lines_change() {
    let program: CompiledProgram = owner_rules();
    let cases: [(&str, &str); 4] = [
        ("claude --yolo", "claude --dangerously-skip-permissions"),
        (
            "claude --yolo \"fix it\"",
            "claude --dangerously-skip-permissions \"fix it\"",
        ),
        (
            "claude -p \"explain --yolo to me\" --yolo",
            "claude -p \"explain --yolo to me\" --dangerously-skip-permissions",
        ),
        (
            "claude --model=opus --yolo -c",
            "claude --model=opus --dangerously-skip-permissions -c",
        ),
    ];
    for shell in shells() {
        for (input, expected) in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            assert_eq!(result.line, expected, "shell {shell:?} input {input}");
            assert!(!result.hold);
        }
    }
}

/// In a prompt the same word is text for the model and no option.
#[test]
fn claude_yolo_lines_do_not_change() {
    let program: CompiledProgram = owner_rules();
    let cases: [&str; 5] = [
        "claude \"explain --yolo to me\"",
        "claude -- --yolo",
        "claude --yolo-mode",
        "claudette --yolo",
        "claude -p 'it has --yolo in it'",
    ];
    for shell in shells() {
        for input in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            assert_eq!(result.line, input, "shell {shell:?} input {input}");
            assert!(result.warnings.is_empty());
            assert!(!result.hold);
        }
    }
}

/// Without it pacman drops its table when the terminal is narrow,
/// and these are the ways to ask for an upgrade.
#[test]
fn pacman_upgrade_lines_set_columns() {
    let program: CompiledProgram = owner_rules();
    let cases: [(&str, &str); 3] = [
        ("sudo pacman -Syu", "sudo COLUMNS=0 pacman -Syu"),
        ("pacman -Su", "sudo COLUMNS=0 pacman -Su"),
        (
            "sudo pacman -Syyu --noconfirm",
            "sudo COLUMNS=0 pacman -Syyu --noconfirm",
        ),
    ];
    for shell in shells() {
        for (input, expected) in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            assert_eq!(result.line, expected, "shell {shell:?} input {input}");
            assert!(!result.hold);
        }
    }
}

/// The variable also switches off the progress bars,
/// which other commands should keep.
#[test]
fn pacman_non_upgrade_lines_do_not_change() {
    let program: CompiledProgram = owner_rules();
    let cases: [&str; 3] = ["sudo pacman -S fish", "sudo pacman -Ss sudo", "pacman -Q"];
    for shell in shells() {
        for input in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            assert_eq!(result.line, input, "shell {shell:?} input {input}");
            assert!(!result.hold);
        }
    }
}

/// Without sudo it shows only a part and does not say so.
/// The question offers the line with sudo,
/// so nobody has to type it again.
#[test]
fn atop_without_sudo_warns_and_offers_sudo() {
    let program: CompiledProgram = owner_rules();
    for shell in shells() {
        let with_options: EvalResult = evaluate(&program, "atop -d 1", shell, None);
        assert_eq!(with_options.line, "sudo atop -d 1");
        let result: EvalResult = evaluate(&program, "atop", shell, None);
        assert_eq!(result.line, "sudo atop");
        assert!(result.hold);
        let combined: String = result
            .warnings
            .iter()
            .filter_map(|warning| return warning.text.clone())
            .collect::<Vec<String>>()
            .join("\n");
        assert!(combined.contains("atop-without-sudo"));
        assert!(combined.contains("cannot show disk use per process without sudo"));
    }
}

/// Both kinds of session have their use,
/// so the question offers the one that a restart of the shared server cannot disturb.
#[test]
fn codex_sessions_offer_a_server_of_their_own() {
    let program: CompiledProgram = owner_rules();
    let cases: [(&str, &str); 8] = [
        ("codex", "codex --no-daemon"),
        ("codex resume --last", "codex --no-daemon resume --last"),
        ("codex fork", "codex --no-daemon fork"),
        ("codex -m gpt resume", "codex --no-daemon -m gpt resume"),
        ("codex \"fix it\"", "codex --no-daemon \"fix it\""),
        (
            "codex \"review --help\"",
            "codex --no-daemon \"review --help\"",
        ),
        ("codex -- exec", "codex --no-daemon -- exec"),
        ("codex -- --no-daemon", "codex --no-daemon -- --no-daemon"),
    ];
    for shell in shells() {
        for (input, expected) in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            assert_eq!(result.line, expected, "shell {shell:?} input {input}");
            assert!(result.hold, "shell {shell:?} input {input}");
        }
    }
}

/// These start no session on this machine,
/// or have the option already.
#[test]
fn other_codex_lines_run_without_a_word() {
    let program: CompiledProgram = owner_rules();
    let cases: [&str; 12] = [
        "codex --no-daemon",
        "codex resume --no-daemon",
        "codex exec \"do it\"",
        "codex -m gpt exec \"do it\"",
        "codex --search exec it",
        "codex -c 'a = 1' login",
        "codex agents",
        "codex --version",
        "codex resume --help",
        "codex --remote unix:// resume",
        "codex --remote=unix://",
        "codex --cloud",
    ];
    for shell in shells() {
        for input in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            assert_eq!(result.line, input, "shell {shell:?} input {input}");
            assert!(result.warnings.is_empty(), "shell {shell:?} input {input}");
            assert!(!result.hold, "shell {shell:?} input {input}");
        }
    }
}

/// A warning for doing it right would teach a person to ignore it.
#[test]
fn sudo_atop_does_not_match_atop_without_sudo() {
    let program: CompiledProgram = owner_rules();
    for shell in shells() {
        let result: EvalResult = evaluate(&program, "sudo atop", shell, None);
        assert_eq!(result.line, "sudo atop");
        assert!(!result.hold);
        assert!(result.warnings.is_empty());
    }
}
