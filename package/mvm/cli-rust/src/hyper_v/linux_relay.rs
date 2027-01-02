//! What:
//!     Starts and stops the PowerShell TCP relay that carries a Linux Hyper-V machine's guest ssh.
//! Why:
//!     The relay listens on the host and the local guest ssh reaches the guest through it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/relay-script.ts and relay-session.ts
//! ```

/// Import the helper that gives a started program who asked's environment and folder.
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::configure_command_for;
/// Import the host SSH layer.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostReach,
    HostSsh,
    host_reach,
    no_answer_message,
    run_on_host_power_shell,
};
/// Import JavaScript's own whitespace trim.
use monochromatic_javascript_text::trim_javascript;
/// Import who asked for the command,
/// whose standard error hears the relay.
use monochromatic_who_asked_for_a_command::WhoAsked;
/// Import the stream reader and writer traits.
use std::io::{
    Read,
    Write as _,
};
/// Import the process builder,
/// child handle and stream wiring.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the atomic flag and ordering for showing relay errors after listening.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the shared buffers and thread spawner for the relay streams.
use std::sync::{
    Arc,
    Mutex,
};
/// Import the thread spawner.
use std::thread;
/// Import the clock span types for relay polling.
use std::time::{
    Duration,
    Instant,
};

/// Milliseconds a relay's own guest connect may take,
/// copied from `RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/relay-script.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS = 1_500;
/// ```
const RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS: u64 = 1_500;

/// Milliseconds a relay with no connection stays alive,
/// copied from `RELAY_IDLE_EXIT_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/relay-script.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELAY_IDLE_EXIT_MILLISECONDS = 30_000;
/// ```
const RELAY_IDLE_EXIT_MILLISECONDS: u64 = 30_000;

/// How many connections a relay serves at once,
/// copied from `RELAY_MAX_CONNECTIONS` in `package/mvm/cli/src/backend/hyper-v/relay-script.ts:33`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELAY_MAX_CONNECTIONS = 8;
/// ```
const RELAY_MAX_CONNECTIONS: u32 = 8;

/// Milliseconds one connection may carry no bytes either way before it is closed,
/// copied from `RELAY_CONNECTION_IDLE_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/relay-script.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELAY_CONNECTION_IDLE_MILLISECONDS = 30_000;
/// ```
const RELAY_CONNECTION_IDLE_MILLISECONDS: u64 = 30_000;

/// Milliseconds between looks for the relay's listening line,
/// copied from `RELAY_START_POLL_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/relay-session.ts:44`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELAY_START_POLL_MILLISECONDS = 50;
/// ```
const RELAY_START_POLL_MILLISECONDS: u64 = 50;

/// Milliseconds a relay starts within before it is taken as unready,
/// copied from `RELAY_START_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/relay-session.ts:60`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELAY_START_MILLISECONDS = 20_000;
/// ```
const RELAY_START_MILLISECONDS: u64 = 20_000;

/// How many times a relay start is tried before giving up,
/// copied from `RELAY_START_ATTEMPTS` in `package/mvm/cli/src/backend/hyper-v/relay-session.ts:65`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELAY_START_ATTEMPTS = 3;
/// ```
const RELAY_START_ATTEMPTS: usize = 3;

/// What the relay's first line names.
pub(crate) struct Relay {
    /// The ssh process holding the relay on the host.
    child: Child,
    /// Loopback port the relay listens on.
    pub(crate) port: u16,
    /// Process number of the relay on the host.
    pid: u32,
}

/// Whether the relay's ssh process still runs.
pub(crate) fn relay_alive(relay: &mut Relay) -> bool {
    let state = relay.child.try_wait();
    return match state {
        Ok(Some(_status)) => false,
        Ok(None) => true,
        Err(_error) => false,
    };
}

