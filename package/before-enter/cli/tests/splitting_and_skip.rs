//! What:
//! How commands are split out of a line per shell,
//! what a rule sees,
//! and how unfinished lines and skips behave.
//! Why:
//! The tree-sitter grammars disagree about assignments,
//! redirections and errors,
//! and the design states what each shell does.

use monochromatic_empty_home as _;

mod common;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Finding commands in a line is different for each shell,
/// so the tests go through each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

fn rewrite_npm_rules() -> &'static str {
    return r#"{"rules":[{"name":"npm-to-pnpm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
}

/// They run like any other command.
#[test]
fn commands_inside_substitutions_loops_and_conditions_are_checked() {
    for shell in [Shell::Bash, Shell::Zsh] {
        assert_eq!(
            common::evaluate_inline(
                &[("r.jsonc", rewrite_npm_rules())],
                "echo $(npm i)",
                shell,
                None
            )
            .line,
            "echo $(pnpm i)"
        );
        assert_eq!(
            common::evaluate_inline(
                &[("r.jsonc", rewrite_npm_rules())],
                "echo \"$(npm i)\"",
                shell,
                None
            )
            .line,
            "echo \"$(pnpm i)\""
        );
        assert_eq!(
            common::evaluate_inline(
                &[("r.jsonc", rewrite_npm_rules())],
                "for x in a; do npm i; done",
                shell,
                None
            )
            .line,
            "for x in a; do pnpm i; done"
        );
        assert_eq!(
            common::evaluate_inline(
                &[("r.jsonc", rewrite_npm_rules())],
                "if true; then npm i; fi",
                shell,
                None
            )
            .line,
            "if true; then pnpm i; fi"
        );
    }
    assert_eq!(
        common::evaluate_inline(
            &[("r.jsonc", rewrite_npm_rules())],
            "echo (npm i)",
            Shell::Fish,
            None
        )
        .line,
        "echo (pnpm i)"
    );
    assert_eq!(
        common::evaluate_inline(
            &[("r.jsonc", rewrite_npm_rules())],
            "for x in a; npm i; end",
            Shell::Fish,
            None
        )
        .line,
        "for x in a; pnpm i; end"
    );
    assert_eq!(
        common::evaluate_inline(
            &[("r.jsonc", rewrite_npm_rules())],
            "if true; npm i; end",
            Shell::Fish,
            None
        )
        .line,
        "if true; pnpm i; end"
    );
}

/// A line that is only partly understood can still hold the command a rule is there for.
#[test]
fn a_grammar_error_still_uses_the_commands_it_found() {
    assert_eq!(
        common::evaluate_inline(
            &[("r.jsonc", rewrite_npm_rules())],
            "while true; do npm i",
            Shell::Bash,
            None
        )
        .line,
        "while true; do pnpm i"
    );
}

/// A commit message about `rm -rf` runs nothing.
#[test]
fn quoted_text_is_not_a_separate_command() {
    let rules = r#"{"rules":[{"name":"npm","when":{"concat":["^npm","(?:\\s|$)"]},"rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let line = "echo \"npm i; rm x\"";
        assert_eq!(
            common::evaluate_inline(&[("r.jsonc", rules)], line, shell, None).line,
            line
        );
    }
}

/// It is data for the command above it.
#[test]
fn a_here_document_body_is_not_a_command() {
    // fish has no here-documents: it refuses `cat <<EOF` as a mistake.
    for shell in [Shell::Bash, Shell::Zsh] {
        let line = "cat <<EOF\nnpm i\nEOF";
        assert_eq!(
            common::evaluate_inline(&[("r.jsonc", rewrite_npm_rules())], line, shell, None).line,
            line,
            "shell {shell:?}"
        );
    }
}

/// A pattern such as `^git` should fit however the command is dressed up.
#[test]
fn command_text_starts_at_the_command_name_and_ends_before_redirection() {
    let rules = r#"{"rules":[{"name":"force-with-lease","when":"^git push(?:\\s|$)","rewrite":{"replace":"--force","with":"--force-with-lease"}}]}"#;
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let result = common::evaluate_inline(
            &[("r.jsonc", rules)],
            "FOO=1 git push --force 2> err",
            shell,
            None,
        );
        assert_eq!(
            result.line, "FOO=1 git push --force-with-lease 2> err",
            "shell {shell:?}"
        );
        let redirected =
            common::evaluate_inline(&[("r.jsonc", rules)], "git push --force > out", shell, None);
        assert_eq!(
            redirected.line, "git push --force-with-lease > out",
            "shell {shell:?}"
        );
    }
}

