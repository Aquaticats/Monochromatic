//! What:
//! Runs `init`,
//! `check` and `explain`.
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
//! ```

/// Import the text that the operating system hands over.
/// What:
/// `OsString` holds an argument or a variable exactly as Linux passes it,
/// which may not be valid UTF-8.
/// Its sibling `String` is always valid,
/// so turning one into the other can fail.
/// Why:
/// Arguments are passed on exactly as they came,
/// and `clap` deals with any that are not valid text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const words: string[] = process.argv;
/// ```
use std::ffi::OsString;

/// Import the methods for reading.
/// What:
/// `Read` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard input all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// The typed line comes in on standard input,
/// and reading all of it needs this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// const typed = readFileSync(0, 'utf8'); // 0 is standard input
/// ```
use std::io::Read;

/// Import the methods for writing.
/// What:
/// `Write` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard output all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// What was printed has to be out before the program ends,
/// and `flush` comes from this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// Import the options that commands share.
/// What:
/// `Args` is the part of `clap` that turns a type into a set of options without being a command itself.
/// Why:
/// `check` and `explain` take the same options,
/// so a hook author can swap one word to see what happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { option } from '@optique/core/primitives';
/// ```
use clap::Args;

/// Import the command line parser.
/// What:
/// `clap` is by far the most used command line library for Rust.
/// Its aim is that a program gets polished behavior without writing it:
/// help,
/// errors and suggestions for a mistyped word all come from one description of the options.
/// `Parser`,
/// written above a type as `#[derive(Parser)]`,
/// makes the options out of the fields of that type while the program is built.
/// Why:
/// Shell hooks and a person call this program,
/// and a mistyped option needs an answer that says what to type.
/// The options are the fields of one type,
/// so the help text,
/// the checks and the code that reads them cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { object, or } from '@optique/core/constructs';
/// import { run } from '@optique/run';
/// ```
use clap::Parser;

/// Import the choice between commands.
/// What:
/// `Subcommand` is the part of `clap` that turns an enum into words such as `check`,
/// of which one has to be given.
/// What a variant holds are the options of that command.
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
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Every command needs to know which shell it is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// `explain` says in words what a rule looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

/// What:
/// A function that gives the path of the rule folder.
/// Why:
/// Rules come only from the person's own folder,
/// and this knows where that is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configDirectory } from '../reading_rule_files/reading_the_rule_folder.ts';
/// ```
use crate::reading_rule_files::reading_the_rule_folder::config_directory;

/// What:
/// A function that reads every rule file in a folder.
/// Why:
/// The rules are read again on every run,
/// so an edit counts at the next Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadDirectory } from '../reading_rule_files/reading_the_rule_folder.ts';
/// ```
use crate::reading_rule_files::reading_the_rule_folder::load_directory;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// It is kept until the mistakes are worded,
/// because it knows the paths of the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A function that words a mistake with its file,
/// line and column.
/// Why:
/// The person has to find the mistake,
/// so it is shown with its file and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatMistake } from '../preparing_rules/listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::format_mistake;

/// What:
/// A function that makes everything the files say ready to run.
/// Why:
/// What the files say cannot run until names are looked up and patterns compiled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compile } from '../preparing_rules/preparing_every_rule.ts';
/// ```
use crate::preparing_rules::preparing_every_rule::compile;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// `check` and `explain` show the same result in two ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalResult } from '../applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// What one rule did,
/// for `explain`.
/// Why:
/// `explain` prints a block for each of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleReport } from '../applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::RuleReport;

/// What:
/// A function that applies all rules to a line.
/// Why:
/// Both commands use it,
/// so `explain` never tells another story than `check`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluate } from '../applying_rules_to_a_line/applying_every_rule.ts';
/// ```
use crate::applying_rules_to_a_line::applying_every_rule::evaluate;

/// What:
/// A function that builds what the hook reads.
/// Why:
/// The hook expects one exact layout,
/// so it is written in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerText } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::answer_text;

/// What:
/// A function that words the line as it was typed.
/// Why:
/// A person whose line was changed also sees what they typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { typedLineMessage } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::typed_line_message;

