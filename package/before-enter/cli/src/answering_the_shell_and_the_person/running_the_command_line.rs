//! What:
//! Runs `init`,
//! `check`,
//! `explain`,
//! `info` and `post-notification`.
//! Why:
//! This is the only place that knows the order of things:
//! read the line,
//! read the rules,
//! apply them,
//! answer.
//!
//! From a shell:
//! ```sh
//! before-enter init fish
//! before-enter check --shell=fish < line
//! before-enter explain --shell=fish < line
//! before-enter info
//! before-enter post-notification -- title body    # what `check` starts by itself
//! ```

/// Import the text that the operating system hands over.
/// What:
/// `OsString` holds an argument exactly as Linux passes it.
/// Why:
/// Arguments are passed on exactly as they came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.argv`.
/// ```
use std::ffi::OsString;

/// Import the command line parser.
/// What:
/// `Parser` makes the options out of a type when the program is built.
/// Why:
/// The help text and the checks come from one description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from '@optique/run';
/// ```
use clap::Parser;

/// Import the choice between commands.
/// What:
/// `Subcommand` turns an enum into the words a person types.
/// Why:
/// Printing a hook,
/// checking a line and explaining one are jobs of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command } from '@optique/core/primitives';
/// ```
use clap::Subcommand;

/// What:
/// Which shell a line belongs to.
/// Why:
/// `explain` and `init` take one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that posts one desktop notification and ends.
/// Why:
/// The process that `check` starts to post does this and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { postNotification } from './desktop_notification.ts';
/// ```
use crate::answering_the_shell_and_the_person::desktop_notification::post_notification;

/// What:
/// The word that asks this program to post a notification.
/// Why:
/// The command line is told the word that the side which starts the process uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { POST_NOTIFICATION_COMMAND } from './desktop_notification.ts';
/// ```
use crate::answering_the_shell_and_the_person::desktop_notification::POST_NOTIFICATION_COMMAND;

/// What:
/// A function that gives the hook of a shell.
/// Why:
/// `init SHELL` prints this and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookText } from './hook_text_for_each_shell.ts';
/// ```
use crate::answering_the_shell_and_the_person::hook_text_for_each_shell::{
    hook_text,
    hook_text_without_a_prompt,
};

/// What:
/// The start line of the shells and the offer when no shell has it.
/// Why:
/// `init` without a shell and the commands of a person change the start files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyShell, noShell, offerToEveryShell, offerWhenAPersonUsesACommand } from './offering_the_start_line.ts';
/// ```
use crate::answering_the_shell_and_the_person::offering_the_start_line::{
    every_shell,
    no_shell,
    offer_to_every_shell,
    offer_when_a_person_uses_a_command,
};

/// What:
/// A function that writes the answer to standard output.
/// Why:
/// Whatever command ran ends in the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printAnswer } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::print_answer;

/// What:
/// Checks one line and explains what the rules did with it.
/// Why:
/// These commands are the work that the parser hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TypedLine, check, explain, isSwitchedOff, say } from './checking_and_explaining_a_line.ts';
/// ```
use crate::answering_the_shell_and_the_person::checking_and_explaining_a_line::{
    TypedLine,
    check,
    explain,
    is_switched_off,
    say,
};

/// What:
/// A function that writes where the rules are and what is in them.
/// Why:
/// `info` prints this and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { infoText } from './telling_where_the_rules_are.ts';
/// ```
use crate::answering_the_shell_and_the_person::telling_where_the_rules_are::info_text;

/// What:
/// The whole command line.
/// `#[derive(Parser)]` writes the code that reads it,
/// and `#[command(...)]` gives the texts for `--help`.
/// Why:
/// The texts are given there because `clap` would otherwise print these comments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandLine = or(command('init', init), command('check', typedLine), command('explain', typedLine), command('info', info));
/// ```
#[derive(Parser)]
#[command(
    name = "before-enter",
    version,
    about = "Checks a typed command line against rules before it runs: warns, holds or rewrites it.",
    long_about = None,
    after_help = "Rules are read from the .jsonc files in ${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/before-enter/.\n`before-enter info` shows that folder and what is in it.",
    arg_required_else_help = true
)]
struct CommandLine {
    /// What to do.
    #[command(subcommand)]
    task: Task,
}