/// Parse a relay's listening line from its standard output so far.
fn parse_relay_listening(stdout: &str) -> Option<(u16, u32)> {
    for line in stdout.split('\n') {
        let trimmed: String = trim_javascript(line).to_owned();
        let Some(rest) = trimmed.strip_prefix("RELAY_LISTENING ") else {
            continue;
        };
        let parts: Vec<&str> = rest.split(' ').collect();
        if parts.len() != 2 {
            continue;
        }
        if !digits_only(parts[0]) || !digits_only(parts[1]) {
            continue;
        }
        let Ok(port) = parts[0].parse::<u16>() else {
            continue;
        };
        let Ok(pid) = parts[1].parse::<u32>() else {
            continue;
        };
        return Some((port, pid));
    }
    return Option::None;
}

/// Whether every character of a word is an ASCII digit and the word is nonempty.
fn digits_only(text: &str) -> bool {
    return !text.is_empty() && text.bytes().all(|byte| return byte.is_ascii_digit());
}

/// Read one process pipe into a shared text buffer,
/// forwarding the bytes to the standard error of whoever asked once `forward_when` is true.
fn collect_pipe_text<R: Read + Send + 'static>(
    mut pipe: R,
    buffer: Arc<Mutex<Vec<u8>>>,
    forward_when: Option<(WhoAsked, Arc<AtomicBool>)>,
) {
    let mut piece = [0u8; 8_192];
    loop {
        let result = pipe.read(piece.as_mut_slice());
        let count: usize = match result {
            Ok(0) => break,
            Ok(found) => found,
            Err(_error) => break,
        };
        if let Ok(mut held) = buffer.lock() {
            held.extend_from_slice(&piece[..count]);
        }
        if let Some((who, forwarding)) = forward_when.as_ref()
            && forwarding.load(Ordering::Relaxed)
        {
            let _ = who.write_error(&piece[..count]);
        }
    }
}

/// Build the PowerShell relay script today's program starts.
fn relay_script(guest_address: &str) -> String {
    let csharp: String = RELAY_CSHARP
        .replace(
            "__MAX_CONNECTIONS__",
            RELAY_MAX_CONNECTIONS.to_string().as_str(),
        )
        .replace(
            "__CONNECT_TIMEOUT__",
            RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS
                .to_string()
                .as_str(),
        )
        .replace(
            "__IDLE_EXIT__",
            RELAY_IDLE_EXIT_MILLISECONDS.to_string().as_str(),
        )
        .replace(
            "__CONNECTION_IDLE__",
            RELAY_CONNECTION_IDLE_MILLISECONDS.to_string().as_str(),
        );
    let source_base64: String =
        crate::starting_programs_and_ssh::ssh_to_a_host::base64_encode(csharp.as_bytes());
    let quoted_address: String =
        crate::starting_programs_and_ssh::notes_on_a_host::power_shell_quote(guest_address);
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("# mvm-relay"));
    lines.push(String::from("$ErrorActionPreference = 'Stop'"));
    lines.push(format!(
        "$mvmSource = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{source_base64}'))"
    ));
    lines.push(String::from("Add-Type -TypeDefinition $mvmSource"));
    lines.push(format!("[void][MvmRelay]::Run({quoted_address}, 22)"));
    return lines.join("\n");
}

/// The C# relay class with the numbers filled in by `relay_script`.
const RELAY_CSHARP: &str = include_str!("relay_program.cs");

