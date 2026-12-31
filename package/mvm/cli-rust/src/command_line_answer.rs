//! What:
//!     Reads one issued command line into text words and the stripped infrastructure flags,
//!     and answers it with clap's help,
//!     clap's refusal,
//!     our backend refusal,
//!     or nothing to hand it over to today's program.
//! Why:
//!     One reading feeds help and refusal alike,
//!     and clap's own message names every wrong word it can see without starting Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answer = (argv: string[]) => clapAnswer(argv) ?? backendAnswer(argv) ?? handOver(argv);
//! ```

/// Import the owned operating-system string type a command line arrives in.
/// What:
///     `OsString` owns one argument exactly as the operating system passed it.
///     Its sibling `String` holds only UTF-8 text,
/// which an argument need not be.
/// Why:
///     `main` receives `std::env::args_os()` values and reads them as text only for parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.argv gives UTF-8 strings; raw bytes come from /proc/self/cmdline.
/// ```
use std::ffi::OsString;

/// Import clap's error type,
/// its kind,
/// its builder and the one declaration of `mvm`.
/// What:
///     `Error` carries the rendered help or refusal,
/// `ErrorKind::DisplayHelp` names the help answer,
/// `Command` describes one command line,
/// and `command()` builds all of `mvm`.
///     Their siblings are the parsed `ArgMatches` and the usage errors,
/// which main prints or refuses.
/// Why:
///     The same declaration gives help and refusals without any sentence copied from today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command } from './index-parsers.ts';
/// import { ErrorKind } from 'clap';
/// ```
use clap::{
    Command,
    error::{
        Error,
        ErrorKind,
    },
};

/// Import the one description of `mvm` and all its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parser } from './index-parsers.ts';
/// ```
use monochromatic_mvm::command_line::command;

/// Import the sentence today's program prints for a missing,
/// retired or unknown backend word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveBackendKind } from './backend/registry.ts';
/// ```
use crate::backend_refusal::backend_refusal;

/// The hidden words today's program answers before its ordinary parser.
/// What:
///     These five words each run a background worker or tunnel process.
///     Their sibling is every ordinary command word,
/// which the parser reads.
/// Why:
///     A call today's program accepts under a hidden word must stay handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli/src/cli.ts and background-sweeps-for-a-command.ts
/// const INTERNAL_WORDS = ['--internal-iap-tunnel', ...];
/// ```
const INTERNAL_WORDS: &[&str] = &[
    "--internal-iap-tunnel",
    "--internal-gcloud-kept-disk-sweep",
    "--internal-run-owned-machine-sweep",
    "--internal-gcloud-gone-run-sweep",
    "--internal-aws-bake",
];

/// What one command line asks this program to do.
/// What:
///     `Help` carries clap's help error,
///     `Refusal` carries clap's parse error,
///     `Backend` carries our backend sentence,
///     and `HandOver` asks `main` to start Node.
///     Their siblings are the printed statuses `main` gives each answer.
/// Why:
///     `main` decides only the stream and exit status;
///     this module decides which answer applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { kind: 'help'; error: ClapError } | { kind: 'refusal'; error: ClapError } | { kind: 'backend'; sentence: string } | { kind: 'handOver' };
/// ```
pub(crate) enum Answer {
    /// A help call clap rendered for standard output.
    Help {
        /// What:
        ///     `error` is clap's rendered help page.
        /// Why:
        ///     `main` prints it with clap's own colour choice.
        error: Error,
    },
    /// A wrong call clap refused for standard error.
    Refusal {
        /// What:
        ///     `error` is clap's rendered refusal.
        /// Why:
        ///     `main` prints it and exits one without starting Node.
        error: Error,
    },
    /// A wrong call refused because its backend word is missing or unknown.
    Backend {
        /// What:
        ///     `sentence` is today's backend refusal without the `mvm: ` prefix.
        /// Why:
        ///     `main` prints one line naming the backend word and the known backends.
        sentence: String,
    },
    /// A call this program does not answer itself.
    HandOver,
}

