//! What:
//! What fish is told when a terminal opens.
//! Why:
//! fish runs these lines,
//! so nothing in a name or a value may turn into a command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('settling into a terminal', () => {});
//! ```

/// What:
/// The description of some commands.
/// Why:
/// One of them is hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command } from '@optique/core';
/// ```
use clap::Command;

/// What:
/// The functions under test.
/// Why:
/// They make the script,
/// the lines and the quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linesFor, quoted, scriptFor, Shell } from './settling_into_a_terminal.ts';
/// ```
use super::{
    Shell,
    lines_for,
    quoted,
    script_for,
};

/// What:
/// Where the installed command is,
/// and the parts of an answer.
/// Why:
/// The script names the one,
/// and the lines come from the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND } from '../places_on_this_computer/where_everything_is.ts';
/// import type { Answer, Variable } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::{
    places_on_this_computer::where_everything_is::COMMAND,
    speaking_with_the_service::questions_and_answers::{
        Answer,
        Variable,
    },
};

/// An answer for a terminal with these parts.
fn answer(
    names: &[&str],
    for_ssh: Option<&str>,
    programs: &[&str],
    by_folder: bool,
) -> Answer {
    let mut variables: Vec<Variable> = Vec::new();
    for name in names {
        variables.push(Variable {
            name: (*name).to_owned(),
            value: format!("standin-{name}"),
        });
    }
    return Answer::Shell {
        variables,
        for_ssh: for_ssh.map(str::to_owned),
        go_between: String::from("127.0.0.1:1"),
        by_folder,
        programs: programs
            .iter()
            .map(|one| return (*one).to_owned())
            .collect(),
    };
}

/// The script starts the installed command by its full path and nothing else by the same name.
/// The Tab key offers what can be typed and leaves out what is hidden.
#[test]
fn the_script_is_whole() {
    let commands = Command::new("secret")
        .subcommand(Command::new("set").about("Add one, without 'it'"))
        .subcommand(Command::new("service").hide(true));
    for shell in Shell::ALL {
        let script: String = script_for(shell, &commands);
        let start: String = format!("{COMMAND} init {} --for $", shell.name());
        assert!(script.contains(&start), "{shell:?}");
        assert!(!script.contains("'service'"), "{shell:?}");
    }
    assert!(script_for(Shell::Bash, &commands).ends_with("__secret_commands='set'\n"));
    assert!(script_for(Shell::Pwsh, &commands).ends_with("$global:__secret_commands=\"set\"\n"));
    let script: String = script_for(Shell::Fish, &commands);
    assert!(script.contains(r"--arguments 'set' --description 'Add one, without \'it\''"));
}

/// Stand-ins come with the settings that make programs use the service.
#[test]
fn stand_ins_bring_their_settings() {
    let lines = lines_for(Shell::Fish, answer(&["A"], None, &[], false)).expect("is for a shell");
    assert!(lines.contains(&String::from("__secret_put 'A' 'standin-A'")));
    assert!(lines.contains(&String::from(
        "__secret_put 'HTTPS_PROXY' 'http://127.0.0.1:1'"
    )));
    assert!(lines.contains(&String::from("__secret_put 'SECRET_SHELL' '1'")));
    assert!(
        !lines
            .iter()
            .any(|line| return line.contains("SSH_AUTH_SOCK"))
    );
    let pwsh_lines =
        lines_for(Shell::Pwsh, answer(&["A"], None, &[], false)).expect("is for a shell");
    assert!(pwsh_lines.contains(&String::from("__secret_put \"A\" \"standin-A\"")));
    assert!(pwsh_lines.contains(&String::from(
        "__secret_put \"HTTPS_PROXY\" \"http://127.0.0.1:1\""
    )));
    assert!(pwsh_lines.contains(&String::from("__secret_put \"SECRET_SHELL\" \"1\"")));
    assert!(
        !pwsh_lines
            .iter()
            .any(|line| return line.contains("SSH_AUTH_SOCK"))
    );
}

/// A key for SSH needs the settings as well.
#[test]
fn a_key_for_ssh_brings_its_place() {
    let lines =
        lines_for(Shell::Fish, answer(&[], Some("/run/x"), &[], false)).expect("is for a shell");
    assert!(lines.contains(&String::from("__secret_put 'SSH_AUTH_SOCK' '/run/x'")));
    let pwsh_lines =
        lines_for(Shell::Pwsh, answer(&[], Some("/run/x"), &[], false)).expect("is for a shell");
    assert!(pwsh_lines.contains(&String::from("__secret_put \"SSH_AUTH_SOCK\" \"/run/x\"")));
}

