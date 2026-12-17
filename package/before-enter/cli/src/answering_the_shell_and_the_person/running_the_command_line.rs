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

/// Import the kinds of failure.
/// What:
/// `ErrorKind` names why reading or writing failed,
/// the same on every system.
/// Without it there is only the number of the system itself,
/// which differs between them.
/// Why:
/// A reader that stops early is told apart from an answer that could not be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: TS puts the name into the error itself.
/// if (error.code === 'EPIPE') return;
/// ```
use std::io::ErrorKind;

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
/// One line that a person can choose to run,
/// with the rules behind it.
/// Why:
/// Each line the rules lead to is one the person can choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Offer } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Offer;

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
/// What the shell should do:
/// run,
/// edit or drop.
/// Why:
/// Each way out of a check tells the hook one of three things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerWord } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::AnswerWord;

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
/// What a session has not been told yet.
/// Why:
/// The mistakes and the old hook become messages in different ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { News } from './mistakes_already_shown.ts';
/// ```
use crate::answering_the_shell_and_the_person::mistakes_already_shown::News;

/// What:
/// Finds what a session has not been told yet,
/// and remembers that it has been told now.
/// Why:
/// A person reads each of these once and not at every Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newsFor } from './mistakes_already_shown.ts';
/// ```
use crate::answering_the_shell_and_the_person::mistakes_already_shown::news_for;

/// What:
/// The typed text and how many of its characters are in front of the cursor.
/// Why:
/// fish tells where its cursor is,
/// and the question is drawn below the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CursorInText } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::CursorInText;

/// What:
/// Everything the question shows:
/// the messages and the lines to choose from.
/// Why:
/// The answer is a place among its lines,
/// so it is needed again after asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::Question;

/// What:
/// Makes the question from the changed lines and the typed one.
/// Why:
/// The lines the rules lead to become choices with numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { questionAbout } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::question_about;

/// What:
/// What the person wants:
/// run a line,
/// edit it or drop it.
/// Why:
/// Running,
/// editing and dropping are told apart for the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decision } from './asking_on_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_on_the_terminal::Decision;

/// What:
/// Asks on the terminal and waits for the answer.
/// Why:
/// A held line runs only when the person says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ask } from './asking_on_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_on_the_terminal::ask;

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
/// The mark of the hook that belongs to this program.
/// Why:
/// A shell that was opened before an update still has the earlier hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookMark } from './hook_text_for_each_shell.ts';
/// ```
use crate::answering_the_shell_and_the_person::hook_text_for_each_shell::hook_mark;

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
    Explain {
        /// The shell the line runs in.
        #[arg(
            long,
            value_name = "shell",
            hide_possible_values = true,
            help = "Shell the line runs in: bash, zsh or fish",
            long_help = None
        )]
        shell: Shell,
    },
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
    /// The mark that `init` wrote into the hook.
    #[arg(
        long,
        value_name = "mark",
        help = "Mark of the hook that calls, so an old one is noticed after an update",
        long_help = None
    )]
    hook: Option<String>,
    /// How many lines at the start the shell has already.
    /// It takes an unfinished command line by line,
    /// while a pasted or recalled one arrives whole,
    /// and only the shell can tell them apart.
    #[arg(
        long,
        value_name = "count",
        default_value_t = 0,
        help = "Lines at the start that the shell has already taken, which cannot change any more",
        long_help = None
    )]
    earlier_lines: usize,
    /// Whether the person can be asked.
    /// A hook runs while the shell reads a line,
    /// so the terminal is there and waits for keys.
    /// Any other program that calls this has no such moment.
    #[arg(
        long,
        help = "Ask on the terminal when a rule holds the line",
        long_help = None
    )]
    ask: bool,
    /// How many characters of the typed text are in front of the cursor.
    /// The question is drawn below the text,
    /// and only the shell knows whether its cursor is at the end.
    #[arg(
        long,
        value_name = "count",
        help = "Characters in front of the cursor when it is not at the end, so the question covers no text",
        long_help = None
    )]
    cursor: Option<usize>,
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
    let answer: Result<String, String> = match CommandLine::parse_from(arguments).task {
        Task::Init {
            shell,
        } => Ok(hook_text(shell)),
        Task::Check(typed) => check(&typed),
        Task::Explain {
            shell,
        } => explain(shell),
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
/// Writes the answer to standard output.
/// Why:
/// `before-enter explain | head` stops reading when it has enough,
/// which is no failure.
/// A full disk is one.
fn print_answer(text: &str) -> Result<(), String> {
    let mut output = std::io::stdout();
    // What:
    // `write_all` hands over the text and `flush` sends off what is still waiting.
    // Why:
    // Only then is it known whether everything could be written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeSync(1, text);
    // ```
    let written = output
        .write_all(text.as_bytes())
        .and_then(|()| return output.flush());
    return match written {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(format!("cannot write the answer: {error}"))
        }
        _ => Ok(()),
    };
}