/// What:
/// The things this program can be asked to do.
/// Why:
/// A shell asks for the first when it starts and for the second at every Enter;
/// `explain` and `info` are for a person who wonders why a line was changed or where the rules are,
/// and the last is what `check` asks of a second process.
#[derive(Subcommand)]
enum Task {
    /// Choose the shells that get the hook in every new terminal,
    /// or print the hook for one shell.
    #[command(
        about = "Chooses the shells that get the hook, or prints the hook for one shell",
        long_about = None
    )]
    Init {
        /// The shell to print it for.
        #[arg(
            value_name = "shell",
            hide_possible_values = true,
            help = "Shell to print the hook for: bash, zsh, fish or pwsh",
            long_help = None
        )]
        shell: Option<Shell>,
        /// Put the line into every shell without a question.
        #[arg(long, conflicts_with_all = ["shell", "no_shell"])]
        every_shell: bool,
        /// Take every line out of every start file.
        #[arg(long, conflicts_with_all = ["shell", "every_shell"])]
        no_shell: bool,
        /// Print the hook for a shell that is started for one command.
        #[arg(
            long,
            requires = "shell",
            help = "Print the hook for commands that run without a prompt, such as bash -c",
            long_help = None
        )]
        without_a_prompt: bool,
    },
    /// Check a line and answer in the layout a hook reads.
    #[command(
        about = "Reads the typed line on standard input and prints run or hold, the messages and the line to use",
        long_about = None
    )]
    Check(
        /// Which line,
        /// and where it was typed.
        TypedLine,
    ),
    /// Check a line and answer in words.
    #[command(
        about = "Reads a typed line the same way and prints which rules matched and what each did",
        long_about = None
    )]
    Explain {
        /// The shell the line runs in.
        #[arg(
            long,
            value_name = "shell",
            hide_possible_values = true,
            help = "Shell the line runs in: bash, zsh, fish or pwsh",
            long_help = None
        )]
        shell: Shell,
    },
    /// Say where the rules are.
    #[command(
        about = "Prints where the rule folder is, how many rules there are and which are in each file",
        long_about = None
    )]
    Info,
    /// Post one warning as a desktop notification.
    /// `check` starts this in a process of its own,
    /// so the help does not list it.
    #[command(name = POST_NOTIFICATION_COMMAND, hide = true)]
    PostNotification {
        /// The bold line.
        title: String,
        /// The text under it.
        body: String,
    },
}

/// What:
/// Does what the command line asks for and gives the exit code.
/// Why:
/// A hook runs the line as typed at any code but 0,
/// so a failure here never keeps a person from working.
pub fn run_cli(arguments: Vec<OsString>) -> i32 {
    // What:
    // `parse_from` reads the arguments.
    // For `--help` or a wrong option it prints the text and ends the program by itself.
    // Why:
    // Everything behind this line has options that are known to be right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { task } = run(commandLine);
    // ```
    let program_arguments: Vec<OsString> = arguments.get(1..).unwrap_or_default().to_vec();
    let task: Task = CommandLine::parse_from(arguments).task;
    if let Err(problem) = offer_when_a_person_uses_a_command(&program_arguments) {
        say(&format!("before-enter: {problem}"));
    }
    let answer: Result<String, String> = match task {
        Task::Init {
            shell: Some(shell),
            without_a_prompt: true,
            ..
        } => Ok(String::from(hook_text_without_a_prompt(shell))),
        Task::Init {
            shell: Some(shell),
            ..
        } => Ok(hook_text(shell)),
        Task::Init {
            shell: None,
            every_shell: true,
            ..
        } => return finish_code(every_shell()),
        Task::Init {
            shell: None,
            no_shell: true,
            ..
        } => return finish_code(no_shell()),
        Task::Init {
            shell: None,
            ..
        } => return finish_code(offer_to_every_shell()),
        Task::Check(typed) => check(&typed),
        Task::Explain {
            shell,
        } => explain(shell),
        Task::Info => info_text(is_switched_off()),
        Task::PostNotification {
            title,
            body,
        } => {
            post_notification(title, body);
            // `Ok` with an empty text: nobody reads an answer of this process.
            Ok(String::new())
        }
    };
    // What:
    // `and_then` goes on with the value of a success and passes a failure through.
    // Why:
    // Whatever went wrong on the way to the answer ends in the same place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { printAnswer(answer()); return 0; } catch (error) { ... }
    // ```
    if let Err(error) = answer.and_then(|text| return print_answer(&text)) {
        say(&format!("before-enter: {error}"));
        return 1;
    }
    return 0;
}

/// What:
/// Turns the answer of a command that reports its own lines into an exit code.
/// Why:
/// Adding and removing lines already printed what changed,
/// and only a failure has to be told here.
fn finish_code(result: Result<i32, String>) -> i32 {
    return match result {
        Ok(code) => code,
        Err(words) => {
            say(&format!("before-enter: {words}"));
            1
        }
    };
}
