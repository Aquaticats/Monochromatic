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
/// zsh,
/// fish or pwsh.
/// Why:
/// Every command needs to know which shell it is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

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
/// A function that words a mistake with its file and the rule it is in.
/// Why:
/// The person has to find the mistake,
/// so it is shown with its file and its rule.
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
/// Writes the answer to standard output.
/// Why:
/// Standard output belongs to the hook,
/// which reads the answer there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printAnswer } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::print_answer;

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
/// Asks which line to run and gives the answer for the hook.
/// Why:
/// A line that a rule holds runs only after the person has agreed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askAbout } from './asking_about_a_held_line.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_about_a_held_line::ask_about;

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
    /// Print the code a shell runs at startup.
    #[command(about = "Prints the shell hook for the shell's start file", long_about = None)]
    Init {
        /// The shell to print it for.
        #[arg(
            value_name = "shell",
            hide_possible_values = true,
            help = "Shell to print the hook for: bash, zsh, fish or pwsh",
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
    /// Whether the hook had to drop keys typed ahead before this question.
    /// PowerShell's line editor queues keys before the hook runs,
    /// so the hook takes them away and asks this program to say that it did.
    #[arg(
        long,
        help = "Say in the question that keys typed ahead were thrown away",
        long_help = None
    )]
    early_keys: bool,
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
        let mut question_messages: Vec<String> = messages.clone();
        if typed.early_keys {
            question_messages.push(String::from(
                "before-enter: what you typed before this question was thrown away",
            ));
        }
        match ask_about(
            &line,
            &result.offers,
            &question_messages,
            new_from,
            typed.cursor,
            typed.shell,
        ) {
            Ok(answer) => return Ok(answer),
            Err(problem) => messages.push(format!("before-enter: {problem}")),
        }
    }
    // Nobody has agreed to a change,
    // so the line runs the way it was typed.
    return Ok(answer_text(AnswerWord::Run, &messages, &line));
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
    let understood: bool =
        crate::reading_shell_text::commands_in_a_line::line_is_read_safely(shell, &line);
    let result: EvalResult = evaluate(&program, &line, shell, None);
    let reports: String = result
        .reports
        .iter()
        .map(crate::answering_the_shell_and_the_person::telling_how_a_rule_acted::report_text)
        .collect();
    let hold: &str = if result.hold { "yes" } else { "no" };
    if shell == Shell::Pwsh {
        let note: &str = if understood {
            "PowerShell: rules read simple commands; quotes, subexpressions and script blocks are followed, and a line that cannot be read with certainty runs as typed\n"
        } else {
            "PowerShell: this line could not be read with certainty, so no rule acted on it and it runs as typed\n"
        };
        if result.offers.len() > 1 {
            let lines: String = result
                .offers
                .iter()
                .map(|offer| return format!("choice: {}\n", offer.line))
                .collect();
            return Ok(format!("{reports}{lines}hold: {hold}\n{note}"));
        }
        return Ok(format!(
            "{reports}final line: {}\nhold: {hold}\n{note}",
            result.line
        ));
    }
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