/// What:
/// Writes one line to standard error.
/// `let _ =` drops the result.
/// Why:
/// When nobody reads it there is nobody left to tell.
fn say(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}

/// What:
/// Checks a line and words the answer for the hook.
/// Why:
/// Everything the person should see is part of the answer,
/// because only the hook knows how to print without disturbing the line editor.
fn check(typed: &TypedLine) -> Result<String, String> {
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
        return Ok(answer_text(AnswerWord::Run, &[], &line));
    }
    let program: CompiledProgram = read_rules()?;
    // What:
    // `as_deref` lends the text inside an `Option<String>`.
    // Why:
    // The function only looks at the token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const messages = news.mistakes.map((mistake) => formatMistake(program, mistake));
    // ```
    // Only a hook names a session.
    // The first ones had no mark at all.
    let has_old_hook: bool =
        typed.session.is_some() && typed.hook.as_ref() != Some(&hook_mark(typed.shell));
    let news: News = news_for(
        &program,
        typed.shell,
        typed.session.as_deref(),
        has_old_hook,
    );
    let mut messages: Vec<String> = news
        .mistakes
        .iter()
        .map(|mistake| return format_mistake(&program, mistake))
        .collect();
    if news.old_hook {
        messages.push(String::from(
            "before-enter: the program was updated after this shell was opened; \
             open a new terminal, or rules that ask will not ask here",
        ));
    }
    let floor: Option<usize> = edit_floor(&line, typed.earlier_lines);
    let result: EvalResult = evaluate(&program, &line, typed.shell, floor);
    let new_from: usize = floor.unwrap_or(0);
    if !result.hold {
        messages.extend(typed_line_message(&line, &result.line, new_from));
    }
    for warning in result.warnings {
        messages.extend(warning.text);
        if let Some((title, body)) = warning.notify {
            send_notification(&title, &body);
        }
    }
    if !result.hold {
        return Ok(answer_text(AnswerWord::Run, &messages, &result.line));
    }
    if typed.ask {
        match ask_about(&line, &result.offers, &messages, new_from, typed.cursor, typed.shell) {
            Ok((word, text)) => return Ok(answer_text(word, &[], &text)),
            Err(problem) => messages.push(format!("before-enter: {problem}")),
        }
    }
    // Nobody has agreed to a change,
    // so the line runs the way it was typed.
    return Ok(answer_text(AnswerWord::Run, &messages, &line));
}

