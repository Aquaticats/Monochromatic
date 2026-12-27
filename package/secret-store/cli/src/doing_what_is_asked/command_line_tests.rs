//! What:
//! Reading what was typed.
//! Why:
//! What belongs to a program that is started must not be taken for an option of this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the command line', () => {});
//! ```

/// What:
/// What the parser needs to be asked for its own mistakes.
/// Why:
/// It can look for contradictions in the description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike.
/// ```
use clap::{
    CommandFactory,
    Parser,
};

/// What:
/// The types under test.
/// Why:
/// Every test reads one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './command_line.ts';
/// ```
use super::{
    CommandLine,
    Typed,
};

/// The description of the commands has no contradictions in it.
#[test]
fn the_description_is_sound() {
    CommandLine::command().debug_assert();
}

/// Everything behind the program belongs to it,
/// also what looks like an option of this command.
#[test]
fn options_of_the_program_are_passed_on() {
    let line =
        CommandLine::try_parse_from(["secret", "run", "tool", "--help", "-x", "--", "--save"])
            .expect("is understood");
    let Typed::Run {
        program,
    } = line.command
    else {
        panic!("is another command");
    };
    assert_eq!(program, ["tool", "--help", "-x", "--", "--save"]);
}

/// Commands that need something say so.
#[test]
fn missing_parts_are_asked_for() {
    for line in [
        vec!["secret"],
        vec!["secret", "run"],
        vec!["secret", "set"],
        vec!["secret", "sets", "A"],
    ] {
        CommandLine::try_parse_from(line).expect_err("is not complete");
    }
}

/// `secret init` takes its two modes without a question,
/// and neither combines with the other or with a shell name.
#[test]
fn init_takes_every_shell_and_no_shell() {
    let every =
        CommandLine::try_parse_from(["secret", "init", "--every-shell"]).expect("is understood");
    match every.command {
        Typed::Init {
            shell,
            every_shell,
            no_shell,
            ..
        } => {
            assert!(shell.is_none());
            assert!(every_shell);
            assert!(!no_shell);
        }
        _ => panic!("is another command"),
    }
    let none =
        CommandLine::try_parse_from(["secret", "init", "--no-shell"]).expect("is understood");
    match none.command {
        Typed::Init {
            shell,
            every_shell,
            no_shell,
            ..
        } => {
            assert!(shell.is_none());
            assert!(!every_shell);
            assert!(no_shell);
        }
        _ => panic!("is another command"),
    }
    for line in [
        vec!["secret", "init", "--every-shell", "--no-shell"],
        vec!["secret", "init", "--every-shell", "fish"],
        vec!["secret", "init", "--no-shell", "bash"],
    ] {
        CommandLine::try_parse_from(line).expect_err("is refused");
    }
}

/// The help text is for whoever uses the command.
/// Comments for programmers must not get into it.
#[test]
fn the_help_has_no_notes_for_programmers() {
    let mut line = CommandLine::command();
    let mut texts: Vec<String> = vec![line.render_long_help().to_string()];
    for command in line.get_subcommands_mut() {
        texts.push(command.render_long_help().to_string());
    }
    for text in texts {
        for note in ["What:", "Why:", "pseudocode"] {
            assert!(!text.contains(note), "{text}");
        }
    }
}
