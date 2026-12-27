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
//! function scriptFor(shell: Shell, commands: Command[]): string; function settleInto(shell: Shell, process: number): number;
//! ```

/// What:
/// A text of the system that belongs to this program.
/// Its sibling `String` holds only readable text.
/// Why:
/// A variable of the terminal can hold a path that is no readable text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every text is a string.
/// ```
use std::ffi::OsString;

/// What:
/// The description of everything that can be typed,
/// and words to choose from.
/// Why:
/// The Tab key offers the same commands with the same words as the help text.
/// The shells are such words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Command } from '@optique/core';
/// ```
use clap::{
    Command,
    ValueEnum,
};

/// What:
/// Writes a line of the answer.
/// Why:
/// The shell reads these lines.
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
/// The name of the variable that names settings to Podman.
/// Why:
/// A terminal may already name some of its own,
/// and those stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SETTINGS_OF_PODMAN } from '../starting_programs/settings_for_programs.ts';
/// ```
use crate::starting_programs::settings_for_programs::SETTINGS_OF_PODMAN;

/// What:
/// The question,
/// its answer and one variable.
/// Why:
/// The answer is turned into lines for a shell.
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
/// The shells that `secret init` knows.
/// Why:
/// Each needs a script in its own language.
/// Any other shell can use `secret shell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shell = 'fish' | 'bash' | 'zsh' | 'pwsh';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum Shell {
    /// <https://fishshell.com>
    Fish,
    /// <https://www.gnu.org/software/bash>
    Bash,
    /// <https://www.zsh.org>
    Zsh,
    /// <https://github.com/PowerShell/PowerShell>
    Pwsh,
}

/// What:
/// The names of the shells and their scripts.
/// Why:
/// Everything else about them is the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRIPTS: Record<Shell, string> = { /* ... */ };
/// ```
impl Shell {
    /// All of them,
    /// in the order in which they are offered.
    pub const ALL: [Shell; 4] = [Shell::Fish, Shell::Bash, Shell::Zsh, Shell::Pwsh];

    /// The name of its program.
    pub fn name(self) -> &'static str {
        return match self {
            Shell::Fish => "fish",
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Pwsh => "pwsh",
        };
    }

    /// What:
    /// The script that it reads.
    /// `include_str!` puts the file into the program while it is built.
    /// Why:
    /// As a file of its own an editor and the shell itself can check it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import FOR_FISH from './texts/for_fish.fish' with { type: 'text' };
    /// ```
    fn script(self) -> &'static str {
        return match self {
            Shell::Fish => include_str!("texts/for_fish.fish"),
            Shell::Bash => include_str!("texts/for_bash.bash"),
            Shell::Zsh => include_str!("texts/for_zsh.zsh"),
            Shell::Pwsh => include_str!("texts/for_pwsh.ps1"),
        };
    }
}

/// What:
/// Everything that a shell reads when a terminal opens.
/// Why:
/// The commands for the Tab key are added here,
/// so a new one cannot be forgotten.
/// Only fish shows what each of them does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptFor(shell: Shell, commands: Command): string
/// ```
pub fn script_for(
    shell: Shell,
    commands: &Command,
) -> String {
    let mut script: String = String::from(shell.script());
    let mut names: Vec<&str> = Vec::new();
    for command in commands.get_subcommands() {
        if command.is_hide_set() {
            continue;
        }
        names.push(command.get_name());
        if shell != Shell::Fish {
            continue;
        }
        let about: String = match command.get_about() {
            Some(words) => words.to_string(),
            None => String::new(),
        };
        script.push_str(&format!(
            "complete --command secret --condition __fish_use_subcommand --arguments {} --description {}\n",
            quoted(shell, command.get_name()),
            quoted(shell, &about)
        ));
    }
    if shell != Shell::Fish {
        // PowerShell reads a variable only with a dollar sign in front of its name.
        let variable: &str = match shell {
            Shell::Pwsh => "$global:__secret_commands",
            Shell::Fish | Shell::Bash | Shell::Zsh => "__secret_commands",
        };
        script.push_str(&format!("{variable}={}\n", quoted(shell, &names.join(" "))));
    }
    return script;
}

/// What:
/// Prints the lines that give a terminal what the rules say.
/// `process` is the number of its shell.
/// Why:
/// Nothing is printed when something is wrong.
/// The terminal is then an ordinary one,
/// and a message says why.
/// A connection that already leads through something of the person stays as it is,
/// because this happens without anybody asking for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settleInto(shell: Shell, process: number): Promise<number>
/// ```
pub fn settle_into(
    shell: Shell,
    process: u32,
) -> Result<i32, String> {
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
        process: Some(process),
        folder: this_folder()?,
    })?;
    for line in lines_for(shell, answer)? {
        say(&line);
    }
    return Ok(0);
}