/// The words one caller issued,
/// split the way today's program splits them before its parser.
/// What:
///     `raw_words` are the arguments before any stripping,
///     `kept_words` are the arguments today's parser receives,
///     and `backend_value` is the last `--backend` value before `--`.
///     Their siblings are the unfiltered bytes and the parsed values,
/// which this crate never reads.
/// Why:
///     Help,
/// refusal and the backend word each read one of these views of the same call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IssuedCommandLine = { rawWords: string[]; keptWords: string[]; backendValue: string };
/// ```
struct IssuedCommandLine {
    /// The caller's words with the program name removed.
    raw_words: Vec<String>,
    /// The words handed to today's parser after the infrastructure flags are removed.
    kept_words: Vec<String>,
    /// The last value given to `--backend` before the `--` boundary,
    /// or empty when none was given.
    backend_value: String,
}

/// Answer one issued command line with help,
/// a refusal,
/// or a hand-over.
/// What:
///     `pub(crate) fn answer(arguments: &[OsString]) -> Answer` reads the words,
///     lets clap parse them,
///     and checks the backend word only after clap accepts the call.
///     Its sibling would return the rendered text itself and lose clap's stream choice.
/// Why:
///     `main` prints clap's answer and exits nonzero without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(args: readonly OsString[]): Answer { ... }
/// ```
pub(crate) fn answer(arguments: &[OsString]) -> Answer {
    // What: `read(arguments)?` gives the text words and returns nothing for a non-UTF-8 argument.
    // Why:  a word that is not UTF-8 names no option or command, so it is handed over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const issued = readIssuedCommandLine(arguments); if (issued === undefined) return { kind: 'handOver' };
    // ```
    let Some(issued) = read(arguments) else {
        return Answer::HandOver;
    };
    if let Some(first) = issued.raw_words.first() {
        if INTERNAL_WORDS.contains(&first.as_str()) {
            // What: a hidden worker word starts its own worker in today's program.
            // Why:  clap does not declare these words, so refusing them would refuse a right call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (INTERNAL_WORDS.includes(rawWords[0])) return { kind: 'handOver' };
            // ```
            return Answer::HandOver;
        }
    }
    let is_scan: bool = issued
        .kept_words
        .first()
        .map(is_scan_a_branch)
        .unwrap_or(false);
    // What: `Vec::with_capacity(...)` leaves room for clap's program name and every kept word.
    // Why:  clap reads argument zero as the program name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['mvm', ...issued.keptWords];
    // ```
    let mut argv: Vec<String> = Vec::with_capacity(issued.kept_words.len() + 1);
    argv.push(String::from("mvm"));
    argv.extend(issued.kept_words.iter().cloned());
    match command().try_get_matches_from(argv) {
        Ok(matches) => {
            // What: the branch scan owns its parser, so every parse it accepts stays handed over.
            // Why:  today's branch scan runs its own strict parser and exit status two.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isScan) return { kind: 'handOver' };
            // ```
            if is_scan {
                return Answer::HandOver;
            }
            // What: `bake-windows-dev-tools` is today's hidden command that names no backend.
            // Why:  today's program runs it before resolving a backend.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (matches.subcommandName === 'bake-windows-dev-tools') return { kind: 'handOver' };
            // ```
            if matches.subcommand_name() == Some("bake-windows-dev-tools") {
                return Answer::HandOver;
            }
            return match backend_refusal(issued.backend_value.as_str()) {
                Some(sentence) => Answer::Backend {
                    sentence,
                },
                None => Answer::HandOver,
            };
        }
        Err(error) => {
            if error.kind() == ErrorKind::DisplayHelp {
                if is_scan && !scan_line_without_help_parses(issued.kept_words.as_slice()) {
                    return Answer::HandOver;
                }
                // What: `Answer::Help(error)` carries clap's help page to print on standard output.
                // Why:  main exits zero after printing it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'help', error };
                // ```
                return Answer::Help {
                    error,
                };
            }
            if is_scan {
                return Answer::HandOver;
            }
            if is_help_call(issued.kept_words.as_slice()) {
                // What: today's parser sees a `--help` word and answers it, even after an unknown word.
                // Why:  refusing this call would refuse one today's program accepts.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (isHelpCall(words)) return { kind: 'handOver' };
                // ```
                return Answer::HandOver;
            }
            // What: `Answer::Refusal(error)` carries clap's own message for standard error.
            // Why:  main prints it and exits one without starting Node.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'refusal', error };
            // ```
            return Answer::Refusal {
                error,
            };
        }
    }
}

