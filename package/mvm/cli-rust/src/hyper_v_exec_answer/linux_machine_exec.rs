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

/// Import the environment reader and process,
/// stream and thread calls.
/// What:
///     `std::env::var` reads the configured commands,
///     `Command` starts ssh and the relay,
///     and threads drain both output pipes.
///     Their sibling is Node's child_process and streams.
/// Why:
///     Both the relay and the local guest ssh client are long-lived processes whose streams arrive live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
/// Import the stream traits for writing forwarded bytes and reading the relay's lines.
use std::io::{
    Read,
    Write as _,
};
/// Import the path type for the machine's private key path.
use std::path::Path;
/// Import the process builder,
/// child handle and stream wiring.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the channel,
/// shared buffers and thread spawner for the relay and guest streams.
use std::sync::{
    Arc,
    Mutex,
};
use std::thread;
/// Import the clock span types for relay polling and failure pause.
use std::time::{
    Duration,
    Instant,
};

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
use crate::notes_on_a_host::read_host_text;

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
use crate::hyper_v_exec_answer::host_upload::hyper_v_data_dir;
use crate::running_a_program_with_a_deadline::command_from_variable;
use crate::shell_line_from_exec_words::shell_line_from_words;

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
use crate::ssh_to_a_host::{
    HostReach,
    HostSsh,
    host_reach,
    no_answer_message,
    run_on_host_power_shell,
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

/// Milliseconds a relay's own guest connect may take,
/// copied from `RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/relay-script.ts:13`.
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

/// Exit status a shell reports for an interrupted command,
/// copied from `SIGINT_EXIT_STATUS` in `package/mvm/cli/src/backend/hyper-v/guest-ssh.ts:26`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGINT_EXIT_STATUS = 130;
/// ```
const SIGINT_EXIT_STATUS: i32 = 130;

/// Read the configured local guest ssh command.
pub(crate) fn guest_ssh_command() -> Option<(String, Vec<String>)> {
    return command_from_variable(HYPER_V_GUEST_SSH_COMMAND_ENV, "ssh");
}

/// What the relay's first line names.
struct Relay {
    /// The ssh process holding the relay on the host.
    child: Child,
    /// Loopback port the relay listens on.
    port: u16,
    /// Process number of the relay on the host.
    pid: u32,
}

/// Whether the relay's ssh process still runs.
fn relay_alive(relay: &mut Relay) -> bool {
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

/// Read one process pipe into a shared text buffer.
fn collect_pipe_text<R: Read + Send + 'static>(
    mut pipe: R,
    buffer: Arc<Mutex<Vec<u8>>>,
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
    }
}

