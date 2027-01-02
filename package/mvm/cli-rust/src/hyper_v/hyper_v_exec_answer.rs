//! What:
//!     Answers `mvm --backend hyper-v exec <name> -- <command…>` itself for a Linux or Windows machine,
//!     keeping today's streams,
//!     exit statuses and host commands,
//!     and hands every other form over before a host is asked to change or run anything.
//! Why:
//!     The ordinary exec runs a command in a Hyper-V machine without starting Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/run-exec-command.ts, backend/hyper-v/machine-command.ts and operations.ts
//! ```

/// Declare the upload helper for host scripts and the local data folder.
#[path = "host_upload.rs"]
mod host_upload;
/// Declare the Linux machine relay and guest ssh route.
#[path = "linux_machine_exec.rs"]
mod linux_machine_exec;
/// Declare the Linux machine relay.
#[path = "linux_relay.rs"]
mod linux_relay;
/// Declare the PowerShell script builders.
#[path = "powershell_scripts.rs"]
mod powershell_scripts;
/// Declare one Windows exec script attempt.
#[path = "windows_exec_attempt.rs"]
mod windows_exec_attempt;
/// Declare the PowerShell guest script builders.
#[path = "windows_guest_scripts.rs"]
mod windows_guest_scripts;
/// Declare the Windows machine PowerShell Direct route.
#[path = "windows_machine_exec.rs"]
mod windows_machine_exec;
/// Declare the Windows marker reader and guest stop helper.
#[path = "windows_machine_stop.rs"]
mod windows_machine_stop;

/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds this process's ending request and installs its signal handlers.
///     Its sibling is the library's `AskedToEnd`,
/// which holds the ending request alone.
/// Why:
///     The Hyper-V provider still reads this process's value until it takes the caller's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import clap's parsed option values of the `exec` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word,
///     `--stdin` and the guest's words were validated by clap and are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of the command line dispatcher.
/// Why:
///     The dispatcher prints the streams and status this answer carries.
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
///     Each Hyper-V exec reads its commands,
///records,
///hosts and settings from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of the command line dispatcher.
/// Why:
///     The dispatcher prints the streams and status this answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the shared refusal answer builder.
use crate::answering_host_commands::host_list_answering::refusal;
/// Import the verbose hand-over check and the shared refusal builder.
/// What:
///     `names_verbose` tells whether today's program would print Node's inspected error,
///     and `refusal` builds status one with `mvm: ` on standard error.
///     Their sibling is today's command line failure report.
/// Why:
///     Verbose calls hand over before a host is asked,
///     and every thrown failure prints today's prefix and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::reading_words_and_printing::command_argument_flags::names_verbose;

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

/// Import the shared note reader and note types.
/// What:
///     `read_host_notes` reads every note on the host,
///     `HostNote` holds one note and `NoteState` tells ready from making.
///     Their sibling is today's `readHostNotes` and `HostNote`.
/// Why:
///     A machine's note picks its host folder and whether it is Linux or Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes } from './backend/hosts/host-note.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    NoteState,
    read_host_notes,
};

/// Import the shared provider-record check a listing and an exec need before any host is asked.
/// What:
///     `worktrees_for_listing` checks the record folder,
/// waiting sweep line,
/// records,
/// computer mark and ended owners and answers worktree words or nothing.
///     Its sibling is today's `sweepEndedRunMachines` before an exec.
/// Why:
///     A pending sweep line or an ended owner needs today's program,
/// so the call is handed over before a host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepEndedRunMachines } from './backend/run-owned-machines.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;

/// Import the SSH host caller,
/// its settings and the socket folder check.
/// What:
///     `HostSsh` holds settings and warnings,
///     `SshSettings` loads the configured ssh command and bounds,
///     and `SocketFolder` and `socket_folder` check the runtime folder.
///     Their sibling is today's host SSH layer.
/// Why:
///     One command owns one host caller with its cached plans and warnings.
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

/// Import the upload and Linux command helpers.
/// What:
///     `host_scp_command` and `hyper_v_data_dir` name the configured upload command and data folder,
///     `guest_ssh_command` reads the local guest ssh command,
///     `run_linux_command` and `run_windows_command` run one machine's command.
///     Their sibling is today's Hyper-V exec backend.
/// Why:
///     The dispatcher needs both tools before a host is asked and then picks the machine's family by its note folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hyperVExec } from './backend/hyper-v/machine-command.ts';
/// ```
use host_upload::{
    host_scp_command,
    hyper_v_data_dir,
};
/// Import the Linux guest ssh command reader and runner.
use linux_machine_exec::{
    guest_ssh_command,
    run_linux_command,
};
/// Import the Windows PowerShell Direct runner.
use windows_machine_exec::run_windows_command;

/// Provider word this command's sweep belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_PROVIDER = 'hyper-v';
/// ```
const HYPER_V_PROVIDER: &str = "hyper-v";

/// Whether a note's folder names a Windows machine.
/// What:
///     `fn is_windows_machine_note` checks whether the last path part of the folder begins `windows-`.
///     Its sibling is today's `isWindowsMachineFolder`.
/// Why:
///     A Windows machine runs through PowerShell Direct while a Linux machine runs through the relay and guest ssh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWindowsMachineNote(note) { const base = note.folder.slice(Math.max(note.folder.lastIndexOf('\\'), note.folder.lastIndexOf('/')) + 1); return base.startsWith('windows-'); }
/// ```
fn is_windows_machine_note(note: &HostNote) -> bool {
    let slash: Option<usize> = note.folder.rfind('/');
    let backslash: Option<usize> = note.folder.rfind('\\');
    let cut: Option<usize> = match (slash, backslash) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(only), None) | (None, Some(only)) => Some(only),
        (None, None) => Option::None,
    };
    let base: &str = match cut {
        Some(index) => &note.folder[index + 1..],
        None => note.folder.as_str(),
    };
    return base.starts_with("windows-");
}

