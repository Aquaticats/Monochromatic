//! What:
//!     Answers `mvm --backend utm destroy <name>` and its hidden `rm` alias without starting Node,
//!     reading the Mac's notes over SSH,
//!     ending the one machine the note names by its identifier and attempt folder,
//!     removing the note only after the Mac proved the entry and folder gone,
//!     and printing today's failure sentences and status.
//! Why:
//!     A named Linux UTM machine is ended by the note's identity,
//!     never by its name in UTM's list,
//!     and a call naming another form or a starter machine is handed over before any changing command goes out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utm-destroy-operations.ts: destroy
//! ```

/// Declare ending one machine a note names.
#[path = "end_machine.rs"]
mod end_machine;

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
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when the destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///working folder,
///home and output streams.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each UTM destroy reads its hosts,
///settings,
///sockets and notes from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///which this one becomes when the destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the verbose hand-over check.
/// What:
///     `names_verbose` tells whether today's program would print a verbose failure.
///     Its sibling is today's logger check shared with the HostSsh caller.
/// Why:
///     A verbose call prints debug lines this program does not build,
///     so it is handed over before a host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli/src/list-command.ts: namesVerbose
/// ```
use crate::reading_words_and_printing::command_argument_flags::names_verbose;

/// Import the shared refusal builder.
/// What:
///     `refusal` answers status one with any warnings before one `mvm: ` line.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     The host read and the destroy print a thrown failure the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(warnings, message) { return { stdout: '', stderr: `${warnings}mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::answering_host_commands::host_list_answering::refusal;

/// Import the hosts-file selection and its outcomes.
/// What:
///     `HostsSelection` says which hosts to ask or why none can be,
///     and `select_hosts` reads the file and picks them.
///     Their sibling is today's `hostsForBackend` with `askAll: true`.
/// Why:
///     Today's destroy asks the one host offering the backend,
///     and a missing or damaged hosts file is refused before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostsForBackend } from './backend/hosts/config.ts';
/// ```
use crate::files_and_records_of_this_computer::hosts_file_reading::{
    HostsSelection,
    select_hosts_for,
};

/// Import the shared host note reader.
/// What:
///     `HostNote`,
/// `HostOs` and `read_host_notes` read every note standing on the Mac.
///     Their sibling is today's host note module.
/// Why:
///     The destroy matches one name against the notes before it ends anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes } from './backend/hosts/host-note.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    read_host_notes,
};

/// Import the SSH host caller,
/// its settings and the socket folder check.
/// What:
///     `HostSsh` holds settings and warnings,
///     `SshSettings` loads them and `socket_folder` checks the runtime folder.
///     Their sibling is today's host SSH layer.
/// Why:
///     Reading notes and ending the machine are host calls with today's words and limits.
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

/// Import the shared Mac UTM helpers.
/// What:
///     `UtmSettings` loads the `utmctl` limits,
///     `is_mac_starter_note` spots a starter machine,
///     and `remove_note_file` removes a note the Mac proved ended.
///     Their sibling is today's UTM config and end modules.
/// Why:
///     Destroy reads the same settings and removes notes exactly as the listing does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmAliasOf } from './backend/utm/utm-host-lookup.ts';
/// ```
use crate::utm::utm_on_a_mac::{
    UtmSettings,
    is_mac_starter_note,
    remove_note_file,
};

/// Import the one-machine ending flow.
/// What:
///     `end_machine` stops and deletes the noted machine and answers what is left.
///     Its sibling is today's `endUtmMachine` with `tidy: false`.
/// Why:
///     The answer removes the note only when nothing of the machine remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endUtmMachine } from './backend/utm/utm-end.ts';
/// ```
use end_machine::end_machine;

/// Provider word this backend's sweep belongs to,
/// the backend kind word `utm` in `package/mvm/cli/src/backend/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTM_PROVIDER = 'utm';
/// ```
const UTM_PROVIDER: &str = "utm";

