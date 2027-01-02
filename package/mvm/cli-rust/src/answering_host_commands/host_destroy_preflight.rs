//! What:
//!     Reads the one name word and the guards every host destroy answer shares before one machine is ended:
//!     verbose and logger settings,
//!     the `--by` reading,
//!     the hosts offering the backend,
//!     SSH settings,
//!     the socket folder and this computer's mark.
//! Why:
//!     Hyper-V destroy and Windows Sandbox destroy refuse and hand over the same option and environment cases
//!     in the same order before they read any host.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the opening of destroyHyperVMachine and destroyWindowsSandbox before the host call
//! ```

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word and the `--by` option were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered,
/// refused or is handed over.
///     Its sibling is the general answer type of every command.
/// Why:
///     The preflight answers a refusal or asks for a hand-over without the caller knowing its details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the verbose hand-over check.
/// What:
///     `names_verbose` tells whether today's program would print a verbose failure.
///     Its sibling is the logging switch check this module also does.
/// Why:
///     A verbose call prints debug lines this program does not build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli/src/list-command.ts: namesVerbose
/// ```
use crate::reading_words_and_printing::command_argument_flags::names_verbose;

/// Import the plain-logger check.
/// What:
///     `logging_differs_from_plain` spots another logger level or destination.
///     Its sibling is a verbose call this module also hands over.
/// Why:
///     Debug lines and other destinations belong to today's logger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loggingDiffersFromPlain() { return process.env.MONOCHROMATIC_VERBOSE === 'true' || ['off', 'stderr'].includes(process.env.MONOCHROMATIC_LOG_CONSOLE ?? ''); }
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::logging_differs_from_plain_for;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///working folder,
///home,
///streams and wish to end.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each host destroy reads its logger setting,
///hosts file,
///settings and socket folder from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared refusal builder.
/// What:
///     `refusal` answers status one with any warnings before one `mvm: ` line.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     A missing or several hosts are refused in today's words before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(warnings, message) { return { stdout: '', stderr: `${warnings}mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::answering_host_commands::host_list_answering::refusal;

/// Import the hosts-file selection and its outcomes.
/// What:
///     `HostEntry` holds one host and its backends,
///     `HostsSelection` says which hosts to ask or why none can be,
///     and `select_hosts` reads the file and picks them.
///     Their sibling is today's `hostsForBackend`.
/// Why:
///     Each destroy asks the hosts offering its backend and refuses a host problem before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostsForBackend } from './backend/hosts/config.ts';
/// ```
use crate::files_and_records_of_this_computer::hosts_file_reading::{
    HostEntry,
    HostsSelection,
    select_hosts_for,
};

/// Import the mark of this computer.
/// What:
///     `computer_mark` answers this computer's stable mark from `/etc/machine-id` or its host name,
///     and nothing when neither can be read.
///     Its sibling is today's `computerMark`.
/// Why:
///     A note ends a machine only when it says the machine was made on this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { computerMark } from './backend/computer-mark.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::computer_mark;

/// Import the SSH settings and socket folder check.
/// What:
///     `SshSettings` loads the ssh program and its bounds,
///     `socket_folder` checks the runtime folder and then `SocketFolder` holds its outcomes.
///     Their sibling is today's host SSH layer.
/// Why:
///     A malformed setting hands over and an unusable socket folder is refused before any ssh starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostSocketFolder } from './backend/hosts/socket.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    SocketFolder,
    SshSettings,
    socket_folder_for,
};

/// What the opening of a host destroy call settled.
/// What:
///     `DestroyStart` holds the one name word,
///     the hosts to ask,
///     the loaded SSH settings and this computer's mark.
///     Its sibling is today's parsed arguments,
/// hosts list and settings.
/// Why:
///     An answer that may reach a host needs all four before its first host call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DestroyStart = { word: string; hosts: HostEntry[]; settings: SshSettings; mark: string };
/// ```
pub(crate) struct DestroyStart {
    /// The one name word the destroy named.
    pub(crate) word: String,
    /// Every host offering the backend,
    /// in file order.
    pub(crate) hosts: Vec<HostEntry>,
    /// Loaded SSH program and bounds.
    pub(crate) settings: SshSettings,
    /// This computer's mark.
    pub(crate) mark: String,
}

/// What opening a host destroy call came to.
/// What:
///     `Ready` carries the settled start,
///     and `Answered` carries a hand-over or a refusal to return.
///     Its sibling is the host destroy answers' two outcomes.
/// Why:
///     The caller returns the answer unchanged or goes on with one settled start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DestroyBeginning = { kind: 'ready'; start: DestroyStart } | { kind: 'answered'; answer: SizesAnswer };
/// ```
pub(crate) enum DestroyBeginning {
    /// The call may go on to its hosts.
    Ready {
        /// Settled word,
        /// hosts,
        /// settings and mark.
        start: DestroyStart,
    },
    /// The call was refined or handed over whole.
    Answered {
        /// The answer to print and exit with.
        answer: SizesAnswer,
    },
}