/// Build the PowerShell relay script today's program starts.
fn relay_script(guest_address: &str) -> String {
    let csharp: String = RELAY_CSHARP
        .replace(
            "__CONNECT_TIMEOUT__",
            RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS
                .to_string()
                .as_str(),
        )
        .replace(
            "__IDLE_EXIT__",
            RELAY_IDLE_EXIT_MILLISECONDS.to_string().as_str(),
        );
    let source_base64: String = crate::ssh_to_a_host::base64_encode(csharp.as_bytes());
    let quoted_address: String = crate::notes_on_a_host::power_shell_quote(guest_address);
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

/// The C# relay class with two numbers filled in by `relay_script`.
const RELAY_CSHARP: &str = r##"public static class MvmRelay
{
    private static int activeConnections = 0;
    private static long lastActivityTicks = System.DateTime.UtcNow.Ticks;
    private static readonly int ConnectTimeoutMilliseconds = __CONNECT_TIMEOUT__;
    private static readonly long IdleExitTicks = System.TimeSpan.FromMilliseconds(__IDLE_EXIT__).Ticks;

    public static int Run(string guestAddress, int guestPort)
    {
        System.Net.Sockets.TcpListener listener = new System.Net.Sockets.TcpListener(System.Net.IPAddress.Loopback, 0);
        listener.Start();
        int port = ((System.Net.IPEndPoint)listener.LocalEndpoint).Port;
        int pid = System.Diagnostics.Process.GetCurrentProcess().Id;
        System.Console.WriteLine("RELAY_LISTENING " + port + " " + pid);
        System.Console.Out.Flush();
        System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
        while (true)
        {
            if (listener.Pending())
            {
                System.Net.Sockets.TcpClient client = listener.AcceptTcpClient();
                System.Threading.Interlocked.Increment(ref activeConnections);
                System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
                System.Threading.Tasks.Task.Run(() => HandleAsync(client, guestAddress, guestPort));
            }
            else
            {
                long idleTicks = System.DateTime.UtcNow.Ticks - System.Threading.Interlocked.Read(ref lastActivityTicks);
                if (System.Threading.Volatile.Read(ref activeConnections) <= 0 && idleTicks > IdleExitTicks)
                {
                    break;
                }
                System.Threading.Thread.Sleep(20);
            }
        }
        listener.Stop();
        return 0;
    }

    private static async System.Threading.Tasks.Task HandleAsync(System.Net.Sockets.TcpClient client, string guestAddress, int guestPort)
    {
        System.Net.Sockets.TcpClient guest = null;
        try
        {
            guest = new System.Net.Sockets.TcpClient();
            System.Threading.Tasks.Task connectTask = guest.ConnectAsync(guestAddress, guestPort);
            System.Diagnostics.Stopwatch waited = System.Diagnostics.Stopwatch.StartNew();
            while (!connectTask.IsCompleted)
            {
                if (waited.ElapsedMilliseconds >= ConnectTimeoutMilliseconds)
                {
                    try { guest.Close(); } catch { }
                    return;
                }
                try
                {
                    if (client.Client.Poll(0, System.Net.Sockets.SelectMode.SelectRead) && client.Client.Available == 0)
                    {
                        try { guest.Close(); } catch { }
                        return;
                    }
                }
                catch
                {
                    try { guest.Close(); } catch { }
                    return;
                }
                await System.Threading.Tasks.Task.Delay(25).ConfigureAwait(false);
            }
            if (connectTask.IsFaulted || connectTask.IsCanceled || !guest.Connected)
            {
                return;
            }
            System.Net.Sockets.NetworkStream clientStream = client.GetStream();
            System.Net.Sockets.NetworkStream guestStream = guest.GetStream();
            System.Threading.Tasks.Task toGuest = CopyAsync(clientStream, guestStream);
            System.Threading.Tasks.Task toClient = CopyAsync(guestStream, clientStream);
            await System.Threading.Tasks.Task.WhenAny(toGuest, toClient).ConfigureAwait(false);
        }
        catch { }
        finally
        {
            try { client.Close(); } catch { }
            if (guest != null) { try { guest.Close(); } catch { } }
            System.Threading.Interlocked.Decrement(ref activeConnections);
            System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
        }
    }

    private static async System.Threading.Tasks.Task CopyAsync(System.Net.Sockets.NetworkStream from, System.Net.Sockets.NetworkStream to)
    {
        byte[] buffer = new byte[16384];
        while (true)
        {
            int read;
            try { read = await from.ReadAsync(buffer, 0, buffer.Length).ConfigureAwait(false); }
            catch { return; }
            if (read <= 0) { return; }
            try { await to.WriteAsync(buffer, 0, read).ConfigureAwait(false); }
            catch { return; }
        }
    }
}"##;

/// Start one live relay SSH session to the host.
fn start_relay(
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
        let stdout_pipe = child.stdout.take();
        let stderr_pipe = child.stderr.take();
        if let Some(pipe) = stdout_pipe {
            let held = Arc::clone(&stdout_buffer);
            let _ = thread::spawn(move || return collect_pipe_text(pipe, held));
        }
        if let Some(pipe) = stderr_pipe {
            let held = Arc::clone(&stderr_buffer);
            let _ = thread::spawn(move || return collect_pipe_text(pipe, held));
        }
        let start_at: Instant = Instant::now();
        let mut running: bool = true;
        loop {
            let stdout_text: String = match stdout_buffer.lock() {
                Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
                Err(_poisoned) => String::new(),
            };
            if let Some((port, pid)) = parse_relay_listening(stdout_text.as_str()) {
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
fn stop_relay(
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

/// Quote one word for the local shell OpenSSH runs ProxyCommand with.
fn quote_for_shell(word: &str) -> String {
    return format!("'{}'", word.replace('\'', "'\\''"));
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
        quoted_words.push(quote_for_shell(word.as_str()));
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
    let Some(data_folder) = hyper_v_data_dir() else {
        return Err(String::from("no home folder holds the Hyper-V data folder"));
    };
    let key_path = Path::new(data_folder.as_str())
        .join(name)
        .join("id_ed25519")
        .to_string_lossy()
        .into_owned();
    let guest_target: String = format!("{HYPER_V_GUEST_USER}@{guest_address}");
    let remote_command: String = shell_line_from_words(words);
    let mut args: Vec<String> = guest_tool.1.clone();
    args.extend(guest_ssh_options(
        host,
        alias,
        reach_options.as_slice(),
        relay.port,
    ));
    args.push(String::from("-i"));
    args.push(key_path);
    args.push(String::from("-T"));
    args.push(guest_target);
    args.push(remote_command);
    let mut command = Command::new(guest_tool.0.as_str());
    command.args(args.as_slice());
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let started = command.spawn();
    let Ok(mut child) = started else {
        return Err(format!(
            "the guest ssh program {} could not start",
            guest_tool.0
        ));
    };
    let stderr_buffer: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdout_handle = stdout_pipe.map(|mut pipe| {
        return thread::spawn(move || {
            let mut piece = [0u8; 8_192];
            loop {
                let result = pipe.read(piece.as_mut_slice());
                let count: usize = match result {
                    Ok(0) => break,
                    Ok(found) => found,
                    Err(_error) => break,
                };
                let mut output = std::io::stdout().lock();
                let _ = output.write_all(&piece[..count]);
                let _ = output.flush();
            }
        });
    });
    let stderr_handle = match stderr_pipe {
        Some(mut pipe) => {
            let held = Arc::clone(&stderr_buffer);
            Some(thread::spawn(move || {
                let mut piece = [0u8; 8_192];
                loop {
                    let result = pipe.read(piece.as_mut_slice());
                    let count: usize = match result {
                        Ok(0) => break,
                        Ok(found) => found,
                        Err(_error) => break,
                    };
                    if let Ok(mut bytes) = held.lock() {
                        bytes.extend_from_slice(&piece[..count]);
                    }
                    let mut output = std::io::stderr().lock();
                    let _ = output.write_all(&piece[..count]);
                    let _ = output.flush();
                }
            }))
        }
        None => Option::None,
    };
    let status = child.wait();
    let exit_code: i32 = match status {
        Ok(finished) => finished.code().unwrap_or(255),
        Err(_error) => SIGINT_EXIT_STATUS,
    };
    if let Some(handle) = stdout_handle {
        let _ = handle.join();
    }
    if let Some(handle) = stderr_handle {
        let _ = handle.join();
    }
    let stderr: String = match stderr_buffer.lock() {
        Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        Err(_poisoned) => String::new(),
    };
    return Ok(GuestSshAnswer {
        exit_code,
        stderr,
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
    let address_text: String = read_host_text(host, alias, address_path.as_str())?;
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
            if !relay_alive(&mut relay)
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
