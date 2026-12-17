//! What:
//! The `before-enter` command line:
//! `check` and `explain`,
//! each with `--shell`.
//! Why:
//! The hook runs `check` for every submitted line;
//! a person runs `explain` to see why a line changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! program.command('check').requiredOption('--shell <shell>');
//! program.command('explain').requiredOption('--shell <shell>');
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

/// Import the description of one option.
/// What:
/// `Arg` is the part of `clap` that describes a single option:
/// its name,
/// whether it has to be given,
/// and which values it takes.
/// `clap` turns down anything else before this program sees it.
/// Why:
/// Describes `--shell`,
/// which is required,
/// and `--session`,
/// which is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { option } from '@optique/core/primitives';
/// import { choice } from '@optique/core/valueparser';
/// ```
use clap::Arg;

/// Import the command line parser.
/// What:
/// `clap` is by far the most used command line library for Rust.
/// Its aim is that a program gets polished behavior without writing it:
/// help,
/// errors and suggestions for a mistyped word all come from one description of the options.
/// `Command` is that description for a program or for one of its subcommands.
/// Why:
/// Three shell hooks and a person call this program,
/// and a mistyped option needs an answer that says what to type.
/// The description is built with plain function calls;
/// the other way `clap` offers,
/// `#[derive(Parser)]`,
/// writes code from a type,
/// which is hard to follow without knowing Rust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { object, or } from '@optique/core/constructs';
/// import { command } from '@optique/core/primitives';
/// import { run } from '@optique/run';
/// ```
use clap::Command;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// All three commands need to know which shell they are for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that finds the shell a name stands for.
/// Why:
/// The shell arrives as text after `--shell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellFromName } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::shell_from_name;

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
/// Builds the command grammar for `--help`,
/// `--version`,
/// `init`,
/// `check` and `explain`.
/// Why:
/// The parser owns the usage text and exit codes for bad usage and help.
pub fn build_command() -> Command {
    let shell_argument = || {
        return Arg::new("shell")
            .long("shell")
            .value_name("shell")
            .required(true)
            .value_parser(["bash", "zsh", "fish"])
            .help("Shell the line runs in: bash, zsh or fish");
    };
    let session_argument = || {
        return Arg::new("session")
            .long("session")
            .value_name("token")
            .help("Shell session token the hook passes so a new session reports mistakes again");
    };
    return Command::new("before-enter")
        .about("Checks a typed command line against rules before it runs: warns, holds or rewrites it.")
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("init")
                .about("Prints the shell hook for the shell's start file")
                .arg(
                    Arg::new("shell")
                        .value_name("shell")
                        .required(true)
                        .value_parser(["bash", "zsh", "fish"])
                        .help("Shell to print the hook for: bash, zsh or fish"),
                ),
        )
        .subcommand(
            Command::new("check")
                .about("Reads the typed line on standard input and prints run or hold, then the line to use")
                .arg(shell_argument())
                .arg(session_argument()),
        )
        .subcommand(
            Command::new("explain")
                .about("Reads a typed line the same way and prints which rules matched, their patterns and what each did")
                .arg(shell_argument())
                .arg(session_argument()),
        );
}

/// What:
/// Runs the command line and returns its exit code.
/// Why:
/// `main` passes the process arguments here;
/// help and misuse are handled by clap itself.
pub fn run_cli(arguments: Vec<OsString>) -> i32 {
    let matches = build_command().get_matches_from(arguments);
    let Some((name, sub_matches)) = matches.subcommand() else {
        return 2;
    };
    let Some(shell_name_value) = sub_matches.get_one::<String>("shell") else {
        return 2;
    };
    let Some(shell) = shell_from_name(shell_name_value) else {
        return 2;
    };
    let session: Option<&str> = sub_matches
        .get_one::<String>("session")
        .map(|v| return v.as_str());
    return match name {
        "init" => run_init(shell),
        "check" => run_check(shell, session),
        "explain" => run_explain(shell, session),
        _ => 2,
    };
}

/// What:
/// Prints the hook text for the named shell.
/// Why:
/// The person's start file evaluates this output once when the shell starts.
fn run_init(shell: Shell) -> i32 {
    print!("{}", hook_text(shell));
    let _ = std::io::stdout().flush();
    return 0;
}