/// What:
/// A function that shows a desktop notification.
/// Why:
/// A program that fills the screen hides a printed warning,
/// so a rule can ask for this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendNotification } from './desktop_notification.ts';
/// ```
use crate::answering_the_shell_and_the_person::desktop_notification::send_notification;

/// What:
/// A function that picks the mistakes a session was not told yet.
/// Why:
/// A mistake in a rule file would be a nuisance at every Enter,
/// so each session is told once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newMistakes } from './mistakes_already_shown.ts';
/// ```
use crate::answering_the_shell_and_the_person::mistakes_already_shown::new_mistakes;

/// What:
/// A function that gives the hook of a shell.
/// Why:
/// `init` prints this and nothing else,
/// so the output can be run as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookText } from './hook_text_for_each_shell.ts';
/// ```
use crate::answering_the_shell_and_the_person::hook_text_for_each_shell::hook_text;

/// What:
/// The whole command line.
/// `#[derive(Parser)]` writes the code that reads it,
/// and `#[command(...)]` gives the texts for `--help`.
/// Why:
/// The texts are given there because `clap` would otherwise print these comments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandLine = or(command('init', init), command('check', typedLine), command('explain', typedLine));
/// ```
#[derive(Parser)]
#[command(
    name = "before-enter",
    version,
    about = "Checks a typed command line against rules before it runs: warns, holds or rewrites it.",
    long_about = None,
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
/// the third is for a person who wonders why a line was changed.
#[derive(Subcommand)]
enum Task {
    /// Print the code a shell runs at startup.
    #[command(about = "Prints the shell hook for the shell's start file", long_about = None)]
    Init {
        /// The shell to print it for.
        #[arg(
            value_name = "shell",
            hide_possible_values = true,
            help = "Shell to print the hook for: bash, zsh or fish",
            long_help = None
        )]
        shell: Shell,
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
    Explain(
        /// Which line,
        /// and where it was typed.
        TypedLine,
    ),
}

/// What:
/// Where a line was typed.
/// Why:
/// The line itself comes in on standard input,
/// because an argument shows up in the list of running programs for everyone to read.
#[derive(Args)]
struct TypedLine {
    /// The shell the line runs in.
    #[arg(
        long,
        value_name = "shell",
        hide_possible_values = true,
        help = "Shell the line runs in: bash, zsh or fish",
        long_help = None
    )]
    shell: Shell,
    /// The session it was typed in.
    #[arg(
        long,
        value_name = "token",
        help = "Shell session token the hook passes so a new session reports mistakes again",
        long_help = None
    )]
    session: Option<String>,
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
    let outcome: Result<(), String> = match CommandLine::parse_from(arguments).task {
        Task::Init {
            shell,
        } => {
            print!("{}", hook_text(shell));
            Ok(())
        }
        Task::Check(typed) => check(&typed),
        Task::Explain(typed) => explain(&typed),
    };
    // When the hook went away in the meantime nobody reads the answer,
    // so a failure to write it means nothing.
    let _ = std::io::stdout().flush();
    if let Err(error) = outcome {
        eprintln!("before-enter: {error}");
        return 1;
    }
    return 0;
}

/// What:
/// Checks a line and prints the answer for the hook.
/// Why:
/// Everything the person should see is part of the answer,
/// because only the hook knows how to print without disturbing the line editor.
fn check(typed: &TypedLine) -> Result<(), String> {
    // What:
    // The `?` takes the text out of a success and ends this function with the failure otherwise.
    // Why:
    // `run_cli` prints the failure and picks the exit code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = readTypedLine(); // a throw would pass through
    // ```
    let line: String = read_typed_line()?;
    if is_switched_off() {
        print!("{}", answer_text(false, &[], &line));
        return Ok(());
    }
    let (mut messages, result): (Vec<String>, EvalResult) = apply_rules(typed, &line)?;
    let floor: usize = edit_floor(typed.shell, &line).unwrap_or(0);
    messages.extend(typed_line_message(&line, &result.line, floor));
    for warning in result.warnings {
        messages.extend(warning.text);
        if let Some((title, body)) = warning.notify {
            send_notification(&title, &body);
        }
    }
    print!("{}", answer_text(result.hold, &messages, &result.line));
    return Ok(());
}