/// Start one live relay SSH session to the host.
pub(crate) fn start_relay(
    host: &mut HostSsh,
    alias: &str,
    guest_address: &str,
) -> Result<Relay, String> {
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
    let mut last_error: Option<String> = Option::None;
    for _attempt in 0..RELAY_START_ATTEMPTS {
        let script: String = relay_script(guest_address);
        let mut args: Vec<String> = host.settings.leading.clone();
        args.extend_from_slice(reach_options.as_slice());
        args.push(String::from("-o"));
        args.push(String::from("BatchMode=yes"));
        args.push(String::from("-o"));
        args.push(String::from("ConnectTimeout=10"));
        args.push(String::from("-T"));
        args.push(alias.to_owned());
        args.push(String::from("powershell"));
        args.push(String::from("-NoProfile"));
        args.push(String::from("-NonInteractive"));
        args.push(String::from("-Command"));
        args.push(String::from("-"));
        let mut command = Command::new(host.settings.executable.as_str());
        command.args(args.as_slice());
        configure_command_for(&host.who, &mut command);
        command.stdin(Stdio::piped());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        let started = command.spawn();
        let Ok(mut child) = started else {
            last_error = Some(String::from("relay did not listen: "));
            continue;
        };
        if let Some(mut input) = child.stdin.take() {
            let _ = input.write_all(script.as_bytes());
            let _ = input.flush();
        }
        let stdout_buffer: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
        let stderr_buffer: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
        let listening: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let stdout_pipe = child.stdout.take();
        let stderr_pipe = child.stderr.take();
        if let Some(pipe) = stdout_pipe {
            let held = Arc::clone(&stdout_buffer);
            let _ = thread::spawn(move || return collect_pipe_text(pipe, held, Option::None));
        }
        if let Some(pipe) = stderr_pipe {
            let held = Arc::clone(&stderr_buffer);
            let forwarding = (host.who.clone(), Arc::clone(&listening));
            let _ = thread::spawn(move || {
                return collect_pipe_text(pipe, held, Option::Some(forwarding));
            });
        }
        let start_at: Instant = Instant::now();
        let mut running: bool = true;
        loop {
            let stdout_text: String = match stdout_buffer.lock() {
                Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
                Err(_poisoned) => String::new(),
            };
            if let Some((port, pid)) = parse_relay_listening(stdout_text.as_str()) {
                listening.store(true, Ordering::Relaxed);
                return Ok(Relay {
                    child,
                    port,
                    pid,
                });
            }
            if !running {
                break;
            }
            match child.try_wait() {
                Ok(Some(_status)) => {
                    running = false;
                }
                Ok(None) => {}
                Err(_error) => {
                    running = false;
                }
            }
            if start_at.elapsed() >= Duration::from_millis(RELAY_START_MILLISECONDS) {
                break;
            }
            thread::sleep(Duration::from_millis(RELAY_START_POLL_MILLISECONDS));
        }
        if running {
            let _ = child.kill();
            let _ = child.wait();
            thread::sleep(Duration::from_millis(100));
        }
        let stdout_trimmed: String = match stdout_buffer.lock() {
            Ok(bytes) => {
                let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                trim_javascript(text.as_str()).to_owned()
            }
            Err(_poisoned) => String::new(),
        };
        let stderr_trimmed: String = match stderr_buffer.lock() {
            Ok(bytes) => {
                let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                trim_javascript(text.as_str()).to_owned()
            }
            Err(_poisoned) => String::new(),
        };
        last_error = Some(format!(
            "relay did not listen: {stderr_trimmed}{stdout_trimmed}"
        ));
    }
    let detail: String = match last_error {
        Some(message) => message,
        None => String::from("no answer"),
    };
    return Err(format!(
        "could not start a relay to the guest on host {alias}: {detail}"
    ));
}

/// End the local relay ssh and tell the host to stop its relay process.
pub(crate) fn stop_relay(
    host: &mut HostSsh,
    alias: &str,
    relay: &mut Relay,
) {
    let _ = relay.child.kill();
    let _ = relay.child.wait();
    let script: String = format!(
        "$mvmRelay = Get-Process -Id {0} -ErrorAction SilentlyContinue; if ($null -ne $mvmRelay) {{ Stop-Process -Id {0} -Force -ErrorAction SilentlyContinue }}",
        relay.pid
    );
    let _ = run_on_host_power_shell(host, alias, script.as_str(), Option::None, 10_000);
}
