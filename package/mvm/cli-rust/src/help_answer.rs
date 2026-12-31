//! What:
//!     Decides whether one command line is a help call and asks clap for its help page.
//! Why:
//!     `mvm --help` and `mvm <command> --help` are printed without starting Node,
//!     while every other call,
//!     including a refusal clap would print,
//!     is handed over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const helpAnswer = (argv: string[]) => clapAnswersHelp(argv) ?? handOver(argv);
//! ```

/// Import the owned operating-system string type a command line arrives in.
/// What:
///     `OsString` owns one argument exactly as the operating system passed it.
///     Its sibling `String` holds only UTF-8 text,
/// which an argument need not be.
/// Why:
///     `main` receives `std::env::args_os()` values and reads them as text only for help.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.argv gives UTF-8 strings; raw bytes come from /proc/self/cmdline.
/// ```
use std::ffi::OsString;

/// Import clap's error type and its help kind.
/// What:
///     `Error` carries the rendered help or refusal,
/// and `ErrorKind::DisplayHelp` names the help answer.
///     Their siblings are `ErrorKind::DisplayVersion` and the usage errors,
/// which are handed over.
/// Why:
///     Only `DisplayHelp` is this program's answer;
/// every other error is today's program's to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (result.kind === 'help') print(result.message);
/// ```
use clap::error::{
    Error,
    ErrorKind,
};

/// Import the one description of `mvm` and all its commands.
/// What:
///     `command()` builds clap's command line from the declarations in the library.
///     Its sibling is `try_get_matches_from`,
/// the parse that can return the help error instead of exiting.
/// Why:
///     The same declaration gives both the printed help and the comparison test's description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parser } from './index-parsers.ts';
/// ```
use monochromatic_mvm::command_line::command;

/// Tell whether a word is the `--` boundary.
/// What:
///     `fn is_double_dash(word: &String) -> bool` checks the word spelling.
/// Why:
///     The boundary ends global-flag stripping.
fn is_double_dash(word: &String) -> bool {
    return word == "--";
}

/// Tell whether a word is the `scan-a-branch` command.
/// What:
///     `fn is_scan_a_branch(word: &String) -> bool` checks the first kept word.
/// Why:
///     That command keeps its own `--backend` and `--host`.
fn is_scan_a_branch(word: &String) -> bool {
    return word == "scan-a-branch";
}

/// Remove the infrastructure flags today's program strips before its parser.
/// What:
///     `--verbose` and the `--backend` and `--host` flags with their values are dropped before `--`.
///     Its sibling would leave `--backend libvirt --help` as an unknown option clap refuses.
/// Why:
///     A help call that names a backend is still a help call,
/// and the branch scan reads its own `--backend`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // splitGlobalFlags({ rawArgs, boundary }) from index-parsers.ts
/// ```
fn strip_global_flags(raw: &[String]) -> Vec<String> {
    // What: the index of `--`, or the end when absent, is where global flags stop being stripped.
    // Why:  words after `--` belong to the machine's command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundary = raw.indexOf('--') === -1 ? raw.length : raw.indexOf('--');
    // ```
    let boundary: usize = match raw.iter().position(is_double_dash) {
        Some(index) => index,
        None => raw.len(),
    };
    // What: `Vec::new()` starts an empty list of words with no capacity yet.
    // Why:  the parser receives only the words kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < raw.len() {
        // What: the current word, borrowed from the list.
        // Why:  each branch decides whether it stays or goes.
        let word: &String = &raw[index];
        if index >= boundary {
            kept.push(word.clone());
            index += 1;
            continue;
        }
        // What: `--verbose` takes no value and is dropped everywhere before `--`.
        // Why:  today's program strips it before the parser sees any command.
        if word == "--verbose" {
            index += 1;
            continue;
        }
        // What: the branch scan keeps its own `--backend` for its parser.
        // Why:  it owns that flag and reads it itself.
        if kept.first().map(is_scan_a_branch).unwrap_or(false) {
            kept.push(word.clone());
            index += 1;
            continue;
        }
        // What: `--backend VALUE` and `--host VALUE` are two words to drop.
        // Why:  the value of the named backend or host is not part of any help page.
        if word == "--backend" || word == "--host" {
            index += 2;
            continue;
        }
        // What: `--backend=VALUE` and `--host=VALUE` are one word to drop.
        // Why:  the same flags written with an equals sign take one word.
        if word.starts_with("--backend=") || word.starts_with("--host=") {
            index += 1;
            continue;
        }
        kept.push(word.clone());
        index += 1;
    }
    // What: the words left for clap, in the caller's order.
    // Why:  clap sees the command and its options without the infrastructure flags.
    return kept;
}