/// What:
/// Asks which line to run and gives the answer for the hook.
/// Why:
/// The earlier lines of an unfinished command are with the shell already,
/// so the question leaves them out and the answer has them again.
fn ask_about(
    line: &str,
    offers: &[Offer],
    messages: &[String],
    floor: usize,
    cursor: Option<usize>,
    shell: Shell,
) -> Result<(AnswerWord, String), String> {
    // What:
    // `split_at` gives the text before and after a byte.
    // Why:
    // Only what is behind that place was typed just now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [earlier, typed] = [line.slice(0, floor), line.slice(floor)];
    // ```
    let (earlier, typed): (&str, &str) = line.split_at(floor);
    let changed: Vec<(String, Vec<String>)> = offers
        .iter()
        .map(|offer| return (offer.line[floor..].to_string(), offer.rules.clone()))
        .collect();
    let question: Question = question_about(messages.to_vec(), changed, typed);
    let text_at_prompt: Option<CursorInText> = cursor.map(|place| {
        return CursorInText {
            text: typed.to_string(),
            cursor: place,
        };
    });
    // The hook reads this only when no answer follows:
    // then the program was ended while it asked,
    // and nobody has agreed to anything.
    print_answer("ask\n")?;
    let (word, text): (AnswerWord, &str) = match ask(&question, text_at_prompt.as_ref(), shell)? {
        Decision::Run(place) => (AnswerWord::Run, &question.choices[place].line),
        Decision::Edit(place) => (AnswerWord::Edit, &question.choices[place].line),
        Decision::Drop => (AnswerWord::Drop, ""),
    };
    return Ok((word, format!("{earlier}{text}")));
}

/// What:
/// Checks a line and words what each rule did.
/// Why:
/// It goes the same way as `check` and leaves nothing behind,
/// so it can be tried on any line:
/// no notification pops up,
/// and the mistakes in the rules are listed every time.
fn explain(shell: Shell) -> Result<String, String> {
    let line: String = read_typed_line()?;
    if is_switched_off() {
        return Ok(format!("final line: {line}\nhold: no\n"));
    }
    let program: CompiledProgram = read_rules()?;
    for mistake in &program.mistakes {
        say(&format_mistake(&program, mistake));
    }
    let result: EvalResult = evaluate(&program, &line, shell, None);
    let reports: String = result.reports.iter().map(report_text).collect();
    let hold: &str = if result.hold { "yes" } else { "no" };
    // One line is the usual case and stands on its own.
    if result.offers.len() > 1 {
        let lines: String = result
            .offers
            .iter()
            .map(|offer| return format!("choice: {}\n", offer.line))
            .collect();
        return Ok(format!("{reports}{lines}hold: {hold}\n"));
    }
    return Ok(format!(
        "{reports}final line: {}\nhold: {hold}\n",
        result.line
    ));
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
    // return line.replace(/\n$/, '');
    // ```
    return Ok(line.strip_suffix('\n').unwrap_or(&line).to_string());
}

/// What:
/// Where the part of the line starts that may still change,
/// or `None` when all of it may.
/// Why:
/// bash and zsh take an unfinished command line by line,
/// so these lines are already theirs.
fn edit_floor(
    line: &str,
    earlier_lines: usize,
) -> Option<usize> {
    // What:
    // `match_indices` finds every line end with its place,
    // and `nth` picks one of them, counted from 0.
    // Why:
    // The part starts behind the end of the last line that is already taken.
    // Without such lines `checked_sub` gives `None`,
    // because a count cannot go below 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (earlierLines === 0) return undefined;
    // return line.split('\n').slice(0, earlierLines).join('\n').length + 1;
    // ```
    let last: usize = earlier_lines.checked_sub(1)?;
    return line
        .match_indices('\n')
        .nth(last)
        .map(|(end, _)| return end + 1);
}

/// What:
/// Reads the rules and makes them ready.
/// Why:
/// They are read again every time,
/// so an edit counts at the next Enter and nothing has to keep running.
fn read_rules() -> Result<CompiledProgram, String> {
    return Ok(compile(load_directory(&config_directory()?)?));
}

/// What:
/// Words what one rule looked at,
/// what it did and what the line was afterwards.
/// Why:
/// With the line after every rule a person can see which one went wrong.
fn report_text(report: &RuleReport) -> String {
    let looked_at: &str = match report.on {
        On::Command => "command",
        On::Line => "line",
    };
    let mut text: String = format!("rule {} on {looked_at}:\n", report.name);
    for pattern in &report.patterns {
        text.push_str(&format!("  pattern: {pattern}\n"));
    }
    for action in &report.actions {
        text.push_str(&format!("  action: {action}\n"));
    }
    if report.held {
        text.push_str("  held: yes\n");
    }
    text.push_str(&format!("  line: {}\n", report.line_after));
    return text;
}
