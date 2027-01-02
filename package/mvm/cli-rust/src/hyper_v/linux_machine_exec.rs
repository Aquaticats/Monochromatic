//! What:
//!     Runs one command in a ready Linux Hyper-V machine through the PowerShell TCP relay and the local guest ssh client.
//! Why:
//!     The guest's SSH client reaches the machine through the host relay,
//!     its streams pass to the caller while it runs,
//!     and a relay that ends in the middle reports today's unknown-result sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/guest-ssh.ts, relay-session.ts, relay-script.ts and machine-command.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes.
///     Its sibling `str::trim` follows Unicode White_Space.
/// Why:
///     The guest address is trimmed the way today's program trims it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const address = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;
/// Import the path type for the machine's private key path.
use std::path::Path;

/// Import the relay start,
/// liveness and stop helpers.
use super::linux_relay::{
    Relay,
    relay_alive,
    start_relay,
    stop_relay,
};
/// Import the shared notes reader helper for the guest address file.
/// What:
///     `read_host_text` reads `<folder>\guest-ip.txt` over the host connection.
///     Its sibling is today's `readHostText`.
/// Why:
///     The machine's start script wrote its address into that host file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostText } from '../hosts/host-files.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostOs,
    read_host_text,
};

/// Import the configured command parser and the shared shell quoting.
/// What:
///     `command_from_variable` reads a JSON array command or the default,
///     `shell_line_from_words` builds the Linux guest's shell line,
///     and `hyper_v_data_dir` finds the machine key folder.
///     Their sibling is today's `parseToolCommand` and `shellLineFromWords`.
/// Why:
///     The guest ssh command,
/// remote command line and key path follow today's rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseToolCommand } from './libvirt-tools.ts';
/// ```
use crate::hyper_v::hyper_v_exec_answer::host_upload::hyper_v_data_dir;
/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds this process's ending request and answers whether a signal asked to end.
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

/// Import the shared shell quoting.
use crate::reading_words_and_printing::shell_line_from_exec_words::{
    posix_quoted_word,
    shell_line_from_words,
};
/// Import the configured command parser for who asked.
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::command_from_variable_for;
/// Import the shared pump for one started child's streams of who asked.
use crate::starting_programs_and_ssh::running_a_program_with_streamed_output::{
    StartedProgram,
    StderrSink,
    StdoutSink,
    start_streaming_program_for,
    stream_started_program,
};

/// Import the host SSH layer and its configured settings.
/// What:
///     `HostSsh` holds the ssh program and deadlines,
///     `HostReach` and `host_reach` choose the host address options,
///     `run_on_host_power_shell` stops the remote relay,
///     and `HostSshAnswer` carries the address that answered.
///     Their sibling is today's host SSH modules.
/// Why:
///     The relay and guest ssh start through today's configured host ssh words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostReach } from '../hosts/host-address-that-answers.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostReach,
    HostSsh,
    host_reach,
    no_answer_message,
};

/// Environment variable naming the local guest ssh program,
/// copied from `HYPER_V_GUEST_SSH_COMMAND_ENV` in `package/mvm/cli/src/backend/hyper-v/operations.ts:77`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_GUEST_SSH_COMMAND_ENV = 'MVM_HYPER_V_GUEST_SSH_COMMAND';
/// ```
const HYPER_V_GUEST_SSH_COMMAND_ENV: &str = "MVM_HYPER_V_GUEST_SSH_COMMAND";

/// The cloud-init account the Ubuntu cloud image gives a Hyper-V machine,
/// copied from `HYPER_V_GUEST_USER` in `package/mvm/cli/src/backend/hyper-v/guest-user.ts:8`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_GUEST_USER = 'ubuntu';
/// ```
const HYPER_V_GUEST_USER: &str = "ubuntu";

/// Exit status a shell reports for an interrupted command,
/// copied from `SIGINT_EXIT_STATUS` in `package/mvm/cli/src/backend/hyper-v/guest-ssh.ts:26`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGINT_EXIT_STATUS = 130;
/// ```
const SIGINT_EXIT_STATUS: i32 = 130;

/// Seconds between OpenSSH's own signs of life on a guest connection,
/// copied from `ALIVE_INTERVAL_SECONDS` in `package/mvm/cli/src/backend/hyper-v/guest-ssh.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALIVE_INTERVAL_SECONDS = 5;
/// ```
const ALIVE_INTERVAL_SECONDS: u64 = 5;

