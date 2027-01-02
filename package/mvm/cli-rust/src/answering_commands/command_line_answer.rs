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
/// and its kind.
/// What:
///     `Error` carries the rendered help or refusal,
/// and `ErrorKind::DisplayHelp` names the help answer.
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
use clap::error::{
    Error,
    ErrorKind,
};

/// Import who asked for this command.
/// What:
///     `WhoAsked` holds one caller's words,
/// environment,
/// working folder,
/// home,
/// streams and wish to end.
///     Its sibling is one provider's `answer`,
/// which receives the same value.
/// Why:
///     The dispatcher reads the caller's words and backend default from this value instead of this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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
use crate::answering_commands::backend_refusal::backend_refusal;

/// Import the scan's own parser and answer.
/// What:
///     `answer` reads one `scan-a-branch` command line and answers it or asks for a hand-over,
///     and `ScanAnswer` is either a hand-over or the lines and status the scan prints.
///     Their sibling is this module's general `Answer`,
/// which main prints the same way.
/// Why:
///     A scan handed a listing file answers without Node,
/// and a scan needing a provider's listing stays handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBranchScan } from './branch-scan-main.ts';
/// ```
use crate::answering_commands::scan_a_branch_answer::{
    ScanAnswer,
    answer as scan_a_branch_answer,
};

/// Import the spot-providers answer.
/// What:
///     `answer` builds every line `mvm spot-providers` prints from the spot-machine log.
///     Its sibling is the TypeScript command that stays the log's writer.
/// Why:
///     The command answers without Node,
/// and clap still handles its help and wrong words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printSpotProviders } from './spot-providers-command.ts';
/// ```
use crate::answering_commands::spot_providers_answer::answer as spot_providers_answer;

/// Import the shutdown refusal and answer.
/// What:
///     `refusal` names a backend or host word that has no meaning for shutdown,
///     and `shutdown_answer` asks the account's server to end.
///     Their sibling is the server client answer every other command uses.
/// Why:
///     Shutdown answers itself without resolving a backend or handing the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No TypeScript import: only the Rust program has shutdown.
/// ```
use crate::answering_commands::shutdown_answer::{
    answer as shutdown_answer,
    refusal as shutdown_refusal,
};

/// Import the answer a command gets from the module of its backend.
/// What:
///     `answer_of_the_backend` finds the module for one command and one backend and returns what it says,
///     and `SizesAnswer` says whether it answered or asks for a hand-over.
/// Why:
///     This file reads the command line and does not know the backends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOfTheBackend } from './which-backend-answers-a-command.ts';
/// ```
use crate::answering_commands::which_backend_answers_a_command::answer_of_the_backend;

/// Import the client's server door and its stream handles.
/// What:
///     `ClientStreams` lends the open output and error and names the built program,
///     `asked_for_the_server` reads the switch,
///     `answer_on_server` finds or starts the server and answers its result,
///     `ServerAnswer` names whether it answered,
///     did not take the command or lost it after taking,
///     and `SERVER_LOST_SENTENCE` is the one sentence for the lost answer.
/// Why:
///     One command of one provider goes through the account's server when the switch asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClientStreams, SERVER_LOST_SENTENCE, ServerAnswer, answerOnServer, askedForTheServer } from './server-client-answer.js';
/// ```
use crate::answering_commands::server_client_answer::{
    ClientStreams,
    SERVER_LOST_SENTENCE,
    ServerAnswer,
    answer_on_server,
    asked_for_the_server,
};

/// Import the auto backend's answer.
/// What:
///     `answer` answers an exec from the ready provider record of its machine,
///     and returns nothing for any other command.
///     Its sibling is each provider folder's own answer.
/// Why:
///     The auto backend chooses the recorded provider at run time,
///     so its arm stands here beside the lookup of the backend word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer as autoExecAnswer } from './answering_commands/auto_exec_answer.ts';
/// ```
use crate::answering_commands::auto_exec_answer::answer as auto_exec_answer;