/// Find the one ready note of a machine by its name on the host.
/// What:
///     `fn ready_note_of` reads the host's notes,
///     finds the one with the machine's name and refuses a missing or unfinished note in today's words.
///     Its sibling is today's `readyNoteOf` with `readHyperVNotes`.
/// Why:
///     A machine is reached only through its ready note's folder and identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readyNoteOf({ alias, name }) { const notes = await readHyperVNotes(alias); ... }
/// ```
fn ready_note_of(
    host: &mut HostSsh,
    alias: &str,
    name: &str,
) -> Result<HostNote, String> {
    let notes: Vec<HostNote> = read_host_notes(host, alias, HostOs::Windows)
        .map_err(|error| return format!("reading the notes on host {alias} failed: {error}"))?;
    let mut found: Option<HostNote> = Option::None;
    for note in notes {
        if note.name == name {
            found = Some(note);
            break;
        }
    }
    let Some(note) = found else {
        return Err(format!(
            "no Hyper-V machine named {name} is recorded on host {alias}: create one with mvm --backend hyper-v create {name}"
        ));
    };
    if note.state != NoteState::Ready {
        return Err(format!(
            "machine {name} on host {alias} has an unfinished create note, so it has no identifier to reach it by yet"
        ));
    }
    return Ok(note);
}

/// Run one command in the machine its note names.
fn run_hyper_v_command(
    host: &mut HostSsh,
    alias: &str,
    name: &str,
    words: &[String],
    forward_stdin: bool,
    scp_command: &(String, Vec<String>),
    guest_tool: &(String, Vec<String>),
) -> Result<i32, String> {
    let note: HostNote = ready_note_of(host, alias, name)?;
    let machine_id: &str = note.machine_id.as_deref().unwrap_or("");
    if is_windows_machine_note(&note) {
        return run_windows_command(
            host,
            alias,
            name,
            note.folder.as_str(),
            machine_id,
            words,
            forward_stdin,
            scp_command,
        );
    }
    return run_linux_command(
        host,
        alias,
        name,
        note.folder.as_str(),
        words,
        forward_stdin,
        guest_tool,
    );
}

/// Answer an `exec` call on the Hyper-V backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the name,
///     `--stdin` and guest words,
///     hands over verbose calls,
///     empty commands,
///     malformed commands and calls whose provider records need today's program,
///     picks the one host and checks its SSH settings and socket folder,
///     then streams one command and answers its status or today's failure.
///     Its sibling is today's `runExecCommand` with the Hyper-V backend.
/// Why:
///     `command_line_answer` prints its status and exits with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerHyperVExec(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if let Err(message) = WhoAsked::of_this_process().watch_for_ending() {
        return refusal("", message.as_str());
    }
    if names_verbose(raw_words) {
        return SizesAnswer::HandOver;
    }
    let words: Vec<String> = match matches.get_many::<String>("command") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    if words.is_empty() {
        return SizesAnswer::HandOver;
    }
    let Some(scp_command) = host_scp_command(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(guest_tool) = guest_ssh_command(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(settings) = SshSettings::load_for(who) else {
        return SizesAnswer::HandOver;
    };
    if hyper_v_data_dir(who).is_none() {
        return SizesAnswer::HandOver;
    }
    if worktrees_for_listing_for(who, HYPER_V_PROVIDER).is_none() {
        return SizesAnswer::HandOver;
    }
    let hosts = match select_hosts_for(who, HYPER_V_PROVIDER, None) {
        HostsSelection::Ready {
            hosts,
        } => hosts,
        HostsSelection::Refusal {
            message,
        } => return refusal("", message.as_str()),
        HostsSelection::HandOver => return SizesAnswer::HandOver,
    };
    if hosts.len() > 1 {
        let names: String = hosts
            .iter()
            .map(|entry| return entry.alias.as_str())
            .collect::<Vec<&str>>()
            .join(", ");
        return refusal(
            "",
            format!(
                "several hosts offer the {HYPER_V_PROVIDER} backend; name one with --host: {names}"
            )
            .as_str(),
        );
    }
    let Some(entry) = hosts.first() else {
        return SizesAnswer::HandOver;
    };
    match socket_folder_for(who) {
        SocketFolder::Ready {
            folder: _folder,
        } => {}
        SocketFolder::Refusal {
            ..
        }
        | SocketFolder::HandOver => return SizesAnswer::HandOver,
    }
    let mut host: HostSsh = HostSsh::new_for(who, settings);
    let result: Result<i32, String> = run_hyper_v_command(
        &mut host,
        entry.alias.as_str(),
        name.as_str(),
        words.as_slice(),
        matches.get_flag("stdin"),
        &scp_command,
        &guest_tool,
    );
    let warnings: String = host.take_warnings();
    return match result {
        Ok(exit_code) => SizesAnswer::Answered {
            stdout: String::new(),
            stderr: warnings,
            status: exit_code,
        },
        Err(message) => refusal(warnings.as_str(), message.as_str()),
    };
}
