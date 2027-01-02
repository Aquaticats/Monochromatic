//! What:
//!     Answers a host backend's `list` or `ls` call from the hosts file,
//!     the SSH layer and the shared row printer,
//!     handing over whole before any host is asked for the cases the Rust program does not word.
//! Why:
//!     Hyper-V and Windows Sandbox list the notes of a Windows computer the same way
//!     and differ only in which provider word and machine rows one host answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts and backend/hosts/host-list.ts
//! ```

/// Import clap's parsed option values of the `list` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The optional `--prefix` was validated by clap and is read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether a listing call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when the listing answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the shared provider-record read a listing needs.
/// What:
///     `worktrees_for_listing` checks the record folder,
/// waiting sweep line,
/// records,
/// computer mark and ended owners,
///     and answers the worktree words by machine name.
///     Its sibling is the Beam,
/// Podman and libvirt listings that call the same function.
/// Why:
///     Every listing answers beside plain records and hands over under the same conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///working folder,
///home,
///streams and wish to end.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each host listing reads its records,
///hosts file,
///settings and streams from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the provider-record read for who asked.
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;
/// Import the verbose hand-over check and shared row printer.
/// What:
///     `names_verbose` tells whether today's program would print a verbose failure,
///     and `show_rows` formats today's listing rows and side lines.
///     Their sibling is this module's refusal printer.
/// Why:
///     Verbose failures are handed over before a host is asked and rows keep today's columns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showRows } from './list-command.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::names_verbose;
/// Import the machine data the row printer reads.
use crate::reading_words_and_printing::machine_listing_record::Machine;
/// Import the shared display and machine types.
use crate::reading_words_and_printing::printing_machine_listing_rows::show_rows_for;

/// Import the hosts-file selection and its outcomes.
/// What:
///     `HostsSelection` says which hosts to ask or why none can be,
///     and `select_hosts` reads the file and picks them.
///     Their sibling is today's `hostsForBackend`.
/// Why:
///     A missing or damaged hosts file is refused before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostsForBackend } from './backend/hosts/config.ts';
/// ```
use crate::files_and_records_of_this_computer::hosts_file_reading::{
    HostsSelection,
    select_hosts_for,
};

/// Import the SSH host caller and its settings.
/// What:
///     `HostSsh` holds settings and warnings,
///     `SshSettings` loads them and `socket_folder` checks the runtime folder.
///     Their sibling is today's host SSH module.
/// Why:
///     One listing owns one caller with its caches and warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './backend/hosts/ssh-command-run.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostSsh,
    SocketFolder,
    SshSettings,
    socket_folder_for,
};

/// Whether one word is the `--` boundary between global flags and arguments.
/// What:
///     `fn is_boundary_word(word: &String) -> bool` answers whether the word is `--`.
/// Why:
///     The `--host` reader stops before the `--` boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isBoundaryWord = (word: string) => word === '--';
/// ```
fn is_boundary_word(word: &String) -> bool {
    return word == "--";
}

/// Read the last `--host` value before the `--` boundary.
/// What:
///     `pub(crate) fn host_alias_of(words: &[String]) -> Option<String>` answers the last alias named and nothing when absent or empty.
///     Its sibling is today's `splitGlobalFlags` host value.
/// Why:
///     A host backend accepts `--host` to name its computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostAliasOf(rawArgs) { let selected = ''; ... return selected === '' ? undefined : selected; }
/// ```
pub(crate) fn host_alias_of(words: &[String]) -> Option<String> {
    let boundary: usize = match words.iter().position(is_boundary_word) {
        Some(index) => index,
        None => words.len(),
    };
    let mut host: Option<String> = Option::None;
    let mut index: usize = 0;
    while index < boundary {
        let word: &String = match words.get(index) {
            Some(found) => found,
            None => break,
        };
        if word == "--host" {
            let value: String = match words.get(index + 1) {
                Some(found) => found.clone(),
                None => String::new(),
            };
            host = if value.is_empty() {
                Option::None
            } else {
                Some(value)
            };
            index += 2;
            continue;
        }
        if let Some(value) = word.strip_prefix("--host=") {
            host = if value.is_empty() {
                Option::None
            } else {
                Some(value.to_owned())
            };
            index += 1;
            continue;
        }
        index += 1;
    }
    // What: `host` is the last alias named, or none when absent or empty.
    // Why:  a named host selects one entry from the hosts file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return host;
    // ```
    return host;
}

