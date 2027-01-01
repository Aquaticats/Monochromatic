//! What:
//!     Answers `mvm --backend hyper-v destroy <name>` and its hidden `rm` alias without starting Node,
//!     reading the hosts' notes over SSH,
//!     running today's destroy script on the host,
//!     removing the note only after the host proved the machine and folder gone,
//!     and printing today's info line and failure sentences.
//! Why:
//!     A named Hyper-V machine is ended by the note's identifier and attempt folder,
//!     never by its name on the host,
//!     and a call naming another form,
//!     or a note of another computer or backend,
//!     is handed over before any changing command goes out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/destroy.ts: destroyHyperVMachine and endOneNotedMachine
//! ```

/// Declare the host destroy script and its answer parser.
mod destroy_script;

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
use crate::gcloud_sizes_settings::SizesAnswer;

/// Import the verbose hand-over check.
/// What:
///     `names_verbose` tells whether today's program would print a verbose failure.
///     Its sibling is the host alias check this command does not use,
/// because today's destroy ignores `--host`.
/// Why:
///     A verbose call prints debug lines this program does not build,
///     so it is handed over before a host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli/src/list-command.ts: namesVerbose
/// ```
use crate::beam_list_command::names_verbose;

/// Import the shared destroy refusal and info line builders.
/// What:
///     `refused` answers exit status one with one `mvm: ` line,
///     and `say_info_line` prints one timed info line when it becomes true.
///     Their sibling is the answered destroy with status zero.
/// Why:
///     Every printed byte outside the clock reading matches today's logger and failure report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::destroy_text::{
    refused,
    say_info_line,
};

/// Import the plain-logger check.
/// What:
///     `logging_differs_from_plain` spots another logger level or destination.
///     Its sibling is the plain stdout info line this module prints.
/// Why:
///     Debug lines and other destinations belong to today's logger,
///     so the call is handed over before a host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loggingDiffersFromPlain() { return process.env.MONOCHROMATIC_VERBOSE === 'true' || ['off', 'stderr'].includes(process.env.MONOCHROMATIC_LOG_CONSOLE ?? ''); }
/// ```
use crate::destroy_checks::logging_differs_from_plain;

/// Import the hosts-file selection and its outcomes.
/// What:
///     `HostsSelection` says which hosts to ask or why none can be,
///     and `select_hosts` reads the file and picks them.
///     Their sibling is today's `hostsForBackend` with `askAll: true`.
/// Why:
///     Today's destroy asks every host offering the backend,
///     and a missing or damaged hosts file is refused before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostsForBackend } from './backend/hosts/config.ts';
/// ```
use crate::hosts_file_reading::{
    HostsSelection,
    select_hosts,
};

/// Import the shared Hyper-V host notes and helpers.
/// What:
///     `HYPER_V_PROVIDER` is the backend kind word,
///     `HostNote` and `NoteState` hold a note's fields and state,
///     `read_host_notes` reads and migrates a host's notes,
///     `note_file_path` names the note file to remove,
///     and `remove_host_file` removes it when it stands.
///     Their sibling is today's host note module and Hyper-V destroy.
/// Why:
///     The listing and the destroy read the same notes and remove notes the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes, removeHostNote } from './backend/hosts/host-note.ts';
/// ```
use crate::hyper_v_host_files_and_notes::{
    HYPER_V_PROVIDER,
    HostNote,
    NoteState,
    note_file_path,
    read_host_notes,
    remove_host_file,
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
use crate::reading_provider_records::computer_mark;

/// Import the SSH host caller,
/// its settings and PowerShell call.
/// What:
///     `HostSsh` holds settings and warnings,
///     `SshSettings` loads them,
///     `socket_folder` checks the runtime folder,
///     `run_on_host_power_shell` sends one script over standard input,
///     and `HostCommandAnswer` holds its streams and status.
///     Their sibling is today's host SSH layer.
/// Why:
///     Reading the notes,
/// running the destroy script and removing the note are host calls with today's words and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostPowerShell } from './backend/hosts/host-powershell.ts';
/// ```
use crate::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    SocketFolder,
    SshSettings,
    run_on_host_power_shell,
    socket_folder,
};

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentence quotes the destroy script's masked-less standard error with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderr = answer.stderr.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the destroy script builder and answer parser.
/// What:
///     `destroy_machine_script` builds the host PowerShell that ends the noted machine,
///     and `parse_destroy_outcome` reads its `GONE` or `LEFT` answer.
///     Their sibling is today's `destroyMachineScript` and `parseDestroyOutcome`.
/// Why:
///     The host ends machines only by the note's identifier and attempt folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyMachineScript, parseDestroyOutcome } from './destroy.ts';
/// ```
use destroy_script::{
    destroy_machine_script,
    parse_destroy_outcome,
};

