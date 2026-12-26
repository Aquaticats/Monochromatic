//! What:
//! `secret init`.
//! Why:
//! With one line in the settings of a shell every new terminal has stand-ins,
//! and programs are typed as usual.
//! The line does more than setting variables once.
//! It brings a small script that notices changed rules and other folders,
//! as `mise activate` does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function scriptForFish(commands: Command[]): string; function settleIntoFish(shell: number): number;
//! ```

/// What:
/// The description of everything that can be typed.
/// Why:
/// The Tab key offers the same commands with the same words as the help text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Command } from '@optique/core';
/// ```
use clap::Command;

/// What:
/// Writes a line of the answer.
/// Why:
/// fish reads these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::say;

/// What:
/// Asking the service,
/// and what a shell with stand-ins needs.
/// Why:
/// A terminal gets the same as a `secret shell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askTheService, unexpected } from './asking_the_service.ts';
/// import { settingsOfAShell, thisFolder } from './starting_a_shell.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_the_service::{
        ask_the_service,
        unexpected,
    },
    starting_a_shell::{
        settings_of_a_shell,
        this_folder,
    },
};

/// What:
/// The question,
/// its answer and one variable.
/// Why:
/// The answer is turned into lines for fish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question, Variable } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
    Variable,
};

/// What:
/// The script for fish.
/// `include_str!` puts the file into the program while it is built.
/// Why:
/// As a file of its own an editor and fish itself can check it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import FOR_FISH from './texts/for_fish.fish' with { type: 'text' };
/// ```
const FOR_FISH: &str = include_str!("texts/for_fish.fish");

/// What:
/// Everything that fish reads when a terminal opens.
/// Why:
/// The commands for the Tab key are added here,
/// so a new one cannot be forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptForFish(commands: Command): string
/// ```
pub fn script_for_fish(commands: &Command) -> String {
    let mut script: String = String::from(FOR_FISH);
    for command in commands.get_subcommands() {
        if command.is_hide_set() {
            continue;
        }
        let about: String = match command.get_about() {
            Some(words) => words.to_string(),
            None => String::new(),
        };
        script.push_str(&format!(
            "complete --command secret --condition __fish_use_subcommand --arguments {} --description {}\n",
            quoted_for_fish(command.get_name()),
            quoted_for_fish(&about)
        ));
    }
    return script;
}

/// What:
/// Prints the lines that give the terminal with this shell what the rules say.
/// Why:
/// Nothing is printed when something is wrong.
/// The terminal is then an ordinary one,
/// and a message says why.
/// A connection that already leads through something of the person stays as it is,
/// because this happens without anybody asking for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settleIntoFish(shell: number): Promise<number>
/// ```
pub fn settle_into_fish(shell: u32) -> Result<i32, String> {
    for name in ["HTTPS_PROXY", "https_proxy"] {
        if let Some(own) = std::env::var_os(name)
            && !own.is_empty()
        {
            return Err(format!(
                "this terminal has no stand-ins, because your own setting {name}={} leads its connections elsewhere; to use the service all the same, type: secret shell",
                own.display()
            ));
        }
    }
    let answer: Answer = ask_the_service(&Question::ForThisShell {
        process: Some(shell),
        folder: this_folder()?,
    })?;
    for line in lines_for_fish(answer)? {
        say(&line);
    }
    return Ok(0);
}

/// What:
/// Turns the answer of the service into lines for fish.
/// Why:
/// Without a stand-in the connections of this terminal need not go through the service,
/// so nothing about them is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesForFish(answer: Answer): string[]
/// ```
fn lines_for_fish(answer: Answer) -> Result<Vec<String>, String> {
    let Answer::Shell {
        variables,
        for_ssh,
        go_between,
        by_folder,
        programs,
    } = answer
    else {
        return Err(unexpected(&answer));
    };
    let mut lines: Vec<String> = Vec::new();
    if !variables.is_empty() || for_ssh.is_some() {
        let mut all: Vec<Variable> = settings_of_a_shell(&go_between, for_ssh);
        all.extend(variables);
        for one in all {
            lines.push(format!(
                "__secret_put {} {}",
                quoted_for_fish(&one.name),
                quoted_for_fish(&one.value)
            ));
        }
    }
    for path in programs {
        lines.push(format!("__secret_program {}", quoted_for_fish(&path)));
    }
    if by_folder {
        lines.push(String::from("set --global __secret_by_folder 1"));
    }
    return Ok(lines);
}

/// What:
/// A text in the form in which fish takes every sign for itself.
/// Why:
/// Between single quotes only the quote and the backslash mean something to fish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quotedForFish = (text: string) => `'${text.replace(/[\\']/g, sign => `\\${sign}`)}'`;
/// ```
fn quoted_for_fish(text: &str) -> String {
    let mut quoted: String = String::from("'");
    for sign in text.chars() {
        if sign == '\'' || sign == '\\' {
            quoted.push('\\');
        }
        quoted.push(sign);
    }
    quoted.push('\'');
    return quoted;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settling_into_a_terminal.unit.test.ts
/// ```
#[cfg(test)]
#[path = "settling_into_a_terminal_tests.rs"]
mod tests;