/// Build today's refusal answer for a message with any warnings before it.
/// What:
///     `pub(crate) fn refusal(warnings: &str, message: &str) -> SizesAnswer` answers status one with `mvm: ` and the message on standard error.
///     Its sibling is the answered listing with status zero.
/// Why:
///     Today's command line prints a thrown failure this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
pub(crate) fn refusal(
    warnings: &str,
    message: &str,
) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{warnings}mvm: {message}\n"),
        status: 1,
    };
}

/// Answer a host backend's `list` or `ls` call from the hosts file and one host.
/// What:
///     `pub(crate) fn answer_host_listing` reads the optional prefix,
///     hands over verbose calls and calls whose provider records need Node,
///     picks the host,
///     loads settings and the socket folder before `ssh` starts,
///     lists the host through the backend's own function and prints today's rows or failure.
///     Its sibling is today's `printListing` with a host backend.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerHostList(matches, rawWords, provider, listOnHost) { ... }
/// ```
pub(crate) fn answer_host_listing(
    matches: &ArgMatches,
    raw_words: &[String],
    provider: &str,
    list_on_host: fn(&mut HostSsh, &str) -> Result<Vec<Machine>, String>,
) -> SizesAnswer {
    return answer_host_listing_for(
        &WhoAsked::of_this_process(),
        matches,
        raw_words,
        provider,
        list_on_host,
    );
}

/// Answer a host backend's `list` or `ls` call from the hosts file and one host of who asked.
/// What:
///     `answer_host_listing_for` reads who asked's records,
///hosts file,
///settings and streams and lists the host through the backend's own function.
///     Its sibling `answer_host_listing` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server list their own hosts with their own environment and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerHostListingFor(who, matches, rawWords, provider, listOnHost) { ... }
/// ```
pub(crate) fn answer_host_listing_for(
    who: &WhoAsked,
    matches: &ArgMatches,
    raw_words: &[String],
    provider: &str,
    list_on_host: fn(&mut HostSsh, &str) -> Result<Vec<Machine>, String>,
) -> SizesAnswer {
    // What: the optional prefix clap validated.
    // Why:  a listing with it names only one round's machines.
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: the host alias the call named, when any.
    // Why:  a named host selects one entry from the hosts file.
    let host_name: Option<String> = host_alias_of(raw_words);
    // What: the worktree words by machine name, or a hand-over when the records need today's program.
    // Why:  all listings share these record checks and differ only in the provider word.
    let Some(worktrees) = worktrees_for_listing_for(who, provider) else {
        return SizesAnswer::HandOver;
    };
    // What: the hosts to ask or why none can be asked.
    // Why:  a missing or damaged hosts file is refused before any host is asked.
    let hosts = match select_hosts_for(who, provider, host_name.as_deref()) {
        HostsSelection::Ready {
            hosts,
        } => hosts,
        HostsSelection::Refusal {
            message,
        } => return refusal("", message.as_str()),
        HostsSelection::HandOver => return SizesAnswer::HandOver,
    };
    if hosts.len() != 1 {
        // Several hosts offering the backend are asked together in today's program; hand that case over before any host is asked.
        return SizesAnswer::HandOver;
    }
    let entry = match hosts.first() {
        Some(found) => found,
        None => return SizesAnswer::HandOver,
    };
    // What: the loaded SSH settings, or a hand-over when a variable is malformed.
    // Why:  today's program refuses a malformed variable before its host call.
    let Some(settings) = SshSettings::load_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the socket folder check before any ssh starts.
    // Why:  an unusable runtime folder fails or warns before a host is asked.
    match socket_folder_for(who) {
        SocketFolder::Ready {
            folder: _folder,
        } => {}
        SocketFolder::Refusal {
            message,
        } => return refusal("", message.as_str()),
        SocketFolder::HandOver => return SizesAnswer::HandOver,
    }
    // What: the host caller with this listing's caches and warnings.
    // Why:  notes, states and clean-up share one alias plan and reach.
    let mut host_ssh: HostSsh = HostSsh::new_for(who, settings);
    let machines: Vec<Machine> = match list_on_host(&mut host_ssh, entry.alias.as_str()) {
        Ok(found) => found,
        Err(why) => {
            let warnings: String = host_ssh.take_warnings();
            let wrapped: String = format!("no host answered: host {}: {why}", entry.alias);
            return refusal(warnings.as_str(), wrapped.as_str());
        }
    };
    let warnings: String = host_ssh.take_warnings();
    return match show_rows_for(
        who,
        machines.as_slice(),
        prefix.as_deref(),
        true,
        &worktrees,
    ) {
        Ok((stdout, side_stderr)) => SizesAnswer::Answered {
            stdout,
            stderr: format!("{warnings}{side_stderr}"),
            status: 0,
        },
        Err(message) => refusal(warnings.as_str(), message.as_str()),
    };
}