/// Milliseconds the host's destroy script may take,
/// from `deadlineMs: 120_000` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:180`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMs = 120_000;
/// ```
const DESTROY_DEADLINE_MS: u64 = 120_000;

/// Build today's refusal answer for a failure message with any warnings before it.
/// What:
///     `fn refusal` answers status one with `mvm: ` and the message on standard error,
///     after the host warnings already collected.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     Today's logger prints a read warning before the command line prints its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(warnings, message) { return { stdout: '', stderr: `${warnings}mvm: ${message}\n`, status: 1 }; }
/// ```
fn refusal(
    warnings: &str,
    message: &str,
) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{warnings}mvm: {message}\n"),
        status: 1,
    };
}

/// End one noted machine on a host and remove its note once the host proved it gone.
/// What:
///     `fn end_one_noted_machine` runs today's destroy script with its two-minute deadline,
///     refuses a failed status or a `LEFT` answer in today's words,
///     removes the note and prints today's info line.
///     Its sibling is today's `endOneNotedMachine` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:160`.
/// Why:
///     The note stays whenever the host did not prove the machine and its folder gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endOneNotedMachine({ alias, note }) { ... }
/// ```
fn end_one_noted_machine(
    host: &mut HostSsh,
    alias: &str,
    note: &HostNote,
) -> Result<(), String> {
    let machine_id: Option<&str> = if note.state == NoteState::Ready {
        note.machine_id.as_deref()
    } else {
        Option::None
    };
    let script: String = destroy_machine_script(note.folder.as_str(), machine_id);
    let answer: HostCommandAnswer = match run_on_host_power_shell(
        host,
        alias,
        script.as_str(),
        Option::None,
        DESTROY_DEADLINE_MS,
    ) {
        Ok(found) => found,
        Err(error) => return Err(error.message),
    };
    if answer.status != 0 {
        let stderr_trimmed: &str = trim_javascript(answer.stderr.as_str());
        return Err(format!(
            "ending machine {} on host {alias} failed with status {}: {stderr_trimmed}",
            note.name, answer.status
        ));
    }
    if let Some(left) = parse_destroy_outcome(answer.stdout.as_str()) {
        return Err(format!(
            "ending machine {} on host {alias} left {left}; its note stays, and run mvm --backend hyper-v destroy {} again",
            note.name, note.name
        ));
    }
    let path: String = note_file_path(note.attempt.as_str());
    remove_host_file(host, alias, path.as_str())?;
    say_info_line(
        "endOneNotedMachine",
        format!("ended machine {} on host {alias}", note.name),
    );
    return Ok(());
}