/// What:
/// Turns the answer of the service into lines for a shell.
/// Why:
/// Without a stand-in the connections of this terminal need not go through the service,
/// so nothing about them is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesFor(shell: Shell, answer: Answer): string[]
/// ```
fn lines_for(
    shell: Shell,
    answer: Answer,
) -> Result<Vec<String>, String> {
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
        // The script has put everything back before it asks, so this is the person's own.
        let settings_of_podman: Option<OsString> = std::env::var_os(SETTINGS_OF_PODMAN);
        let mut all: Vec<Variable> =
            settings_of_a_shell(&go_between, for_ssh, settings_of_podman.as_deref());
        all.extend(variables);
        for one in all {
            lines.push(format!(
                "__secret_put {} {}",
                quoted(shell, &one.name),
                quoted(shell, &one.value)
            ));
        }
    }
    for path in programs {
        lines.push(format!("__secret_program {}", quoted(shell, &path)));
    }
    if by_folder {
        lines.push(String::from(match shell {
            Shell::Fish => "set --global __secret_by_folder 1",
            Shell::Bash | Shell::Zsh => "__secret_by_folder=1",
            Shell::Pwsh => "$global:__secret_by_folder = 1",
        }));
    }
    return Ok(lines);
}

/// What:
/// A text in the form in which a shell takes every sign for itself.
/// Why:
/// Between single quotes only the quote and the backslash mean something to fish.
/// In bash and zsh only the quote does,
/// and it cannot stand between them at all.
/// PowerShell takes a text between double quotes,
/// where a backtick,
/// a dollar sign and a double quote mean something,
/// and a line break is written as an escape so one value stays on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quoted = (shell: Shell, text: string) => shell === 'pwsh' ? `"${escapePowerShell(text)}"` : `'${text.replaceAll("'", shell === 'fish' ? "\\'" : "'\\''")}'`;
/// ```
fn quoted(
    shell: Shell,
    text: &str,
) -> String {
    let safe: String = match shell {
        Shell::Fish => text.replace('\\', r"\\").replace('\'', r"\'"),
        Shell::Bash | Shell::Zsh => text.replace('\'', r"'\''"),
        // PowerShell ends line breaks and carriage returns with an escape of its own.
        // A line break would otherwise be taken as two lines by the program that prints the lines.
        Shell::Pwsh => escape_powershell(text),
    };
    // PowerShell reads a double-quoted text,
    // and the other shells read a single-quoted one.
    return match shell {
        Shell::Pwsh => format!("\"{safe}\""),
        Shell::Fish | Shell::Bash | Shell::Zsh => format!("'{safe}'"),
    };
}

/// What:
/// A text with every sign PowerShell would act on escaped.
/// Why:
/// Between double quotes PowerShell takes a backtick,
/// a dollar sign and a double quote for itself,
/// and a line break would end the line the text travels on.
/// The sign escapes are concatenated instead of written as escape codes,
/// because two of them in a row would turn one into the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapePowerShell(text: string): string {
///   return text.replaceAll('`', '`' + '`').replaceAll('$', '`' + '$').replaceAll('"', '`' + '"').replaceAll('\n', '`' + 'n').replaceAll('\r', '`' + 'r');
/// }
/// ```
fn escape_powershell(text: &str) -> String {
    // The first replacement puts an escaped backtick before any later escape's backtick.
    let with_backticks: String = text.replace('`', "``");
    // What: replaces each dollar sign with an escaped one (siblings: `+` and `/` are plain text).
    // Why: between double quotes PowerShell would start a variable name there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withBackticks.replaceAll('$', '`$')
    // ```
    let with_dollars: String = with_backticks.replace('$', "`$");
    // What: replaces each double quote with an escaped one.
    // Why: a bare double quote would end the number's quoted text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withDollars.replaceAll('"', '`"')
    // ```
    let with_quotes: String = with_dollars.replace('"', "`\"");
    // What: replaces each line break with PowerShell's escape for it.
    // Why: the program that prints the lines splits its output at line breaks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withQuotes.replaceAll('\n', '`n')
    // ```
    let with_newlines: String = with_quotes.replace('\n', "`n");
    // What: replaces each carriage return with PowerShell's escape for it.
    // Why: PowerShell takes a lone carriage return as the end of a line too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withNewlines.replaceAll('\r', '`r')
    // ```
    return with_newlines.replace('\r', "`r");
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

/// What:
/// The tests that type into a real PowerShell on a pseudo-terminal.
/// Why:
/// They need a terminal of their own and a fixture beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settling_into_a_terminal_pwsh.unit.test.ts
/// ```
#[cfg(test)]
#[path = "settling_into_a_terminal_pwsh_tests.rs"]
mod pwsh_tests;
