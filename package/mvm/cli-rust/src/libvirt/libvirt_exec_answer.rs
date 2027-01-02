//! What:
//!     Answers `mvm --backend libvirt exec <name> -- <command…>` for a Linux machine,
//!     running the command through the QEMU guest agent and printing today's streams and status without starting Node.
//! Why:
//!     The ordinary exec reads the machine's recorded OS family and shell,
//!     runs one marked command through the guest agent,
//!     and every other case is handed over before libvirt is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/cli.ts, run-exec-command.ts, exec.ts and backend/libvirt/index.ts
//! ```

/// Declare the guest agent request and the helpers its answers need.
/// What:
///     `guest_agent_call` sends one agent command and reads its answer.
/// Why:
///     Every request shares its shape,
///     environment and failure kinds,
///     and each answer needs decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { agentCommand } from './agent-command.ts';
/// ```
#[path = "guest_agent_call.rs"]
mod guest_agent_call;
/// Declare the run that launches one marked command and reads its marked result.
/// What:
///     `guest_command` holds the launch and status loop through the guest agent.
/// Why:
///     The exec answer reads one finished result or today's failure sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestCommand } from './guest-exec.ts';
/// ```
#[path = "guest_command.rs"]
mod guest_command;
/// Declare the failure sentences of a guest agent run.
/// What:
///     `guest_command_texts` words each failure in today's exact lines.
/// Why:
///     A refused launch and a lost result each print several quoted lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestExecLaunchError } from './guest-exec-errors.ts';
/// ```
#[path = "guest_command_texts.rs"]
mod guest_command_texts;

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

/// Import the JSON value type that reads one machine's metadata record.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which would refuse every other shape with its own message.
/// Why:
///     Today's metadata reader checks each field by hand and the record decides the guest's family and shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///home and output streams.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each exec reads its metadata,
///tool variables and libvirt calls from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem reader for one machine's metadata record.
/// What:
///     `std::fs::read_to_string` reads a whole file as UTF-8 text.
///     Its sibling `read` returns raw bytes.
/// Why:
///     A machine's OS family and shell come from its `meta.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.promises.readFile(path, 'utf8').
/// ```
use std::fs;

/// Import the path type that joins the record folder parts.
/// What:
///     `PathBuf` owns a path that can be changed.
///     Its sibling `&Path` is a borrowed view that cannot.
/// Why:
///     One machine's metadata path is built from the home folder,
/// the machine's name and `meta.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: path.join.
/// ```
use std::path::PathBuf;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///which this one becomes when exec answers.
/// Why:
///     The dispatcher prints its status and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the guest agent run and its outcome type.
/// What:
///     `run_guest_command` launches one marked command in a Linux guest and waits for its result,
///     and `GuestCommandOutcome` says whether it ran,
/// failed or is handed over.
///     Their sibling is today's `runGuestCommand`.
/// Why:
///     This module needs one finished result or today's failure sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestCommand } from './guest-exec.ts';
/// ```
use crate::libvirt::libvirt_exec_answer::guest_command::{
    GuestCommandOutcome,
    run_guest_command,
};

/// Import the daemon question shared with the libvirt listing and destroy.
/// What:
///     `probe_daemon` asks whether libvirt's session daemon answers,
///     and `ProbeOutcome` tells an answering daemon from an absent one or a failure.
///     Their sibling is today's `ensureSessionDaemon`.
/// Why:
///     When no daemon answers today's program starts one in its own user unit,
/// which this module hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureSessionDaemon } from './session-daemon.ts';
/// ```
use crate::libvirt::running_virsh_for_libvirt::{
    ProbeOutcome,
    probe_daemon,
};

/// Import the chosen virsh command.
/// What:
///     `tool_command` resolves the `virsh` command from the environment or the host,
///     or nothing when the configured variable is malformed.
///     Its sibling is today's `libvirtTools`.
/// Why:
///     A malformed variable is handed over before anything starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { libvirtTools } from './libvirt-tools.ts';
/// ```
use crate::libvirt::libvirt_tool::tool_command;

/// Import the checks that decide whether the call is the plain case.
/// What:
///     `logging_differs_from_plain` spots another logger level or destination.
///     Its sibling is today's logger configuration.
/// Why:
///     A logger that would speak differently is handed over before libvirt starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loggingDiffersFromPlain } from './destroy-checks.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::logging_differs_from_plain_for;