/// What was typed stays in front and what follows stays behind,
/// so the rest of the line means the same.
#[test]
fn env_is_written_after_typed_assignments_and_preserves_redirection() {
    let rules = r#"{"rules":[{"name":"set-bar","when":"^git push(?:\\s|$)","env":{"BAR":"2"}}]}"#;
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let result =
            common::evaluate_inline(&[("r.jsonc", rules)], "FOO=1 git push > out", shell, None);
        assert_eq!(result.line, "FOO=1 BAR=2 git push > out", "shell {shell:?}");
    }
}

/// In front of sudo a variable is dropped,
/// and between its options it would be taken for a value.
#[test]
fn env_after_sudo_goes_behind_its_options() {
    let rules =
        r#"{"rules":[{"name":"set-columns","when":"^sudo(?:\\s|$)","env":{"COLUMNS":"0"}}]}"#;
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        assert_eq!(
            common::evaluate_inline(&[("r.jsonc", rules)], "sudo -E pacman -Syu", shell, None).line,
            "sudo -E COLUMNS=0 pacman -Syu",
            "shell {shell:?}"
        );
        assert_eq!(
            common::evaluate_inline(
                &[("r.jsonc", rules)],
                "sudo -u bob pacman -Syu",
                shell,
                None
            )
            .line,
            "sudo -u bob COLUMNS=0 pacman -Syu",
            "shell {shell:?}"
        );
    }
}

/// There it reaches the command,
/// whatever is exported outside.
#[test]
fn a_condition_sees_a_variable_written_behind_sudo() {
    let rules = r#"{"rules":[{"name":"set-columns","when":"^sudo pacman(?:\\s|$)","env":{"COLUMNS":"0"}},{"name":"sees-columns","when":{"env":"COLUMNS","matches":"^0$"},"rewrite":{"replace":"^sudo","with":"sudo -E"}}]}"#;
    let result =
        common::evaluate_inline(&[("r.jsonc", rules)], "sudo pacman -Syu", Shell::Bash, None);
    assert_eq!(result.line, "sudo -E COLUMNS=0 pacman -Syu");
}

/// It is meant for the one command it stands in front of.
#[test]
fn before_enter_off_skips_its_command_and_line_rules_but_not_other_commands() {
    let rules = r#"{"rules":[{"name":"npm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}},{"name":"git","when":"^git push(?:\\s|$)","rewrite":{"replace":"--force","with":"--force-with-lease"}},{"name":"whole-line","on":"line","when":"git","warn":"line rule ran","hold":true}]}"#;
    let skipped = common::evaluate_inline(
        &[("r.jsonc", rules)],
        "BEFORE_ENTER=off git push --force; npm i",
        Shell::Bash,
        None,
    );
    assert_eq!(skipped.line, "BEFORE_ENTER=off git push --force; pnpm i");
    assert!(!skipped.hold, "line rule should be skipped");
    assert!(skipped.warnings.is_empty());
}

/// It was checked when it was typed,
/// and a second warning would be confusing.
#[test]
fn a_command_earlier_than_the_new_line_is_not_checked_again() {
    let rules = rewrite_npm_rules();
    let line = "npm i\necho hi";
    let floor = line.find('\n').map(|index| return index + 1);
    for shell in [Shell::Bash, Shell::Zsh] {
        assert_eq!(
            common::evaluate_inline(&[("r.jsonc", rules)], line, shell, floor).line,
            line
        );
    }
}

/// The shell has the earlier lines already and would not take a change to them.
#[test]
fn an_unfinished_bash_or_zsh_command_changes_only_its_new_line() {
    let rules = r#"{"rules":[{"name":"lease","when":"^npm(?:\\s|$)","rewrite":{"replace":"--force","with":"--force-with-lease"}}]}"#;
    let line = "npm i \\\n--force";
    let floor = line.find('\n').map(|index| return index + 1);
    for shell in [Shell::Bash, Shell::Zsh] {
        let result = common::evaluate_inline(&[("r.jsonc", rules)], line, shell, floor);
        assert!(
            result.line.starts_with("npm i \\\n"),
            "shell {shell:?} line {:?}",
            result.line
        );
        assert!(
            result.line.ends_with("--force-with-lease"),
            "shell {shell:?} line {:?}",
            result.line
        );
    }
    let anchored = r#"{"rules":[{"name":"npm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
    for shell in [Shell::Bash, Shell::Zsh] {
        let result = common::evaluate_inline(&[("r.jsonc", anchored)], line, shell, floor);
        assert_eq!(result.line, line, "shell {shell:?}");
    }
}