/// Read one issued command line,
/// or nothing when an argument is not UTF-8.
/// What:
///     `fn read(arguments: &[OsString]) -> Option<IssuedCommandLine>` converts every argument
///     to owned text and then splits the infrastructure flags off a filtered copy.
///     Its sibling would read straight from `std::env::args()`,
/// which panics on a non-UTF-8 argument.
/// Why:
///     A word that is not UTF-8 names no option or command,
///     so the program hands the whole call over instead of refusing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(arguments: readonly OsString[]): IssuedCommandLine | undefined { ... }
/// ```
fn read(arguments: &[OsString]) -> Option<IssuedCommandLine> {
    // What: `Vec::with_capacity(arguments.len())` allocates room for one string per argument.
    // Why:  every argument is converted before any flag is stripped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawWords: string[] = [];
    // ```
    let mut raw_words: Vec<String> = Vec::with_capacity(arguments.len());
    for argument in arguments {
        // What: `to_str()` borrows the argument as UTF-8 text,
        // or gives nothing when its bytes are not UTF-8.
        // Why:  a word that is not UTF-8 names no option or command, so it is handed over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = argument.toString('utf8'); if (!text) return undefined;
        // ```
        let text: &str = argument.to_str()?;
        raw_words.push(text.to_owned());
    }
    let (kept_words, backend_value) = strip_global_flags(raw_words.as_slice());
    // What: `Some(IssuedCommandLine { ... })` constructs the present variant holding both views.
    // Why:  the caller gets every word plus the backend this call named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rawWords, keptWords: filteredArgs, backendValue };
    // ```
    return Some(IssuedCommandLine {
        raw_words,
        kept_words,
        backend_value,
    });
}

/// Tell whether a word is the `--` boundary.
/// What:
///     `fn is_double_dash(word: &String) -> bool` checks the word spelling.
/// Why:
///     The boundary ends global-flag stripping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDoubleDash = (word: string) => word === '--';
/// ```
fn is_double_dash(word: &String) -> bool {
    return word == "--";
}

/// Tell whether a word is the `scan-a-branch` command.
/// What:
///     `fn is_scan_a_branch(word: &String) -> bool` checks the first kept word.
/// Why:
///     That command keeps its own `--backend` and `--host` for its strict parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isScanABranch = (word: string) => word === 'scan-a-branch';
/// ```
fn is_scan_a_branch(word: &String) -> bool {
    return word == "scan-a-branch";
}

/// Remove the infrastructure flags today's program strips before its parser.
/// What:
///     `fn strip_global_flags(raw: &[String]) -> (Vec<String>, String)` drops `--verbose`,
///     `--backend` and its value,
///     and `--host` and its value before `--`,
///     and answers the kept words with the last captured backend value.
///     Its sibling would leave `--backend libvirt --help` as an unknown option clap refuses.
/// Why:
///     A help call that names a backend is still a help call,
///     and a refusal's backend word is read from the same split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitGlobalFlags(rawArgs: string[], boundary: number): [string[], string] { ... }
/// ```
fn strip_global_flags(raw: &[String]) -> (Vec<String>, String) {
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
    // What: `String::new()` starts an empty backend word,
    // which stands for no backend named.
    // Why:  the last `--backend` before the boundary wins,
    // as it does in today's splitter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let backendValue = '';
    // ```
    let mut backend_value: String = String::new();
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
        // What: the branch scan keeps its own `--backend` and `--host` for its parser.
        // Why:  it owns those flags and reads them itself.
        if kept.first().map(is_scan_a_branch).unwrap_or(false) {
            kept.push(word.clone());
            index += 1;
            continue;
        }
        // What: `--backend VALUE` is two words to drop and remember.
        // Why:  the backend word is stripped before any command's parser sees it.
        if word == "--backend" {
            index += 1;
            backend_value = match raw.get(index) {
                Some(value) => value.clone(),
                None => String::new(),
            };
            index += 1;
            continue;
        }
        // What: `--backend=VALUE` is one word to drop and remember.
        // Why:  the same flag written with an equals sign takes one word.
        if word.starts_with("--backend=") {
            backend_value = word["--backend=".len()..].to_owned();
            index += 1;
            continue;
        }
        // What: `--host VALUE` is two words to drop.
        // Why:  the host alias is not part of any command's parser.
        if word == "--host" {
            index += 2;
            continue;
        }
        // What: `--host=VALUE` is one word to drop.
        // Why:  the same flag written with an equals sign takes one word.
        if word.starts_with("--host=") {
            index += 1;
            continue;
        }
        kept.push(word.clone());
        index += 1;
    }
    // What: answer the filtered words and the captured backend together.
    // Why:  the caller needs both views of one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [kept, backendValue];
    // ```
    return (kept, backend_value);
}