/// Import the two hand-over checks shared with every backend's commands.
/// What:
///     `names_verbose` and `names_host` tell whether today's program would print a verbose failure or refuse a host alias.
///     Their sibling is the libvirt command runner.
/// Why:
///     Those calls hand over before anything starts or prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostAliasForKind } from './backend/host-backend-kind.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the refusal answer builder.
/// What:
///     `refused` answers exit status one with one `mvm: ` line on standard error and nothing on standard output.
///     Its sibling is the answered exec whose streams were already built.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;

/// Whether one character may follow the first character of a guest name.
/// What:
///     `fn is_guest_name_char` answers whether `character` is an ASCII letter,
///     digit,
///     underscore or hyphen.
///     Its sibling is today's `isVmNameChar`.
/// Why:
///     Today's name rule checks every character after the first against this set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isVmNameChar = (c) => isAlphaNum(c) || c === '_' || c === '-';
/// ```
fn is_guest_name_char(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_' || character == '-';
}

/// Whether today's guest name rule accepts one name.
/// What:
///     `fn valid_guest_name` answers whether the first character is an ASCII letter or digit
///     and every later one is an ASCII letter,
/// digit,
/// underscore or hyphen.
///     Its sibling is today's `validateName` in `@monochromatic-dev/mvm-guest-name`.
/// Why:
///     An invalid name is handed over to today's refusal before libvirt is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isValidVmName = (name) => isAlphaNum(name.charAt(0)) && [...name.slice(1)].every(isVmNameChar);
/// ```
fn valid_guest_name(name: &str) -> bool {
    // What: the name's characters in order.
    // Why:  the first is checked apart from the rest.
    let mut characters = name.chars();
    // What: the first character, or nothing for an empty name.
    // Why:  an empty name fails today's rule.
    let Some(first) = characters.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    return characters.all(is_guest_name_char);
}