/// What:
/// Reads one typed line or unfinished-line buffer from standard input.
/// Why:
/// A hook pipes the line text;
/// one final newline is the pipe terminator and is not part of the line.
fn read_line_input() -> Result<String, String> {
    let mut bytes: Vec<u8> = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|error| return format!("cannot read standard input: {error}"))?;
    let mut text: String = String::from_utf8(bytes)
        .map_err(|_| return String::from("standard input is not valid UTF-8"))?;
    if text.ends_with('\n') {
        text.pop();
        if text.ends_with('\r') {
            text.pop();
        }
    }
    return Ok(text);
}

/// What:
/// The byte where bash or zsh may still change text:
/// the start of the new line.
/// Why:
/// An unfinished command is submitted line by line,
/// and a check can change only its new line.
fn edit_floor_for(
    shell: Shell,
    text: &str,
) -> Option<usize> {
    return match shell {
        Shell::Fish => None,
        Shell::Bash | Shell::Zsh => text.rfind('\n').map(|index| return index + 1),
    };
}

/// What:
/// Loads rules,
/// words the mistakes this session has not heard yet and evaluates a line.
/// Why:
/// Both commands load and evaluate the same way,
/// and each shows the mistakes in its own place.
fn prepare_and_evaluate(
    shell: Shell,
    text: &str,
    session: Option<&str>,
) -> Result<(Vec<String>, EvalResult), String> {
    let directory = config_directory()?;
    let parsed = load_directory(&directory)?;
    let program: CompiledProgram = compile(parsed);
    let mut mistakes: Vec<String> = Vec::new();
    for mistake in new_mistakes(&program, shell, session) {
        mistakes.push(format_mistake(&program, &mistake));
    }
    let result: EvalResult = evaluate(&program, text, shell, edit_floor_for(shell, text));
    return Ok((mistakes, result));
}

/// What:
/// Runs `before-enter check --shell=<shell>`.
/// Why:
/// The hook shows the messages and uses the decision and the line;
/// any failure exits nonzero so the line runs as typed.
fn run_check(
    shell: Shell,
    session: Option<&str>,
) -> i32 {
    let text: String = match read_line_input() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("before-enter: {error}");
            return 1;
        }
    };
    if std::env::var("BEFORE_ENTER").ok().as_deref() == Some("off") {
        print!("{}", answer_text(false, &[], &text));
        return 0;
    }
    let (mut messages, result): (Vec<String>, EvalResult) =
        match prepare_and_evaluate(shell, &text, session) {
            Ok(pair) => pair,
            Err(error) => {
                eprintln!("before-enter: {error}");
                return 1;
            }
        };
    let floor: usize = edit_floor_for(shell, &text).unwrap_or(0);
    if let Some(typed) = typed_line_message(&text, &result.line, floor) {
        messages.push(typed);
    }
    for warning in &result.warnings {
        if let Some(line_text) = &warning.text {
            messages.push(line_text.clone());
        }
        if let Some((title, body)) = &warning.notify {
            send_notification(title, body);
        }
    }
    print!("{}", answer_text(result.hold, &messages, &result.line));
    return 0;
}

/// What:
/// Runs `before-enter explain --shell=<shell>`.
/// Why:
/// It prints matched rules,
/// joined patterns and actions without running anything or sending notifications.
fn run_explain(
    shell: Shell,
    session: Option<&str>,
) -> i32 {
    let text: String = match read_line_input() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("before-enter: {error}");
            return 1;
        }
    };
    if std::env::var("BEFORE_ENTER").ok().as_deref() == Some("off") {
        println!("final line: {text}");
        println!("hold: no");
        return 0;
    }
    let (mistakes, result): (Vec<String>, EvalResult) =
        match prepare_and_evaluate(shell, &text, session) {
            Ok(pair) => pair,
            Err(error) => {
                eprintln!("before-enter: {error}");
                return 1;
            }
        };
    for mistake in &mistakes {
        eprintln!("{mistake}");
    }
    for report in &result.reports {
        print_report(report);
    }
    println!("final line: {}", result.line);
    println!("hold: {}", if result.hold { "yes" } else { "no" });
    let _ = std::io::stdout().flush();
    return 0;
}

/// What:
/// Prints one rule's explanation block.
/// Why:
/// Explain shows the rule name,
/// its on setting,
/// every joined pattern and each action.
fn print_report(report: &RuleReport) {
    let on_text: &str = match report.on {
        On::Command => "command",
        On::Line => "line",
    };
    println!("rule {} on {}:", report.name, on_text);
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
