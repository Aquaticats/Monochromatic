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
/// import { linesForFish, quotedForFish, scriptForFish } from './settling_into_a_terminal.ts';
/// ```
use super::{
    lines_for_fish,
    quoted_for_fish,
    script_for_fish,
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
    let script: String = script_for_fish(&commands);
    assert!(script.contains(&format!("{COMMAND} init fish --for $fish_pid | source")));
    assert!(script.contains(r"--arguments 'set' --description 'Add one, without \'it\''"));
    assert!(!script.contains("'service'"));
}

/// Stand-ins come with the settings that make programs use the service.
#[test]
fn stand_ins_bring_their_settings() {
    let lines = lines_for_fish(answer(&["A"], None, &[], false)).expect("is for a shell");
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
}

/// A key for SSH needs the settings as well.
#[test]
fn a_key_for_ssh_brings_its_place() {
    let lines = lines_for_fish(answer(&[], Some("/run/x"), &[], false)).expect("is for a shell");
    assert!(lines.contains(&String::from("__secret_put 'SSH_AUTH_SOCK' '/run/x'")));
}

/// Where no rule gives a stand-in,
/// the connections of the terminal stay as they are.
/// Programs that need `secret run` are typed as usual all the same.
#[test]
fn nothing_changes_without_a_stand_in() {
    assert_eq!(lines_for_fish(answer(&[], None, &[], false)), Ok(vec![]));
    assert_eq!(
        lines_for_fish(answer(&[], None, &["/usr/bin/restic"], true)),
        Ok(vec![
            String::from("__secret_program '/usr/bin/restic'"),
            String::from("set --global __secret_by_folder 1"),
        ])
    );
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
        assert_eq!(quoted_for_fish(text), expected, "{text}");
    }
}