/// Import what an answer module returns.
/// What:
///     `SizesAnswer` is either an answer with both streams and a status or the wish to hand the call over.
/// Why:
///     The two cases become an answer or a hand-over of the whole command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SizesAnswer = { kind: 'answered'; stdout: string; stderr: string; status: number } | { kind: 'handOver' };
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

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
    "--internal-beam-run-commit-template-sweep",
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
    /// A command this program answered itself.
    Answered {
        /// What:
        ///     `stdout` owns every line the command prints on standard output.
        ///     Its sibling is the lines on the error stream.
        /// Why:
        ///     `main` writes it on standard output.
        stdout: String,
        /// What:
        ///     `stderr` owns every line the command prints on standard error.
        ///     Its sibling is the lines on standard output.
        /// Why:
        ///     `main` writes it on standard error.
        stderr: String,
        /// What:
        ///     `status` is the command's exit status.
        ///     Its sibling is each refusal status of the other commands.
        /// Why:
        ///     `main` ends the process with it.
        status: i32,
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

/// Turn one answer's hand-over wish or streams into the whole command line's answer.
/// What:
///     `answer_of_sizes` maps a hand-over wish to `Answer::HandOver`
///     and copies the streams and status into `Answer::Answered`.
/// Why:
///     The shutdown command and the backend answers read the same two shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerOfSizes = (found: SizesAnswer): Answer => found.kind === 'handOver' ? { kind: 'handOver' } : { kind: 'answered', ...found };
/// ```
fn answer_of_sizes(found: SizesAnswer) -> Answer {
    return match found {
        SizesAnswer::HandOver => Answer::HandOver,
        SizesAnswer::Answered {
            stdout,
            stderr,
            status,
        } => Answer::Answered {
            stdout,
            stderr,
            status,
        },
    };
}

/// Answer one issued command line with help,
/// a refusal,
/// or a hand-over.
/// What:
///     `pub(crate) fn answer(who: &WhoAsked) -> Answer` reads the caller's words,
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
pub(crate) fn answer(who: &WhoAsked) -> Answer {
    return answer_with_server(who, None);
}

/// Answer one issued command line,
/// or ask the account's server when the caller supplied its open streams and switch.
/// What:
///     `answer_with_server` is the command line reader with an optional server door.
///     Its sibling `answer` answers inside this process alone.
/// Why:
///     `main` hands the client's open output and error here,
///     and the server's own handler calls `answer` so it never asks another server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerWithServer(who, serverStreams) { ... }
/// ```
pub(crate) fn answer_with_server(
    who: &WhoAsked,
    server_streams: Option<ClientStreams<'_>>,
) -> Answer {
    // What: `read(who.words())?` gives the text words and returns nothing for a non-UTF-8 argument.
    // Why:  a word that is not UTF-8 names no option or command, so it is handed over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const issued = readIssuedCommandLine(who.words); if (issued === undefined) return { kind: 'handOver' };
    // ```
    let Some(issued) = read(who.words()) else {
        return Answer::HandOver;
    };
    // What: a hidden worker word starts its own worker in today's program.
    // Why:  clap does not declare these words, so refusing them would refuse a right call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (INTERNAL_WORDS.includes(rawWords[0])) return { kind: 'handOver' };
    // ```
    if let Some(first) = issued.raw_words.first()
        && INTERNAL_WORDS.contains(&first.as_str())
    {
        return Answer::HandOver;
    }
    // What: `scan-a-branch` reads its own words with today's strict parser and refusal status two.
    // Why:  a handed listing answers without Node, and a call needing a provider's listing stays handed over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (keptWords[0] === 'scan-a-branch') return scanBranchAnswer(keptWords.slice(1));
    // ```
    if issued
        .kept_words
        .first()
        .map(is_scan_a_branch)
        .unwrap_or(false)
    {
        return match scan_a_branch_answer(who, &issued.kept_words[1..]) {
            ScanAnswer::HandOver => Answer::HandOver,
            ScanAnswer::Answered {
                stdout,
                stderr,
                status,
            } => Answer::Answered {
                stdout,
                stderr,
                status,
            },
        };
    }
    // What: whether a `destroy` or `rm` call names `--prefix` or `--no-enforce-one-round` before its `--`.
    // Why:  the Rust destroy answers handle only a plain one-name destroy, so a call naming either sweep word is handed over before any backend answer or side effect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((kept[0] === 'destroy' || kept[0] === 'rm') && rawBeforeBoundary.some((w) => w === '--prefix' || w.startsWith('--prefix=') || w === '--no-enforce-one-round')) return { kind: 'handOver' };
    // ```
    let prefix_boundary: usize = issued
        .raw_words
        .iter()
        .position(is_double_dash)
        .unwrap_or(issued.raw_words.len());
    // What: whether any raw word before `--` is `--prefix`, `--prefix=...` or `--no-enforce-one-round`.
    // Why:  those words alone decide whether a destroy call is handed over here.
    let mut names_prefix: bool = false;
    for argument in issued.raw_words[..prefix_boundary].iter() {
        if argument == "--prefix"
            || argument.starts_with("--prefix=")
            || argument == "--no-enforce-one-round"
        {
            names_prefix = true;
            break;
        }
    }
    if let Some(word) = issued.kept_words.first()
        && (word == "destroy" || word == "rm")
        && names_prefix
    {
        return Answer::HandOver;
    }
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
            // What: `spot-providers` needs no backend and reads only its log.
            // Why:  today's program dispatches it before resolving a backend, so a bogus backend word is ignored too.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (args.cmd === 'spotProviders') { await printSpotProviders(); return; }
            // ```
            if matches.subcommand_name() == Some("spot-providers") {
                return Answer::Answered {
                    stdout: spot_providers_answer(who),
                    stderr: String::new(),
                    status: 0,
                };
            }
            // What: `shutdown` answers itself and refuses a backend or host word in words.
            // Why:  the account's server serves every backend, and the command needs no backend word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (matches.subcommandName === 'shutdown') { const refusal = shutdownRefusal(rawWords, prefixBoundary); if (refusal) return { kind: 'backend', sentence: refusal }; return answered(shutdownAnswer(who)); }
            // ```
            if matches.subcommand_name() == Some("shutdown") {
                if let Some(sentence) = shutdown_refusal(&issued.raw_words, prefix_boundary) {
                    return Answer::Backend {
                        sentence,
                    };
                }
                return answer_of_sizes(shutdown_answer(who, server_streams.as_ref()));
            }
            // What: `rental_conflict_sentence` answers the refusal when both rental words were asked.
            // Why:  `--no-spot` beside `--rental spot` contradicts itself and stops before Node.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const conflict = rentalConflictSentence(matches);
            // if (conflict) return { kind: 'backend', sentence: conflict };
            // ```
            return match crate::reading_words_and_printing::rental_options::rental_conflict_sentence(
                &matches,
            ) {
                Some(sentence) => Answer::Backend {
                    sentence,
                },
                None => match backend_refusal(who, issued.backend_value.as_str()) {
                    Some(sentence) => Answer::Backend {
                        sentence,
                    },
                    // A sizes or Beam listing call answered here was answered here,
                    // and anything else stays handed over unchanged.
                    None => {
                        if let Some(streams) = server_streams
                            && asked_for_the_server(who)
                            && names_gcloud_list(&issued, &matches, who)
                        {
                            match answer_on_server(who, streams) {
                                ServerAnswer::Answered(status) => {
                                    return Answer::Answered {
                                        stdout: String::new(),
                                        stderr: String::new(),
                                        status,
                                    };
                                }
                                ServerAnswer::LostAfterTaking => {
                                    return Answer::Answered {
                                        stdout: String::new(),
                                        stderr: format!("{SERVER_LOST_SENTENCE}\n"),
                                        status: 1,
                                    };
                                }
                                ServerAnswer::NotTaken => {}
                            }
                        }
                        command_answer_of(&issued, &matches, who).unwrap_or(Answer::HandOver)
                    }
                },
            };
        }
        Err(error) => {
            if error.kind() == ErrorKind::DisplayHelp {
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

/// Answer a `sizes`,
/// `list` or `destroy` call from the backend's own answer module,
/// or ask for a hand-over.
/// What:
///     `fn command_answer_of(issued: &IssuedCommandLine, matches: &clap::ArgMatches) -> Option<Answer>`
///     reads the backend word and the command,
///     and answers it through that backend's module.
///     Its sibling is the TypeScript listing that answers every other backend.
/// Why:
///     Only a settled backend and command can be answered from the kept files or one listing call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandAnswerOf(issued, matches) {
///   const backend = issued.backendValue === '' ? process.env.MVM_BACKEND : issued.backendValue;
///   if (matches.subcommandName === 'sizes') return sizesOf(backend, matches.subcommandValues);
///   if (matches.subcommandName === 'list' || matches.subcommandName === 'ls') return backend === 'beam' ? beamList(matches.subcommandValues) : undefined;
///   if (matches.subcommandName === 'destroy' || matches.subcommandName === 'rm') return backend === 'beam' ? beamDestroy(matches.subcommandValues) : undefined;
///   return undefined;
/// }
/// ```
fn command_answer_of(
    issued: &IssuedCommandLine,
    matches: &clap::ArgMatches,
    who: &WhoAsked,
) -> Option<Answer> {
    // What: the backend word the call names, the flag winning over the environment variable.
    // Why:  the kept files belong to the backend this call names.
    let backend_word: String = backend_word_of(issued, who);
    // What: the parsed command word and its options, or nothing for any other command.
    // Why:  only `sizes`, the Beam listing and the Beam destroy are answered here without Node.
    let subcommand = matches.subcommand()?;
    // What: the backend's own listing answer, or nothing when this backend's
    // module never answers here.
    // Why:  each backend reads its own files or calls its own provider and hands
    // over on its own rule.
    // What: the auto backend's answer from a ready provider record, or the named provider's answer.
    // Why:  the auto backend is answered here so the provider table names no answering command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = backendWord === 'auto' ? autoExecAnswer(command, matches, rawWords, who) : answerOfTheBackend(command, backendWord, matches, rawWords, who);
    // ```
    let found: SizesAnswer = if backend_word == "auto" {
        auto_exec_answer(subcommand.0, subcommand.1, issued.raw_words.as_slice(), who)?
    } else {
        answer_of_the_backend(
            subcommand.0,
            backend_word.as_str(),
            subcommand.1,
            issued.raw_words.as_slice(),
            who,
        )?
    };
    // What: whether the kept files were missing or old, so today's program answers.
    // Why:  a hand-over leaves the whole line to today's program.
    if matches!(found, SizesAnswer::HandOver) {
        return None;
    }
    return Some(answer_of_sizes(found));
}

/// The backend word one call names.
/// What:
///     `backend_word_of` reads the flag's value,
/// or `MVM_BACKEND` when the flag is empty.
/// Why:
///     Both the server door and the command answer decide from the one backend word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backendWordOf = (issued, who) => issued.backendValue === '' ? who.environment.get('MVM_BACKEND') ?? '' : issued.backendValue;
/// ```
fn backend_word_of(
    issued: &IssuedCommandLine,
    who: &WhoAsked,
) -> String {
    let mut backend_word: String = issued.backend_value.clone();
    if backend_word.is_empty() {
        backend_word = who
            .environment_text("MVM_BACKEND")
            .unwrap_or_default()
            .to_owned();
    }
    return backend_word;
}

/// Whether one parsed call is `mvm --backend gcloud list` or its `ls` alias.
/// What:
///     `names_gcloud_list` checks the backend word and the subcommand name.
/// Why:
///     Only this command and provider goes through the server in this cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesGcloudList = (issued, matches, who) => backendWordOf(issued, who) === 'gcloud' && (matches.subcommandName === 'list' || matches.subcommandName === 'ls');
/// ```
fn names_gcloud_list(
    issued: &IssuedCommandLine,
    matches: &clap::ArgMatches,
    who: &WhoAsked,
) -> bool {
    let backend_word: String = backend_word_of(issued, who);
    let Some(subcommand) = matches.subcommand() else {
        return false;
    };
    return backend_word == "gcloud" && (subcommand.0 == "list" || subcommand.0 == "ls");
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
    let boundary: usize = raw.iter().position(is_double_dash).unwrap_or(raw.len());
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