/// A quote or a bracket that is still open is the usual reason why a command goes on in the next line.
#[test]
fn a_line_that_is_not_finished_is_checked_like_any_other() {
    let rules = r#"{"rules":[{"name":"seen","when":"^(git|echo|date)","warn":"seen"}]}"#;
    let lines: [(Shell, &str); 9] = [
        (Shell::Zsh, "git commit -m \"a"),
        (Shell::Zsh, "git commit -m 'a"),
        (Shell::Zsh, "echo $(date"),
        (Shell::Zsh, "echo `date"),
        (Shell::Zsh, "echo <(date"),
        (Shell::Bash, "git commit -m \"a"),
        (Shell::Bash, "echo $(date"),
        (Shell::Bash, "echo `date"),
        (Shell::Fish, "echo a\\"),
    ];
    for (shell, line) in lines {
        let result = common::evaluate_inline(&[("r.jsonc", rules)], line, shell, None);
        assert_eq!(result.line, line, "shell {shell:?}");
        assert!(!result.warnings.is_empty(), "shell {shell:?} line {line:?}");
    }
}

/// A variable in front of them would be another statement,
/// an error,
/// or stay in the shell for good.
#[test]
fn a_line_without_a_command_gets_no_variables() {
    let rules = r#"{"rules":[{"name":"all","when":"","env":{"P":"1","Q":null}}]}"#;
    for shell in [Shell::Bash, Shell::Zsh] {
        for line in [
            "FOO=1",
            "((1))",
            "[[ -n $x ]]",
            "export FOO=1",
            "unset FOO",
            "declare -i n=1",
        ] {
            assert_eq!(
                common::evaluate_inline(&[("r.jsonc", rules)], line, shell, None).line,
                line,
                "shell {shell:?}"
            );
        }
    }
}

/// A person who writes a rule for `export` thinks of it as a command.
#[test]
fn export_and_unset_are_found_between_other_commands() {
    let rules = r#"{"rules":[{"name":"words","when":"^(export|unset) SECRET","warn":"seen"}]}"#;
    for shell in [Shell::Bash, Shell::Zsh] {
        for line in ["cd /tmp && export SECRET=1", "true; unset SECRET; true"] {
            let result = common::evaluate_inline(&[("r.jsonc", rules)], line, shell, None);
            assert!(!result.warnings.is_empty(), "shell {shell:?} line {line:?}");
        }
    }
}

/// `sudo -e` edits files and `sudo -l` lists what is allowed,
/// so a variable would be taken for a file or a command.
#[test]
fn sudo_gets_a_variable_only_where_it_starts_a_command() {
    let rules = r#"{"rules":[{"name":"columns","when":"^sudo","env":{"COLUMNS":"0"}}]}"#;
    let lines: [(&str, &str); 6] = [
        ("sudo -e file", "sudo -e file"),
        ("sudo --edit file", "sudo --edit file"),
        ("sudo -nl pacman", "sudo -nl pacman"),
        ("sudo -r role pacman", "sudo -r role COLUMNS=0 pacman"),
        ("sudo --type t pacman", "sudo --type t COLUMNS=0 pacman"),
        ("sudo -k pacman", "sudo -k COLUMNS=0 pacman"),
    ];
    for (line, expected) in lines {
        assert_eq!(
            common::evaluate_inline(&[("r.jsonc", rules)], line, Shell::Bash, None).line,
            expected
        );
    }
}

/// The line end in front of the new line is text that a pattern can match,
/// and a change that leaves it as it was is possible.
#[test]
fn a_rewrite_may_begin_at_the_line_end_before_the_new_line() {
    let rules = r#"{"rules":[{"name":"lease","when":"^git","rewrite":{"replace":"(\\s)--force$","with":"${match[1]}--force-with-lease"}}]}"#;
    let line = "git push \\\n--force";
    let floor = line.find('\n').map(|index| return index + 1);
    assert_eq!(
        common::evaluate_inline(&[("r.jsonc", rules)], line, Shell::Bash, floor).line,
        "git push \\\n--force-with-lease"
    );
}