/// Tell whether today's parser sees a help word in this call.
/// What:
///     `fn is_help_call(words: &[String]) -> bool` walks the words after the command,
///     skipping each value a known value option consumes,
///     and answers true at `--help` before `--`.
///     Its sibling is clap's help action,
/// which stops at the first unknown word before `--help`.
/// Why:
///     Today's program accepts such a call and prints help,
///     so this program must hand it over instead of refusing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isHelpCall(words: string[], original: Command, commandName?: string): boolean { ... }
/// ```
fn is_help_call(words: &[String]) -> bool {
    // What: `command()` builds the root declaration and `build()` fills in clap's derived arguments.
    // Why:  the scan reads each command's option values from that declaration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const original = buildCommand();
    // ```
    let mut original: Command = command();
    original.build();
    let command_name: Option<&str> = match words.first() {
        Some(first) => match original.find_subcommand(first.as_str()) {
            Some(_subcommand) => Some(first.as_str()),
            None => None,
        },
        None => None,
    };
    // What: the starting index is one for a known command and zero at the root.
    // Why:  a command's own options begin after its word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = commandName === undefined ? 0 : 1;
    // ```
    let mut index: usize = match command_name {
        Some(_name) => 1,
        None => 0,
    };
    let subcommand: Option<&Command> = match command_name {
        Some(name) => original.find_subcommand(name),
        None => None,
    };
    while index < words.len() {
        let word: &String = &words[index];
        if word == "--" {
            break;
        }
        if word == "--help" {
            // What: `true` says today's parser treats this call as a help request.
            // Why:  the caller hands it over rather than refusing it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return true;
        }
        if word.starts_with("--") {
            let long_name: &str = &word["--".len()..];
            if !long_name.contains('=') {
                if let Some(subcommand) = subcommand {
                    if long_option_takes_value(subcommand, long_name) {
                        index += 2;
                        continue;
                    }
                }
            }
        }
        index += 1;
    }
    // What: `false` says no help word reached today's parser.
    // Why:  clap's refusal then stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// Tell whether one long option of a command takes a value.
/// What:
///     `fn long_option_takes_value(subcommand: &Command, long_name: &str) -> bool`
///     finds the argument whose long name is `long_name` and answers whether it takes a value.
///     Its sibling is the loop in `is_help_call`,
/// which needs that answer to skip one value word.
/// Why:
///     A help word that is another option's value is not a help request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longOptionTakesValue = (subcommand, longName) => subcommand.getArguments().find((arg) => arg.getLong() === longName)?.getAction().takesValues() ?? false;
/// ```
fn long_option_takes_value(
    subcommand: &Command,
    long_name: &str,
) -> bool {
    for argument in subcommand.get_arguments() {
        if argument.get_long() == Some(long_name) {
            return argument.get_action().takes_values();
        }
    }
    // What: `false` says no argument has that long name.
    // Why:  the help scan treats an unknown option as taking no value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// Tell whether the branch scan's own options and values parse when the help word is left out.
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