/// Run every guard a host destroy call shares before it asks a host.
/// What:
///     `pub(crate) fn begin_destroy` reads the name word,
///     hands over `--all`,
///     `--verbose`,
///     another logger,
///     another `--by` reading and malformed settings or hand-over cases,
///     selects the hosts offering the backend and refuses several when `single_host` is set,
///     and reads this computer's mark.
///     Its sibling is today's option and host-selection checks in each destroy command.
/// Why:
///     Both host destroys refuse and hand over the same cases in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beginDestroy(matches, rawWords, provider, singleHost): DestroyBeginning { ... }
/// ```
pub(crate) fn begin_destroy(
    matches: &ArgMatches,
    raw_words: &[String],
    provider: &str,
    single_host: bool,
) -> DestroyBeginning {
    return begin_destroy_for(
        &WhoAsked::of_this_process(),
        matches,
        raw_words,
        provider,
        single_host,
    );
}

/// Run every guard a host destroy call shares before it asks a host for who asked.
/// What:
///     `begin_destroy_for` reads who asked's logger setting,
///hosts file,
///settings and socket folder and settles the destroy start.
///     Its sibling `begin_destroy` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server keep their own hosts files,
///settings and socket folders apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beginDestroyFor(who, matches, rawWords, provider, singleHost): DestroyBeginning { ... }
/// ```
pub(crate) fn begin_destroy_for(
    who: &WhoAsked,
    matches: &ArgMatches,
    raw_words: &[String],
    provider: &str,
    single_host: bool,
) -> DestroyBeginning {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every machine is handed over before any host is asked.
    let Some(word) = matches.get_one::<String>("name").cloned() else {
        return DestroyBeginning::Answered {
            answer: SizesAnswer::HandOver,
        };
    };
    // What: whether the call names `--verbose` before its `--`.
    // Why:  today's verbose logger prints debug lines this program does not build.
    if names_verbose(raw_words) {
        return DestroyBeginning::Answered {
            answer: SizesAnswer::HandOver,
        };
    }
    // What: whether today's logger would print debug lines or route lines elsewhere.
    // Why:  these modules print only the plain stdout info line.
    if logging_differs_from_plain_for(who) {
        return DestroyBeginning::Answered {
            answer: SizesAnswer::HandOver,
        };
    }
    // What: the `--by` reading, when one was written.
    // Why:  another reading than a name is handed over and a name reading runs the plain flow.
    if let Some(reading) = matches.get_one::<String>("by")
        && reading != "name"
    {
        return DestroyBeginning::Answered {
            answer: SizesAnswer::HandOver,
        };
    }
    // What: the hosts offering this backend, or why none can be asked.
    // Why:  a host problem is refused or handed over before any host is asked.
    let hosts: Vec<HostEntry> = match select_hosts_for(who, provider, Option::None) {
        HostsSelection::Ready {
            hosts,
        } => hosts,
        HostsSelection::Refusal {
            message,
        } => {
            return DestroyBeginning::Answered {
                answer: refusal("", message.as_str()),
            };
        }
        HostsSelection::HandOver => {
            return DestroyBeginning::Answered {
                answer: SizesAnswer::HandOver,
            };
        }
    };
    // What: whether several hosts offer a backend whose destroy reaches only one.
    // Why:  today's program refuses that call before any host is asked.
    if single_host && hosts.len() > 1 {
        let mut aliases: Vec<&str> = Vec::new();
        for entry in hosts.iter() {
            aliases.push(entry.alias.as_str());
        }
        let message: String = format!(
            "several hosts offer the {provider} backend; name one with --host: {}",
            aliases.join(", ")
        );
        return DestroyBeginning::Answered {
            answer: refusal("", message.as_str()),
        };
    }
    // What: the loaded SSH settings.
    // Why:  today's program refuses a malformed variable before its host call, and this program hands that over.
    let Some(settings) = SshSettings::load_for(who) else {
        return DestroyBeginning::Answered {
            answer: SizesAnswer::HandOver,
        };
    };
    // What: the socket folder check before any ssh starts.
    // Why:  an unusable runtime folder fails or warns before a host is asked.
    match socket_folder_for(who) {
        SocketFolder::Ready {
            folder: _folder,
        } => {}
        SocketFolder::Refusal {
            message,
        } => {
            return DestroyBeginning::Answered {
                answer: refusal("", message.as_str()),
            };
        }
        SocketFolder::HandOver => {
            return DestroyBeginning::Answered {
                answer: SizesAnswer::HandOver,
            };
        }
    }
    // What: the mark of this computer.
    // Why:  a note of another computer must not send a changing command from here.
    let Some(mark) = computer_mark() else {
        return DestroyBeginning::Answered {
            answer: SizesAnswer::HandOver,
        };
    };
    return DestroyBeginning::Ready {
        start: DestroyStart {
            word,
            hosts,
            settings,
            mark,
        },
    };
}