/// Answer one help call with clap's own help text,
/// or hand anything else over.
/// What:
///     `pub fn help_error(arguments: &[OsString]) -> Option<Error>` returns clap's help error for a help call
///     and `None` for every other command line.
///     Its sibling would return a rendered string and lose clap's help colouring choice.
/// Why:
///     `main` prints the error on stdout and exits zero only when this returns one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helpError(args: string[]): ClapError | undefined {
///   const parsed = clapParser.tryParse(args);
///   return parsed.kind === 'help' ? parsed : undefined;
/// }
/// ```
pub fn help_error(arguments: &[OsString]) -> Option<Error> {
    // What: `Vec::with_capacity(arguments.len())` allocates room for one string per argument.
    // Why:  every argument is converted before the parser sees any.
    let mut words: Vec<String> = Vec::with_capacity(arguments.len());
    for argument in arguments {
        // What: `to_str()` borrows the argument as UTF-8 text, or gives nothing when its bytes are not UTF-8.
        // Why:  a word that is not UTF-8 names no option or command, so it is handed over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = argument.toString('utf8'); if (!text) return undefined;
        // ```
        match argument.to_str() {
            Some(text) => words.push(text.to_owned()),
            None => return None,
        }
    }
    let filtered: Vec<String> = strip_global_flags(words.as_slice());
    // What: `Vec::with_capacity(filtered.len() + 1)` leaves room for the program name clap expects first.
    // Why:  clap reads argument zero as the program name.
    let mut argv: Vec<String> = Vec::with_capacity(filtered.len() + 1);
    argv.push(String::from("mvm"));
    argv.extend(filtered.iter().cloned());
    // What: `try_get_matches_from(argv)` parses every word and returns the help error for `--help`.
    // Why:  `Ok` means no help word was seen, and any other error is a refusal handed over to today's program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parser.tryParse(argv);
    // if (parsed.ok) return undefined;
    // return parsed.error.kind === 'help' ? parsed.error : undefined;
    // ```
    match command().try_get_matches_from(argv) {
        Ok(_matches) => None,
        Err(error) => {
            if error.kind() == ErrorKind::DisplayHelp {
                if is_scan_line(filtered.as_slice())
                    && !scan_line_without_help_parses(filtered.as_slice())
                {
                    return None;
                }
                return Some(error);
            }
            return None;
        }
    }
}

/// Whether the filtered words start the branch scan command.
/// What:
///     `fn is_scan_line(filtered: &[String]) -> bool` answers whether the first word is `scan-a-branch`.
/// Why:
///     The branch scan reads its own arguments strictly with Node's parser,
///     so trailing words it refuses must be handed over rather than answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isScanLine = (words: string[]) => words[0] === 'scan-a-branch';
/// ```
fn is_scan_line(filtered: &[String]) -> bool {
    return match filtered.first() {
        Some(first) => first == "scan-a-branch",
        None => false,
    };
}

/// Check that the branch scan's own options and values parse when the help word is left out.
/// What:
///     `fn scan_line_without_help_parses(filtered: &[String]) -> bool` builds the same words without `--help`
///     and lets clap parse them.
/// Why:
///     `scan-a-branch --help extra` is a refusal today,
/// and clap's help action stops before it sees `extra`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return clapParser.tryParse(words.filter((word) => word !== '--help')).ok;
/// ```
fn scan_line_without_help_parses(filtered: &[String]) -> bool {
    // What: `Vec::with_capacity(filtered.len() + 1)` leaves room for the program name and every kept word.
    // Why:  the check parser reads the same command line without the help word.
    let mut argv: Vec<String> = Vec::with_capacity(filtered.len() + 1);
    argv.push(String::from("mvm"));
    for word in filtered {
        if word == "--help" {
            continue;
        }
        argv.push(word.clone());
    }
    // What: `try_get_matches_from(argv)` answers whether every remaining word is valid for the scan.
    // Why:  a trailing word or missing value it refuses belongs to today's strict parser.
    return command().try_get_matches_from(argv).is_ok();
}
