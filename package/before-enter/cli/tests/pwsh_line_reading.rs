//! What:
//! How rules read a PowerShell line and how PowerShell quotes a value.
//! Why:
//! A line that is not read with certainty must run as typed,
//! and a value must reach PowerShell as text and never as something it runs.

use monochromatic_empty_home as _;

mod common;

/// Import which shell a line belongs to.
/// What:
/// `Shell::Pwsh` names PowerShell 7 or newer.
/// Why:
/// These cases read and quote for PowerShell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// Import the function that reads a word back to its value.
/// What:
/// `decode_shell_word` removes the quotes of the shell that typed a word.
/// Why:
/// A quoted value has to come back exactly as it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeShellWord } from '@monochromatic-dev/before-enter/reading_shell_text/reading_a_quoted_word.ts';
/// ```
use before_enter::reading_shell_text::reading_a_quoted_word::decode_shell_word;

/// Import the function that writes a value as one shell word.
/// What:
/// `quote_value` quotes a value so the shell passes it on unchanged.
/// Why:
/// This is the quoting a PowerShell rule uses for a variable's value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { quoteValue } from '@monochromatic-dev/before-enter/reading_shell_text/writing_a_quoted_word.ts';
/// ```
use before_enter::reading_shell_text::writing_a_quoted_word::quote_value;

/// Import the function that parses one assignment word.
/// What:
/// `parse_assignment` reads `NAME=value` as the shell passes it.
/// Why:
/// An `env` argument for PowerShell is one quoted word,
/// and it has to parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseAssignment } from '@monochromatic-dev/before-enter/reading_shell_text/variable_assignments.ts';
/// ```
use before_enter::reading_shell_text::variable_assignments::parse_assignment;

/// A rule that rewrites `npm i` and holds any line with `rm`.
const RULES: &str = r#"{"rules":[{"name":"npm-to-pnpm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}},{"name":"hold-rm","when":"rm","hold":true}]}"#;

/// Commands inside subexpressions,
/// script blocks and pipelines are checked.
#[test]
fn powershell_commands_in_nested_code_are_rewritten() {
    let cases: [(&str, &str); 4] = [
        ("npm i", "pnpm i"),
        ("echo $(npm i)", "echo $(pnpm i)"),
        ("if ($true) { npm i }", "if ($true) { pnpm i }"),
        (
            "Get-Item . | ForEach-Object { npm i }",
            "Get-Item . | ForEach-Object { pnpm i }",
        ),
    ];
    for (line, expected) in cases {
        assert_eq!(
            common::evaluate_inline(&[("r.jsonc", RULES)], line, Shell::Pwsh, None).line,
            expected,
            "{line:?}"
        );
    }
}

/// A line read with doubt runs as typed and is never held or rewritten.
#[test]
fn a_line_that_cannot_be_read_with_certainty_runs_as_typed() {
    let rules = r#"{"rules":[{"name":"npm-to-pnpm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}},{"name":"hold-all","when":"","hold":true}]}"#;
    let lines: [&str; 9] = [
        "npm i \u{201c}a; npm x\u{201d}",
        "npm i 'a\u{2019}; npm x '",
        "npm i \"still open",
        "npm i $(still open",
        "npm i --% $x",
        "npm i @'\nbody\n'@",
        "npm i @{ a = 1 }",
        "npm i $a[0]",
        "npm i \"$(npm x)\"",
    ];
    for line in lines {
        let result = common::evaluate_inline(&[("r.jsonc", rules)], line, Shell::Pwsh, None);
        assert_eq!(result.line, line, "{line:?}");
        assert!(!result.hold, "{line:?}");
    }
}

/// `explain` says what holds for a PowerShell line and names a line it could not read.
#[test]
fn explain_tells_what_holds_for_powershell() {
    let output = common::run_cli(
        &["explain", "--shell=pwsh"],
        "npm i",
        &[("r.jsonc", RULES)],
        &[],
    );
    let text = common::stdout_text(&output);
    assert!(text.contains("final line: pnpm i"), "{text}");
    assert!(
        text.contains("PowerShell: rules read simple commands"),
        "{text}"
    );
    let unsure = common::run_cli(
        &["explain", "--shell=pwsh"],
        "npm i @{",
        &[("r.jsonc", RULES)],
        &[],
    );
    let unsure_text = common::stdout_text(&unsure);
    assert!(
        unsure_text.contains("could not be read with certainty"),
        "{unsure_text}"
    );
    assert!(
        unsure_text.contains("final line: npm i @{"),
        "{unsure_text}"
    );
}

/// Quotes,
/// a backtick,
/// a dollar sign,
/// a line break and non-ASCII text come back exactly.
#[test]
fn a_value_survives_powershell_quoting() {
    let values: [&str; 4] = [
        "a b $ c ` d ' e \" f \\ g",
        "line one\nline two\ttab",
        "é 日本語 😀",
        "$(touch pwned) `touch pwned`",
    ];
    for value in values {
        let quoted = quote_value(Shell::Pwsh, value);
        assert_eq!(decode_shell_word(Shell::Pwsh, &quoted), value, "{quoted:?}");
        let parsed =
            parse_assignment(Shell::Pwsh, &format!("VALUE={quoted}")).expect("assignment parses");
        assert_eq!(parsed.0, "VALUE");
        assert_eq!(parsed.1, value);
    }
    // PowerShell takes the typographic quotes for quotes too.
    assert_eq!(
        quote_value(Shell::Pwsh, "a\u{2019}; b \u{2018}\u{201a}\u{201b}\u{201d}"),
        "'a\u{2019}\u{2019}; b \u{2018}\u{2018}\u{201a}\u{201a}\u{201b}\u{201b}\u{201d}'"
    );
    assert_eq!(quote_value(Shell::Pwsh, "0"), "0");
    assert_eq!(quote_value(Shell::Pwsh, ""), "''");
    assert_eq!(decode_shell_word(Shell::Pwsh, "'a''b'"), "a'b");
    assert_eq!(decode_shell_word(Shell::Pwsh, "\"a`nb\""), "a\nb");
}