/// Unanswered signs of life after which a guest ssh connection is taken as dead,
/// copied from `ALIVE_COUNT_MAX` in `package/mvm/cli/src/backend/hyper-v/guest-ssh.ts:32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALIVE_COUNT_MAX = 3;
/// ```
const ALIVE_COUNT_MAX: u64 = 3;

/// Read the configured local guest ssh command.
pub(crate) fn guest_ssh_command(who: &WhoAsked) -> Option<(String, Vec<String>)> {
    return command_from_variable_for(who, HYPER_V_GUEST_SSH_COMMAND_ENV, "ssh");
}

/// Build the local ssh options that reach the guest through the host relay.
fn guest_ssh_options(
    host: &HostSsh,
    alias: &str,
    host_options: &[String],
    port: u16,
) -> Vec<String> {
    let mut proxy_words: Vec<String> = Vec::new();
    proxy_words.push(host.settings.executable.clone());
    proxy_words.extend(host.settings.leading.iter().cloned());
    proxy_words.extend_from_slice(host_options);
    proxy_words.push(String::from("-o"));
    proxy_words.push(String::from("BatchMode=yes"));
    proxy_words.push(String::from("-o"));
    proxy_words.push(String::from("ConnectTimeout=10"));
    proxy_words.push(String::from("-W"));
    proxy_words.push(format!("127.0.0.1:{port}"));
    proxy_words.push(alias.to_owned());
    let mut quoted_words: Vec<String> = Vec::with_capacity(proxy_words.len());
    for word in proxy_words.iter() {
        quoted_words.push(posix_quoted_word(word.as_str()));
    }
    let proxy: String = quoted_words.join(" ");
    let mut options: Vec<String> = Vec::new();
    options.push(String::from("-o"));
    options.push(format!("ProxyCommand={proxy}"));
    options.push(String::from("-o"));
    options.push(String::from("BatchMode=yes"));
    options.push(String::from("-o"));
    options.push(String::from("UserKnownHostsFile=/dev/null"));
    options.push(String::from("-o"));
    options.push(String::from("StrictHostKeyChecking=no"));
    options.push(String::from("-o"));
    options.push(String::from("LogLevel=ERROR"));
    options.push(String::from("-o"));
    options.push(String::from("ConnectTimeout=10"));
    options.push(String::from("-o"));
    options.push(format!("ServerAliveInterval={ALIVE_INTERVAL_SECONDS}"));
    options.push(String::from("-o"));
    options.push(format!("ServerAliveCountMax={ALIVE_COUNT_MAX}"));
    return options;
}

/// Whether OpenSSH's stderr markers say the connection failed rather than the command answering a status.
fn ssh_connection_failed_text(stderr: &str) -> bool {
    let markers: [&str; 9] = [
        "Connection closed by UNKNOWN",
        "Connection closed by remote host",
        "Connection reset by",
        "Broken pipe",
        "Connection timed out during banner exchange",
        "stdio forwarding failed",
        "channel 0: open failed",
        "client_loop: send disconnect",
        "kex_exchange_identification",
    ];
    for marker in markers {
        if stderr.contains(marker) {
            return true;
        }
    }
    return false;
}

/// What one guest ssh call answered.
struct GuestSshAnswer {
    /// Exit status the local ssh client ended with.
    exit_code: i32,
    /// Standard error text,
    /// kept to tell a broken connection from a status.
    stderr: String,
}

/// Tell whether this process's asker asked to end.
/// What:
///     `fn asked_to_end() -> bool` asks this process's `WhoAsked` whether a signal asked it to end.
///     Its sibling is each caller that checks it.
/// Why:
///     The Hyper-V provider still reads this process's value until it takes the caller's,
///     and the abort callback needs a function path rather than a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const askedToEnd = () => WhoAsked.ofThisProcess().askedToEnd();
/// ```
fn asked_to_end() -> bool {
    return WhoAsked::of_this_process().asked_to_end();
}