/// Answer a `destroy` or `rm` call on the Hyper-V backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the one name word,
///     hands over `--all`,
///     `--verbose`,
///     `--by id`,
///     another logger and a malformed ssh setting before any host is asked,
///     reads every offering host's notes,
///     refuses a word with no matching note in today's sentence,
///     hands over a matched note that does not name this backend and this computer,
///     ends each matched machine in order and prints today's info lines,
///     and answers today's streams and status.
///     Its sibling is today's `destroyHyperVMachine` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:225`.
/// Why:
///     The dispatcher prints this answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerHyperVDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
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
    // What: whether today's logger would print debug lines or route lines elsewhere.
    // Why:  this module prints only the plain stdout info line.
    if logging_differs_from_plain() {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  an identifier reading is handed over and a name reading runs the plain flow.
    if let Some(reading) = matches.get_one::<String>("by")
        && reading != "name"
    {
        return SizesAnswer::HandOver;
    }
    // What: every host offering this backend, or why none can be asked.
    // Why:  today's destroy asks every offering host and ignores `--host`.
    let hosts = match select_hosts(HYPER_V_PROVIDER, Option::None) {
        HostsSelection::Ready {
            hosts,
        } => hosts,
        HostsSelection::Refusal {
            message,
        } => return refused(message),
        HostsSelection::HandOver => return SizesAnswer::HandOver,
    };
    // What: the loaded SSH settings, or nothing when a variable is malformed.
    // Why:  today's program refuses a malformed variable before its host call.
    let Some(settings) = SshSettings::load() else {
        return SizesAnswer::HandOver;
    };
    // What: the socket folder check before any ssh starts.
    // Why:  an unusable runtime folder fails or warns before a host is asked.
    match socket_folder() {
        SocketFolder::Ready {
            folder: _folder,
        } => {}
        SocketFolder::Refusal {
            message,
        } => return refused(message),
        SocketFolder::HandOver => return SizesAnswer::HandOver,
    }
    // What: the mark of this computer, or nothing when it cannot be read.
    // Why:  a note of another computer must not send a changing command from here.
    let Some(mark) = computer_mark() else {
        return SizesAnswer::HandOver;
    };
    // What: the host caller with this call's caches and warnings.
    // Why:  notes and the destroy script share one alias plan and reach.
    let mut host_ssh: HostSsh = HostSsh::new(settings);
    // What: the notes matching the word, each with its host alias.
    // Why:  every host is read before any machine is ended.
    let mut found: Vec<(String, HostNote)> = Vec::new();
    for entry in hosts.iter() {
        // What: the notes standing on this host, or today's wrapped failure.
        // Why:  the word is matched against every note before any machine is ended.
        let notes: Vec<HostNote> = match read_host_notes(&mut host_ssh, entry.alias.as_str()) {
            Ok(found_notes) => found_notes,
            Err(why) => {
                let warnings: String = host_ssh.take_warnings();
                let message: String =
                    format!("reading the notes on host {} failed: {why}", entry.alias);
                return refusal(warnings.as_str(), message.as_str());
            }
        };
        for note in notes {
            if note.name.as_str() == word.as_str() {
                found.push((entry.alias.clone(), note));
            }
        }
    }
    // What: whether no note on any host matched the word.
    // Why:  today's program refuses that call with its own sentence and list command.
    if found.is_empty() {
        let warnings: String = host_ssh.take_warnings();
        let message: String = format!(
            "no Hyper-V machine named {word} is recorded on any host: run mvm --backend hyper-v list"
        );
        return refusal(warnings.as_str(), message.as_str());
    }
    // What: whether every matched note names this backend and this computer.
    // Why:  no command that changes anything goes out for a machine whose note does not say it is ours.
    for (_alias, note) in found.iter() {
        if note.backend != HYPER_V_PROVIDER || note.computer != mark {
            return SizesAnswer::HandOver;
        }
    }
    // What: end each matched machine on its host in order.
    // Why:  today's program ends each match and stops at the first failure.
    for (alias, note) in found.iter() {
        if let Err(message) = end_one_noted_machine(&mut host_ssh, alias.as_str(), note) {
            let warnings: String = host_ssh.take_warnings();
            return refusal(warnings.as_str(), message.as_str());
        }
    }
    let warnings: String = host_ssh.take_warnings();
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: warnings,
        status: 0,
    };
}