/// Read one optional whole number of at least one from a metadata record.
/// What:
///     `fn optional_whole_number` answers nothing when the field is absent,
///     the number when it is a whole number of at least one,
///     and false in the flag when it is any other present value.
///     Its sibling is today's `optionalWholeNumber` in `meta-record.ts`.
/// Why:
///     A record with a broken size field is not usable metadata and today's program refuses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionalWholeNumber(object, field): boolean { if (!(field in object)) return true; const value = object[field]; return typeof value === 'number' && Number.isInteger(value) && value >= 1; }
/// ```
fn optional_whole_number(
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> bool {
    let Some(value) = object.get(field) else {
        return true;
    };
    let Some(number) = value.as_f64() else {
        return false;
    };
    return number.is_finite() && number.fract() == 0.0 && number >= 1.0;
}

/// Read a Linux machine's shell from its metadata record.
/// What:
///     `fn linux_guest_shell` reads `<home>/.local/share/mvm/vms/<name>/meta.json`,
///     requires every field today's `vmMetaRecord` requires,
///     and answers the shell when the recorded OS family is `linux`.
///     Its sibling is today's `readVmMeta` and `vmMetaRecord` in `meta.ts` and `meta-record.ts`.
/// Why:
///     Every other family and every record today's reader refuses is handed over to its own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function linuxGuestShell(name) { const meta = await readVmMeta(join(VMS_DIR, name)); return meta.osFamily === 'linux' ? meta.shell : undefined; }
/// ```
fn linux_guest_shell(
    who: &WhoAsked,
    name: &str,
) -> Option<String> {
    // What: this caller's home folder, or nothing when it is unset or empty.
    // Why:  the machine records are addressed from the home folder.
    let home: &str = who.home().and_then(std::path::Path::to_str)?;
    if home.is_empty() {
        return None;
    }
    // What: the machine's metadata file path.
    // Why:  today's records live under the home folder's `.local/share/mvm/vms`.
    let meta_path: PathBuf = PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(name)
        .join("meta.json");
    // What: the metadata file's text, or nothing when it cannot be read.
    // Why:  an absent record falls back today to the legacy image file, which this module hands over.
    let Ok(text) = fs::read_to_string(meta_path.as_path()) else {
        return None;
    };
    // What: the parsed metadata JSON, or nothing when it is not JSON.
    // Why:  today's reader refuses unusable metadata.
    let Ok(parsed) = serde_json::from_str::<Value>(text.as_str()) else {
        return None;
    };
    // What: the metadata record's object, or nothing for another JSON shape.
    // Why:  today's reader requires a JSON object.
    let object = parsed.as_object()?;
    for field in ["createdAt", "defaultUser", "image", "shell", "osFamily"] {
        // What: this required field's text, or nothing when absent or empty.
        // Why:  a record missing any of them is not usable metadata.
        let value: &str = object.get(field).and_then(Value::as_str)?;
        if value.is_empty() {
            return None;
        }
    }
    // What: the recorded OS family.
    // Why:  only a Linux guest's command runs through this module.
    let os_family: &str = object.get("osFamily").and_then(Value::as_str)?;
    if os_family != "linux" {
        return None;
    }
    // What: the recorded screen mode, when the record carries one.
    // Why:  another value is not usable metadata.
    if let Some(screen) = object.get("screen")
        && !matches!(screen.as_str(), Some("on" | "off"))
    {
        return None;
    }
    // What: the recorded file-transfer route, when the record carries one.
    // Why:  another value is not usable metadata.
    if let Some(file_transfer) = object.get("fileTransfer")
        && !matches!(file_transfer.as_str(), Some("guest-agent" | "virtiofs"))
    {
        return None;
    }
    if !optional_whole_number(object, "memoryGiB") || !optional_whole_number(object, "vcpus") {
        return None;
    }
    return Some(
        object
            .get("shell")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    );
}

/// Answer an `exec` call on the libvirt backend for a Linux machine,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the name,
///     `--stdin` and the guest's words,
///     hands over every form today's program handles differently,
///     asks whether libvirt's session daemon answers,
///     runs the marked command through the QEMU guest agent,
///     and answers the command's own streams and status or today's failure.
///     Its sibling is today's `runExecCommand` with the libvirt backend.
/// Why:
///     `command_line_answer` prints its status and exits with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerLibvirtExec(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word clap required.
    // Why:  today's exec names one machine to run its command in.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether the caller asked to hand this process's standard input to the command.
    // Why:  the guest agent cannot deliver input, so today's program refuses that form.
    if matches.get_flag("stdin") {
        return SizesAnswer::HandOver;
    }
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose report and host-alias refusal are handed over before libvirt starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or route lines elsewhere.
    // Why:  that logger belongs to today's program rather than this module.
    if logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's name rule refuses this name.
    // Why:  today's exec throws its refusal before libvirt is asked.
    if !valid_guest_name(name.as_str()) {
        return SizesAnswer::HandOver;
    }
    // What: the words the caller gave after `--`.
    // Why:  one word is the whole shell line and several are quoted into one.
    let words: Vec<String> = match matches.get_many::<String>("command") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    if words.is_empty() {
        return SizesAnswer::HandOver;
    }
    // What: the Linux guest's shell, or nothing for another family or an unusable record.
    // Why:  every other family's command and every refused record is handed over to today's program.
    let Some(shell) = linux_guest_shell(who, name.as_str()) else {
        return SizesAnswer::HandOver;
    };
    // What: the chosen virsh command, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's refusal, handed over before virsh starts.
    let Some(tool) = tool_command(who) else {
        return SizesAnswer::HandOver;
    };
    // What: whether libvirt's session daemon answers the question.
    // Why:  when none answers today's program starts one in its own user unit.
    match probe_daemon(who, &tool) {
        ProbeOutcome::Answered => {}
        ProbeOutcome::Absent | ProbeOutcome::CannotStart => return SizesAnswer::HandOver,
        ProbeOutcome::Failed {
            message,
        } => {
            return refused(message);
        }
    }
    // What: the guest command's finished result, failure sentence or hand-over.
    // Why:  each outcome becomes today's answer for this call.
    match run_guest_command(who, &tool, name.as_str(), shell.as_str(), words.as_slice()) {
        GuestCommandOutcome::HandOver => return SizesAnswer::HandOver,
        GuestCommandOutcome::Failed {
            message,
        } => return refused(message),
        GuestCommandOutcome::Executed {
            stdout,
            stderr,
            exit_code,
        } => {
            return SizesAnswer::Answered {
                stdout,
                stderr,
                status: exit_code,
            };
        }
    }
}
