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

/// Imports a dependency this module uses.
use std::ffi::OsString;
/// Imports a dependency this module uses.
use std::io::Read;
/// Imports a dependency this module uses.
use std::io::Write;

/// Imports a dependency this module uses.
use clap::Arg;
/// Imports a dependency this module uses.
use clap::Command;

/// Imports a dependency this module uses.
use crate::answer::answer_text;
/// Imports a dependency this module uses.
use crate::answer::typed_line_message;
/// Imports a dependency this module uses.
use crate::engine::EvalResult;
/// Imports a dependency this module uses.
use crate::engine::RuleReport;
/// Imports a dependency this module uses.
use crate::engine::evaluate;
/// Imports a dependency this module uses.
use crate::hook::hook_text;
/// Imports a dependency this module uses.
use crate::notify::send_notification;
/// Imports a dependency this module uses.
use crate::rule_ast::On;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledProgram;
/// Imports a dependency this module uses.
use crate::rule_compile::compile;
/// Imports a dependency this module uses.
use crate::rule_compile_report::format_mistake;
/// Imports a dependency this module uses.
use crate::rule_parse::config_directory;
/// Imports a dependency this module uses.
use crate::rule_parse::load_directory;
/// Imports a dependency this module uses.
use crate::shell::Shell;
/// Imports a dependency this module uses.
use crate::shell::shell_from_name;
/// Imports a dependency this module uses.
use crate::state::new_mistakes;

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
