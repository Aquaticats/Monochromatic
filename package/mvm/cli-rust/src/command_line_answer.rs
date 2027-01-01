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
use crate::scan_a_branch_answer::{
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
use crate::spot_providers_answer::answer as spot_providers_answer;

/// Import the beam sizes answer.
/// What:
///     `answer` answers `mvm --backend beam sizes` from the kept price list.
///     Its sibling is the TypeScript listing that stays for a missing or old file.
/// Why:
///     The command answers without Node while its kept price list is young.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamSizes } from './backend/beam/sizes.ts';
/// ```
use crate::beam_sizes_answer::answer as beam_sizes_answer;

/// Import the gcloud sizes answer and its hand-over marker.
/// What:
///     `answer` answers `mvm --backend gcloud sizes` from the kept files,
///     and `SizesAnswer` says whether it answered or asks for a hand-over.
///     Their sibling is the TypeScript listing that stays for a missing or old file.
/// Why:
///     The command answers without Node while both kept lists are young.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudSizes } from './backend/gcloud/sizes.ts';
/// ```
use crate::gcloud_sizes_answer::{
    SizesAnswer,
    answer as gcloud_sizes_answer,
};

/// Import the beam list answer.
/// What:
///     `answer` answers `mvm --backend beam list` from one Beam listing call.
///     Its sibling is the TypeScript report that stays for provider-record reads and failures it cannot print.
/// Why:
///     The command answers without Node while no provider record or other read stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::beam_list_answer::answer as beam_list_answer;

/// Import the beam destroy answer.
/// What:
///     `answer` answers `mvm --backend beam destroy <name>` from Beam's listing,
///     delete and record-removal order.
///     Its sibling is the TypeScript command that stays for every other form.
/// Why:
///     The plain destroy answers without Node while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamDestroy } from './backend/beam/destroy-and-list.ts';
/// ```
use crate::beam_destroy_answer::answer as beam_destroy_answer;
/// Import the podman destroy answer.
/// What:
///     `answer` answers `mvm --backend podman destroy <name>` from Podman's delete,
///     confirmation reads and provider-record removal.
///     Its sibling is the listing answer that shares the Podman command runner.
/// Why:
///     The plain destroy answers without Node while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanDestroy } from './backend/podman/lifecycle.ts';
/// ```
use crate::podman_destroy_answer::answer as podman_destroy_answer;

/// Import the beam exec answer.
/// What:
///     `answer` answers `mvm --backend beam exec <name> -- <command…>` by streaming one Beam call,
///     and its sibling is the TypeScript `beamExec` and `runExecCommand` pair.
/// Why:
///     The ordinary exec runs its command without starting Node,
///     and every other form is handed over before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamExec } from './backend/beam/exec.ts';
/// ```
use crate::beam_exec_answer::answer as beam_exec_answer;
/// Import the podman exec answer.
/// What:
///     `answer` answers `mvm --backend podman exec <name> -- <command…>` by streaming one Podman call,
///     and its sibling is the TypeScript `podmanExec`.
/// Why:
///     The ordinary exec runs its command without starting Node,
///     and every other form is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanExec } from './backend/podman/exec.ts';
/// ```
use crate::podman_exec_answer::answer as podman_exec_answer;
/// Import the podman list answer.
/// What:
///     `answer` answers `mvm --backend podman list` from one Podman listing call.
///     Its sibling is the TypeScript report that stays for provider-record reads and failures it cannot print.
/// Why:
///     The command answers without Node while no provider record or other read stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::podman_list_answer::answer as podman_list_answer;

/// Import the gcloud list answer.
/// What:
///     `answer` answers `mvm --backend gcloud list` from Compute Engine's HTTPS reads.
///     Its sibling is the TypeScript listing that stays for hand-overs.
/// Why:
///     The command answers without Node while provider records show no ended owner,
/// no sweep starts and the sign-in and configuration are plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::gcloud_list_answer::answer as gcloud_list_answer;

/// Import the aws destroy answer.
/// What:
///     `answer` answers `mvm --backend aws destroy <name>` from Amazon's signed requests
///     and today's local record and folder removals.
///     Its sibling is the TypeScript command that stays for every other form.
/// Why:
///     The plain destroy answers without Node while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awsDestroy } from './backend/aws/destroy.ts';
/// ```
use crate::aws_destroy_answer::answer as aws_destroy_answer;

/// Import the gcloud destroy answer.
/// What:
///     `answer` answers `mvm --backend gcloud destroy <name>` over Compute Engine's HTTPS reads and writes.
///     Its sibling is the TypeScript destroy that stays for hand-overs.
/// Why:
///     The plain destroy answers without Node and keeps today's lines,
/// status and record removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudDestroy } from './backend/gcloud/destroy-and-list.ts';
/// ```
use crate::gcloud_destroy_answer::answer as gcloud_destroy_answer;

/// Import the aws list answer.
use crate::aws_list_answer::answer as aws_list_answer;

/// Import the libvirt destroy answer.
/// What:
///     `answer` answers `mvm --backend libvirt destroy <name>` and `rm` without Node.
///     Its sibling is the libvirt listing answer.
/// Why:
///     The plain destroy prints today's lines and status while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroy } from './destroy.ts';
/// ```
use crate::libvirt_destroy_answer::answer as libvirt_destroy_answer;
/// Import the libvirt list answer.
/// What:
///     `answer` answers `mvm --backend libvirt list` from one libvirt listing call.
///     Its sibling is the TypeScript report that stays for provider-record reads,
/// daemon starts and failures it cannot print.
/// Why:
///     The command answers without Node while no provider record,
/// daemon start or other read stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::libvirt_list_answer::answer as libvirt_list_answer;

/// Import the libvirt exec answer.
/// What:
///     `answer` answers `mvm --backend libvirt exec` for a Linux machine through the guest agent.
///     Its sibling is today's TypeScript exec that stays for Windows and ReactOS machines.
/// Why:
///     The command runs its guest command without Node while other families and the daemon start stay handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exec } from './exec.ts';
/// ```
use crate::libvirt_exec_answer::answer as libvirt_exec_answer;

/// Import the Hyper-V destroy answer.
/// What:
///     `answer` answers `mvm --backend hyper-v destroy <name>` from notes read over SSH and today's host script.
///     Its sibling is the TypeScript destroy that stays for every case this program hands over.
/// Why:
///     The command ends one named machine without Node while the note and host script are the plain cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyHyperVMachine } from './backend/hyper-v/destroy.ts';
/// ```
use crate::hyper_v_destroy_answer::answer as hyper_v_destroy_answer;
/// Import the Hyper-V list answer.
/// What:
///     `answer` answers `mvm --backend hyper-v list` from the notes and states read over SSH.
///     Its sibling is the TypeScript listing that stays for every case this program hands over.
/// Why:
///     The command answers without Node while the hosts file,
/// socket folder and SSH call are the plain cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::hyper_v_list_answer::answer as hyper_v_list_answer;

/// Import the Hyper-V exec answer.
/// What:
///     `answer` answers `mvm --backend hyper-v exec` for a Linux or Windows machine.
///     Its sibling is the TypeScript exec that stays for every case this program hands over.
/// Why:
///     The command runs its guest command without Node while other forms hand over before a host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hyperVExec } from './backend/hyper-v/machine-command.ts';
/// ```
use crate::hyper_v_exec_answer::answer as hyper_v_exec_answer;

/// Import the UTM listing answer.
/// What:
///     `answer` answers `mvm --backend utm list` from the Mac's notes and UTM's list.
///     Its sibling is the Hyper-V listing answer.
/// Why:
///     The dispatcher hands the parsed call to the backend's own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::utm_list_answer::answer as utm_list_answer;

/// Import the Windows Sandbox list answer.
/// What:
///     `answer` answers `mvm --backend windows-sandbox list` from the notes and open sandboxes read over SSH.
///     Its sibling is the TypeScript listing that stays for every case this program hands over.
/// Why:
///     The command answers without Node while the hosts file,
/// socket folder and SSH call are the plain cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::windows_sandbox_list_answer::answer as windows_sandbox_list_answer;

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
        return match scan_a_branch_answer(&issued.kept_words[1..]) {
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
    // What: whether a `destroy` or `rm` call names `--prefix` before its `--`.
    // Why:  today's parser refuses that word in its own sentence, so the call is handed over before clap refuses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((kept[0] === 'destroy' || kept[0] === 'rm') && rawBeforeBoundary.some((w) => w === '--prefix' || w.startsWith('--prefix='))) return { kind: 'handOver' };
    // ```
    let prefix_boundary: usize = match issued.raw_words.iter().position(is_double_dash) {
        Some(index) => index,
        None => issued.raw_words.len(),
    };
    // What: whether any raw word before `--` is `--prefix` or `--prefix=...`.
    // Why:  that word alone decides whether a destroy call is handed over here.
    let mut names_prefix: bool = false;
    for argument in issued.raw_words[..prefix_boundary].iter() {
        if argument == "--prefix" || argument.starts_with("--prefix=") {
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
            if let Some((_, subcommand)) = matches.subcommand()
                && rental_conflict(subcommand)
            {
                return Answer::Backend {
                    sentence: String::from(
                        "--no-spot asks for a machine the provider keeps and --rental spot asks for spare capacity it may take back, so the two cannot be asked together",
                    ),
                };
            }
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
                    stdout: spot_providers_answer(),
                    stderr: String::new(),
                    status: 0,
                };
            }
            return match backend_refusal(issued.backend_value.as_str()) {
                Some(sentence) => Answer::Backend {
                    sentence,
                },
                None => match command_answer_of(&issued, &matches) {
                    // A sizes or Beam listing call answered here was answered here.
                    Some(answer) => answer,
                    // Anything else stays handed over unchanged.
                    None => Answer::HandOver,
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

/// The rental kind a parsed command asked for,
/// with `--no-spot` read as `on-demand`.
pub(crate) fn rental_of_options(matches: &clap::ArgMatches) -> Option<String> {
    let no_spot: bool = matches
        .try_get_one::<bool>("no-spot")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false);
    if no_spot {
        return Some(String::from("on-demand"));
    }
    return matches
        .try_get_one::<String>("rental")
        .ok()
        .flatten()
        .cloned();
}

/// Whether one parsed command asked for `--no-spot` and `--rental spot` together.
fn rental_conflict(matches: &clap::ArgMatches) -> bool {
    let no_spot: bool = matches
        .try_get_one::<bool>("no-spot")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false);
    if !no_spot {
        return false;
    }
    return matches
        .try_get_one::<String>("rental")
        .ok()
        .flatten()
        .is_some_and(|rental| return rental == "spot");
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
) -> Option<Answer> {
    // What: the backend word the call names, the flag winning over the environment variable.
    // Why:  the kept files belong to the backend this call names.
    let backend_word: String = if issued.backend_value.is_empty() {
        std::env::var("MVM_BACKEND").unwrap_or_default()
    } else {
        issued.backend_value.clone()
    };
    // What: the parsed command word and its options, or nothing for any other command.
    // Why:  only `sizes`, the Beam listing and the Beam destroy are answered here without Node.
    let subcommand = matches.subcommand()?;
    // What: the backend's own listing answer, or nothing when this backend's
    // module never answers here.
    // Why:  each backend reads its own files or calls its own provider and hands
    // over on its own rule.
    let sizes_answer: SizesAnswer = if subcommand.0 == "sizes" {
        if backend_word == "gcloud" {
            gcloud_sizes_answer(subcommand.1)
        } else if backend_word == "beam" {
            beam_sizes_answer(subcommand.1)
        } else {
            return None;
        }
    } else if subcommand.0 == "list" || subcommand.0 == "ls" {
        if backend_word == "beam" {
            beam_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "podman" {
            podman_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "gcloud" {
            gcloud_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "aws" {
            aws_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "libvirt" {
            libvirt_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "hyper-v" {
            hyper_v_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "utm" {
            utm_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "windows-sandbox" {
            windows_sandbox_list_answer(subcommand.1, issued.raw_words.as_slice())
        } else {
            return None;
        }
    } else if subcommand.0 == "destroy" || subcommand.0 == "rm" {
        if backend_word == "beam" {
            beam_destroy_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "podman" {
            podman_destroy_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "gcloud" {
            gcloud_destroy_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "libvirt" {
            libvirt_destroy_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "aws" {
            aws_destroy_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "hyper-v" {
            hyper_v_destroy_answer(subcommand.1, issued.raw_words.as_slice())
        } else {
            return None;
        }
    } else if subcommand.0 == "exec" {
        if backend_word == "beam" {
            beam_exec_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "podman" {
            podman_exec_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "libvirt" {
            libvirt_exec_answer(subcommand.1, issued.raw_words.as_slice())
        } else if backend_word == "hyper-v" {
            hyper_v_exec_answer(subcommand.1, issued.raw_words.as_slice())
        } else {
            return None;
        }
    } else {
        return None;
    };
    return match sizes_answer {
        // The kept files were missing or old, so today's program answers.
        SizesAnswer::HandOver => None,
        // The listing was answered with today's streams and status.
        SizesAnswer::Answered {
            stdout,
            stderr,
            status,
        } => Some(Answer::Answered {
            stdout,
            stderr,
            status,
        }),
    };
}

/// Read one issued command line,
/// or nothing when an argument is not UTF-8./// What:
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