/// Answer a `destroy` or `rm` call on the UTM backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the one name word,
///     hands over `--all`,
///     `--verbose`,
///     another `--by` reading,
///     several hosts,
///     a malformed ssh,
///     `utmctl` or socket setting before any host is asked,
///     reads the one Mac's notes,
///     refuses a word with no matching note in today's sentence,
///     hands over a starter machine's note before any changing command,
///     ends the one Linux machine by its note,
///     removes its note and answers today's streams and status.
///     Its sibling is today's `destroy` in `package/mvm/cli/src/backend/utm/utm-destroy-operations.ts:35`.
/// Why:
///     The dispatcher prints this answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerUtmDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every machine is handed over before any host is asked.
    let Some(word) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether the call names `--verbose` before its `--`.
    // Why:  today's verbose logger prints debug lines this program does not build.
    if names_verbose(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  today's identifier and run-name readings are handed over and a name reading runs this flow.
    if let Some(reading) = matches.get_one::<String>("by")
        && reading != "name"
    {
        return SizesAnswer::HandOver;
    }
    // What: every host offering this backend, or why none can be asked.
    // Why:  today's destroy asks the one host and ignores `--host`.
    let hosts = match select_hosts_for(who, UTM_PROVIDER, Option::None) {
        HostsSelection::Ready {
            hosts,
        } => hosts,
        HostsSelection::Refusal {
            message,
        } => return refusal("", message.as_str()),
        HostsSelection::HandOver => return SizesAnswer::HandOver,
    };
    // What: whether the hosts file names not exactly one host for this backend.
    // Why:  several hosts are refused in today's words, which are handed over before any host is asked.
    if hosts.len() != 1 {
        return SizesAnswer::HandOver;
    }
    let entry = match hosts.first() {
        Some(found) => found,
        None => return SizesAnswer::HandOver,
    };
    // What: the loaded SSH settings, or nothing when a variable is malformed.
    // Why:  today's program refuses a malformed variable before its host call.
    let Some(settings) = SshSettings::load_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the loaded UTM settings, or nothing when a variable is malformed.
    // Why:  today's program refuses a malformed `utmctl` variable before any host call.
    let Some(utm_settings) = UtmSettings::load(who) else {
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
    // What: the host caller with this call's caches and warnings.
    // Why:  notes and the end share one alias plan and reach.
    let mut host_ssh: HostSsh = HostSsh::new_for(who, settings);
    // What: the notes standing on the one Mac, or today's host failure.
    // Why:  no command that changes anything goes out before the notes are read.
    let notes: Vec<HostNote> =
        match read_host_notes(&mut host_ssh, entry.alias.as_str(), HostOs::Macos) {
            Ok(found) => found,
            Err(why) => {
                let warnings: String = host_ssh.take_warnings();
                return refusal(warnings.as_str(), why.as_str());
            }
        };
    // What: the first note whose name is the whole word, when one is.
    // Why:  a machine whose name begins the same way is never chosen.
    let mut matched: Option<&HostNote> = Option::None;
    for note in notes.iter() {
        if note.name.as_str() == word.as_str() {
            matched = Some(note);
            break;
        }
    }
    let Some(note) = matched else {
        let warnings: String = host_ssh.take_warnings();
        let message: String = format!(
            "no machine recorded in mvm's notes on this host matches name {word}; nothing is ended, and a machine UTM lists under that name without a note is somebody else's"
        );
        return refusal(warnings.as_str(), message.as_str());
    };
    // What: whether the note names a macOS or Windows starter machine.
    // Why:  ending a starter shuts its guest down over SSH, which this module does not answer.
    if is_mac_starter_note(note.folder.as_str()) {
        return SizesAnswer::HandOver;
    }
    // What: what the Mac still holds after ending the machine, or a thrown failure.
    // Why:  a machine that left something keeps its note.
    let outcome: Option<String> =
        match end_machine(&mut host_ssh, entry.alias.as_str(), &utm_settings, note) {
            Ok(found) => found,
            Err(why) => {
                let warnings: String = host_ssh.take_warnings();
                return refusal(warnings.as_str(), why.as_str());
            }
        };
    if let Some(left) = outcome {
        let warnings: String = host_ssh.take_warnings();
        let uuid_word: &str = note.machine_id.as_deref().unwrap_or("unrecorded");
        let message: String = format!(
            "could not end machine {} (UTM {uuid_word}) on host {}: {left}; the note stays",
            note.name, entry.alias
        );
        return refusal(warnings.as_str(), message.as_str());
    }
    // What: remove the note of the machine the Mac proved gone.
    // Why:  a note goes only after the entry and folder are proven gone.
    if let Err(why) = remove_note_file(&mut host_ssh, entry.alias.as_str(), note.attempt.as_str()) {
        let warnings: String = host_ssh.take_warnings();
        return refusal(warnings.as_str(), why.as_str());
    }
    let warnings: String = host_ssh.take_warnings();
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: warnings,
        status: 0,
    };
}