/// Run the local guest ssh client to completion,
/// forwarding both streams as they arrive.
fn run_guest_ssh(
    host: &mut HostSsh,
    alias: &str,
    name: &str,
    guest_address: &str,
    words: &[String],
    relay: &Relay,
    guest_tool: &(String, Vec<String>),
) -> Result<GuestSshAnswer, String> {
    if asked_to_end() {
        return Ok(GuestSshAnswer {
            exit_code: SIGINT_EXIT_STATUS,
            stderr: String::new(),
        });
    }
    let timeout_ms: u64 = host.settings.command_timeout_ms;
    let reach = host_reach(host, alias, timeout_ms);
    let reach_options: Vec<String> = match reach {
        HostReach::NoneAnswered => {
            return Err(no_answer_message(alias, Option::None, timeout_ms));
        }
        HostReach::AsBefore => Vec::new(),
        HostReach::Answered {
            address: _address,
            options,
        } => options,
    };
    let Some(data_folder) = hyper_v_data_dir(&host.who) else {
        return Err(String::from("no home folder holds the Hyper-V data folder"));
    };
    let key_path = Path::new(data_folder.as_str())
        .join(name)
        .join("id_ed25519")
        .to_string_lossy()
        .into_owned();
    let guest_target: String = format!("{HYPER_V_GUEST_USER}@{guest_address}");
    let remote_command: String = shell_line_from_words(words);
    let mut args: Vec<String> =
        guest_ssh_options(host, alias, reach_options.as_slice(), relay.port);
    args.push(String::from("-i"));
    args.push(key_path);
    args.push(String::from("-T"));
    args.push(guest_target);
    args.push(remote_command);
    let child = match start_streaming_program_for(
        &host.who,
        guest_tool.0.as_str(),
        guest_tool.1.as_slice(),
        args.as_slice(),
        Option::None,
    ) {
        Ok(started) => started,
        Err(_error) => {
            return Err(format!(
                "the guest ssh program {} could not start",
                guest_tool.0
            ));
        }
    };
    let mut should_abort = asked_to_end;
    let answer = stream_started_program(StartedProgram {
        child,
        input: Option::None,
        deadline_ms: Option::None,
        quiet_wait_ms: Option::None,
        abort: Some(&mut should_abort),
        ending: Option::None,
        on_first_output: Option::None,
        stdout: StdoutSink::ForwardTo(host.who.clone()),
        stderr: StderrSink::Collected {
            forward_to: Some(host.who.clone()),
        },
    });
    let exit_code: i32 = if answer.aborted || answer.wait_failure.is_some() {
        SIGINT_EXIT_STATUS
    } else {
        answer.status.unwrap_or(255)
    };
    return Ok(GuestSshAnswer {
        exit_code,
        stderr: answer.stderr_text,
    });
}

/// Run one command in a ready Linux machine and answer its exit status.
/// What:
///     `pub(crate) fn run_linux_command` refuses `--stdin`,
///     reads the guest address,
///     starts the relay,
///     runs the local guest ssh,
///     checks the relay stayed alive and answers the status or today's broken-relay sentence.
///     Its sibling is today's `hyperVExec` for a Linux note.
/// Why:
///     The guest command's streams pass to the caller while it runs and its status becomes this program's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runLinuxMachine({ alias, name, note, words }) { ... }
/// ```
pub(crate) fn run_linux_command(
    host: &mut HostSsh,
    alias: &str,
    name: &str,
    folder: &str,
    words: &[String],
    forward_stdin: bool,
    guest_tool: &(String, Vec<String>),
) -> Result<i32, String> {
    if forward_stdin {
        return Err(String::from(
            "the hyper-v backend cannot hand a guest command this process's standard input: the guest is reached over SSH with no terminal, so write what it reads with mvm push or a shell redirection",
        ));
    }
    let address_path: String = format!("{folder}\\guest-ip.txt");
    let address_text: String = read_host_text(host, alias, HostOs::Windows, address_path.as_str())?;
    let guest_address: String = trim_javascript(address_text.as_str()).to_owned();
    if guest_address.is_empty() {
        return Err(format!(
            "machine {name} on host {alias} has no recorded guest address yet: its start script writes one into {folder}"
        ));
    }
    let mut relay: Relay = start_relay(host, alias, guest_address.as_str())?;
    let outcome: Result<i32, String> = match run_guest_ssh(
        host,
        alias,
        name,
        guest_address.as_str(),
        words,
        &relay,
        guest_tool,
    ) {
        Ok(answer) => {
            if asked_to_end() {
                Ok(answer.exit_code)
            } else if !relay_alive(&mut relay)
                || (answer.exit_code == 255 && ssh_connection_failed_text(answer.stderr.as_str()))
            {
                Err(format!(
                    "the live SSH session holding the relay to machine {name} ended in the middle of the command; the command may still be running in the guest, and its exit code is unknown"
                ))
            } else {
                Ok(answer.exit_code)
            }
        }
        Err(message) => Err(message),
    };
    stop_relay(host, alias, &mut relay);
    return outcome;
}