/// What:
/// Checks a line and prints what each rule did.
/// Why:
/// It goes the same way as `check` and only prints,
/// so it can be tried on any line without a notification popping up.
fn explain(typed: &TypedLine) -> Result<(), String> {
    let line: String = read_typed_line()?;
    if is_switched_off() {
        println!("final line: {line}\nhold: no");
        return Ok(());
    }
    let (mistakes, result): (Vec<String>, EvalResult) = apply_rules(typed, &line)?;
    for mistake in &mistakes {
        eprintln!("{mistake}");
    }
    for report in &result.reports {
        print_report(report);
    }
    let hold: &str = if result.hold { "yes" } else { "no" };
    println!("final line: {}\nhold: {hold}", result.line);
    return Ok(());
}

/// What:
/// Whether `BEFORE_ENTER=off` is exported.
/// Why:
/// This switches the program off for a whole session,
/// also when a rule file is so broken that nothing else helps.
fn is_switched_off() -> bool {
    return std::env::var("BEFORE_ENTER").is_ok_and(|value| return value == "off");
}

/// What:
/// Reads the typed line from standard input.
/// Why:
/// The hook ends it with a line end,
/// which says that nothing is missing and is not part of the line.
fn read_typed_line() -> Result<String, String> {
    let mut line: String = String::new();
    // What:
    // `read_to_string` adds everything that comes in to `line`,
    // and fails when it is not valid text.
    // `map_err` words that failure.
    // Why:
    // The hook runs such a line as it was typed,
    // because no pattern could be tested on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = readFileSync(0, 'utf8');
    // ```
    std::io::stdin()
        .read_to_string(&mut line)
        .map_err(|error| return format!("cannot read standard input: {error}"))?;
    // What:
    // `strip_suffix` gives the text without its ending,
    // or `None` when it ends in another way.
    // Why:
    // Only one line end is taken off,
    // because a person can type further ones in a block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line.replace(/\r?\n$/, '');
    // ```
    let without_end: &str = line
        .strip_suffix("\r\n")
        .or_else(|| return line.strip_suffix('\n'))
        .unwrap_or(&line);
    return Ok(without_end.to_string());
}

/// What:
/// Where the part of the line starts that may still change,
/// or `None` when all of it may.
/// Why:
/// bash and zsh take an unfinished command line by line,
/// so everything in front of the newest line is already theirs.
/// fish hands over a command only when it is whole.
fn edit_floor(
    shell: Shell,
    line: &str,
) -> Option<usize> {
    return match shell {
        Shell::Fish => None,
        Shell::Bash | Shell::Zsh => line.rfind('\n').map(|end| return end + 1),
    };
}

/// What:
/// Reads the rules and applies them to a line.
/// It gives the mistakes this session was not told yet and the result.
/// Why:
/// The rules are read again every time,
/// so an edit counts at the next Enter and nothing has to keep running.
fn apply_rules(
    typed: &TypedLine,
    line: &str,
) -> Result<(Vec<String>, EvalResult), String> {
    let program: CompiledProgram = compile(load_directory(&config_directory()?)?);
    // What:
    // `as_deref` lends the text inside an `Option<String>`.
    // Why:
    // The function only looks at the token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mistakes = newMistakes(program, typed.shell, typed.session).map((m) => formatMistake(program, m));
    // ```
    let mistakes: Vec<String> = new_mistakes(&program, typed.shell, typed.session.as_deref())
        .iter()
        .map(|mistake| return format_mistake(&program, mistake))
        .collect();
    let floor: Option<usize> = edit_floor(typed.shell, line);
    return Ok((mistakes, evaluate(&program, line, typed.shell, floor)));
}

/// What:
/// Prints what one rule looked at,
/// what it did and what the line was afterwards.
/// Why:
/// With the line after every rule a person can see which one went wrong.
fn print_report(report: &RuleReport) {
    let looked_at: &str = match report.on {
        On::Command => "command",
        On::Line => "line",
    };
    println!("rule {} on {looked_at}:", report.name);
    for pattern in &report.patterns {
        println!("  pattern: {pattern}");
    }
    for action in &report.actions {
        println!("  action: {action}");
    }
    if report.held {
        println!("  held: yes");
    }
    println!("  line: {}", report.line_after);
}