/// Where no rule gives a stand-in,
/// the connections of the terminal stay as they are.
/// Programs that need `secret run` are typed as usual all the same.
#[test]
fn nothing_changes_without_a_stand_in() {
    assert_eq!(
        lines_for(Shell::Fish, answer(&[], None, &[], false)),
        Ok(vec![])
    );
    for (shell, by_folder, program) in [
        (
            Shell::Fish,
            "set --global __secret_by_folder 1",
            "__secret_program '/usr/bin/restic'",
        ),
        (
            Shell::Bash,
            "__secret_by_folder=1",
            "__secret_program '/usr/bin/restic'",
        ),
        (
            Shell::Zsh,
            "__secret_by_folder=1",
            "__secret_program '/usr/bin/restic'",
        ),
        (
            Shell::Pwsh,
            "$global:__secret_by_folder = 1",
            "__secret_program \"/usr/bin/restic\"",
        ),
    ] {
        assert_eq!(
            lines_for(shell, answer(&[], None, &["/usr/bin/restic"], true)),
            Ok(vec![String::from(program), String::from(by_folder)])
        );
    }
}

/// Every sign stands for itself.
#[test]
fn nothing_in_a_text_is_a_command() {
    for (text, expected) in [
        ("plain", "'plain'"),
        ("", "''"),
        ("it's", r"'it\'s'"),
        (r"back\slash", r"'back\\slash'"),
        (r"\'; rm x #", r"'\\\'; rm x #'"),
        ("$HOME (id)\n*", "'$HOME (id)\n*'"),
    ] {
        assert_eq!(quoted(Shell::Fish, text), expected, "{text}");
    }
    for shell in [Shell::Bash, Shell::Zsh] {
        assert_eq!(quoted(shell, r"a\b $c"), r"'a\b $c'");
        assert_eq!(quoted(shell, "it's; x"), r"'it'\''s; x'");
    }
    for (text, expected) in [
        ("plain", "\"plain\""),
        ("", "\"\""),
        ("it's", "\"it's\""),
        (r"back\slash", r#""back\slash""#),
        (r"\'; rm x #", r#""\'; rm x #""#),
        ("$HOME (id)\n*", "\"`$HOME (id)`n*\""),
        ("a `b", "\"a ``b\""),
        ("a \"b\"", "\"a `\"b`\"\""),
        ("one\r\ntwo\t\u{e9}", "\"one`r`ntwo\t\u{e9}\""),
        (
            "\u{201c}a\u{201d}; b \u{201e}",
            "\"`\u{201c}a`\u{201d}; b `\u{201e}\"",
        ),
    ] {
        assert_eq!(quoted(Shell::Pwsh, text), expected, "{text}");
    }
}

/// Which `secret` starts is up to PATH,
/// and PATH is up to the person.
/// A function of that name would hide one that they put first.
/// A shell that is not on this computer is left out.
#[test]
fn the_name_of_the_command_stays_free() {
    let commands = Command::new("secret");
    for (shell, options, question) in [
        (
            Shell::Fish,
            vec!["--no-config"],
            "functions --query secret; and echo taken; or echo free",
        ),
        (
            Shell::Bash,
            vec!["--norc", "--noprofile"],
            "declare -F secret > /dev/null && echo taken || echo free",
        ),
        (
            Shell::Zsh,
            vec!["--no-rcs"],
            "(( ${+functions[secret]} )) && echo taken || echo free",
        ),
    ] {
        let steps: String = format!("{}\n{question}\n", script_for(shell, &commands));
        let started = std::process::Command::new(shell.name())
            .args(options)
            .args(["-c", &steps])
            .output();
        let Ok(output) = started else {
            continue;
        };
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "free\n",
            "{shell:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    super::pwsh_tests::the_name_of_the_command_is_free(&script_for(Shell::Pwsh, &commands));
}

/// The functions of each script set a variable,
/// let a program be typed as usual,
/// and put everything back afterwards.
/// A shell that is not on this computer is left out.
#[test]
fn a_shell_gives_everything_back() {
    let commands = Command::new("secret");
    for (shell, options) in [
        (Shell::Fish, vec!["--no-config"]),
        (Shell::Bash, vec!["--norc", "--noprofile"]),
        (Shell::Zsh, vec!["--no-rcs"]),
    ] {
        let steps: String = format!(
            "{}\n__secret_put KEEP {}\n__secret_put FRESH new\n__secret_program /usr/bin/printenv\necho \"[$KEEP][$FRESH]\"\n__secret_take_back\necho \"[$KEEP][$FRESH][$__secret_names]\"\n/usr/bin/printenv KEEP\n",
            script_for(shell, &commands),
            quoted(shell, "it's new")
        );
        let started = std::process::Command::new(shell.name())
            .args(options)
            .args(["-c", &steps])
            .env("KEEP", "it was")
            .output();
        let Ok(output) = started else {
            continue;
        };
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "[it's new][new]\n[it was][][]\nit was\n",
            "{shell:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    super::pwsh_tests::a_shell_gives_everything_back(&script_for(Shell::Pwsh, &commands));
}
