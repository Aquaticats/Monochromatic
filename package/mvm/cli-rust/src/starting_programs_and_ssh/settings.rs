//! What:
//!     Reads the settings and OpenSSH options every host call shares,
//!     and finds the folder and name of a kept connection's socket.
//! Why:
//!     `ssh` words,
//! deadlines and the kept connection must match today's program so either program can use a socket the other opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-command.ts and socket.ts
//! ```

/// Import the environment reader for the host settings.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The ssh command,
/// deadlines,
/// idle seconds and runtime folder come from variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the filesystem calls that make and inspect the socket folder.
/// What:
///     `fs::symlink_metadata` reads a path without following a link,
///     `fs::DirBuilder` makes folders,
///     and `PermissionsExt` gives the mode bits.
///     Their sibling `fs::metadata` follows links and `fs::create_dir_all` cannot set 0700.
/// Why:
///     The socket folder must be a folder only this account may enter,
/// made with mode 0700.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, mkdir } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the Unix directory-builder mode extension.
use std::os::unix::fs::DirBuilderExt as _;
/// Import the metadata calls that give a folder's owner and mode.
use std::os::unix::fs::MetadataExt as _;

/// Import the standard base64 engine and its lenient decoding settings.
/// What:
///     `STANDARD` encodes canonical padded base64,
///     `GeneralPurpose` with `GeneralPurposeConfig` decodes padding-less and trailing-bit input,
///     and `Engine` is the trait that gives `encode` and `decode`.
///     Their sibling is a hand-written base64 table.
/// Why:
///     Node's `Buffer.toString('base64')` and lenient `Buffer.from(..., 'base64')` are the program's reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(bytes).toString('base64') and Buffer.from(text, 'base64').
/// ```
use base64::{
    Engine as _,
    alphabet,
    engine::{
        DecodePaddingMode,
        GeneralPurpose,
        GeneralPurposeConfig,
        general_purpose::STANDARD as BASE64_STANDARD,
    },
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The socket path is joined from the runtime folder and its hash names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the SHA-256 digest that names a socket.
/// What:
///     `Sha256` is a stateful digest and `Digest` is the trait giving `new` and `finalize`.
///     Its sibling is a hash written by hand,
/// which is slower and easier to get wrong.
/// Why:
///     Today's socket name uses the first twelve hex digits of SHA-256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest as _,
    Sha256,
};

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's guest SSH command reader trims its variable the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The SSH settings,
/// socket folder and socket name belong to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the configured-command parser and missing-program sentence.
/// What:
///     `parse_json_command` reads a JSON array of non-empty strings.
///     Its sibling `command_from_variable` adds a default executable for an unset variable.
/// Why:
///     `MVM_HOST_SSH_COMMAND` is either empty for `ssh` or that JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseToolCommand } from './libvirt-tools-configuration.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::parse_json_command;

/// Environment variable naming the command that runs `ssh`,
/// copied from `HOST_SSH_COMMAND_ENV` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:19`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_SSH_COMMAND_ENV = 'MVM_HOST_SSH_COMMAND';
/// ```
const HOST_SSH_COMMAND_ENV: &str = "MVM_HOST_SSH_COMMAND";

/// Environment variable naming the kept connection's idle seconds,
/// copied from `HOST_CONNECTION_IDLE_ENV` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:25`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_CONNECTION_IDLE_ENV = 'MVM_HOST_CONNECTION_IDLE_SECONDS';
/// ```
const HOST_CONNECTION_IDLE_ENV: &str = "MVM_HOST_CONNECTION_IDLE_SECONDS";

/// Environment variable naming one host call's deadline,
/// copied from `HOST_COMMAND_TIMEOUT_ENV` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_COMMAND_TIMEOUT_ENV = 'MVM_HOST_COMMAND_TIMEOUT_MS';
/// ```
const HOST_COMMAND_TIMEOUT_ENV: &str = "MVM_HOST_COMMAND_TIMEOUT_MS";

/// Environment variable naming the connection probe's deadline,
/// copied from `HOST_CONNECTION_PROBE_ENV` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:37`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_CONNECTION_PROBE_ENV = 'MVM_HOST_PROBE_MS';
/// ```
const HOST_CONNECTION_PROBE_ENV: &str = "MVM_HOST_PROBE_MS";

/// Seconds a kept connection stays open with no call on it by default,
/// copied from `DEFAULT_CONNECTION_IDLE_SECONDS` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:43`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_CONNECTION_IDLE_SECONDS = 60;
/// ```
const DEFAULT_CONNECTION_IDLE_SECONDS: u64 = 60;

/// Milliseconds one call on a host may take by default,
/// copied from `DEFAULT_COMMAND_TIMEOUT_MS` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:50`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_COMMAND_TIMEOUT_MS = 15_000;
/// ```
const DEFAULT_COMMAND_TIMEOUT_MS: u64 = 15_000;

/// Milliseconds the kept connection's probe may take by default,
/// copied from `DEFAULT_PROBE_TIMEOUT_MS` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:56`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_PROBE_TIMEOUT_MS = 5_000;
/// ```
const DEFAULT_PROBE_TIMEOUT_MS: u64 = 5_000;

/// Seconds OpenSSH waits for a connection to open,
/// copied from `CONNECT_TIMEOUT_SECONDS` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:61`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECT_TIMEOUT_SECONDS = 10;
/// ```
const CONNECT_TIMEOUT_SECONDS: u64 = 10;

/// Seconds between OpenSSH's own signs of life,
/// copied from `ALIVE_INTERVAL_SECONDS` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:66`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALIVE_INTERVAL_SECONDS = 5;
/// ```
const ALIVE_INTERVAL_SECONDS: u64 = 5;

/// Unanswered signs of life after which a connection is dead,
/// copied from `ALIVE_COUNT_MAX` in `package/mvm/cli/src/backend/hosts/ssh-command.ts:71`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALIVE_COUNT_MAX = 3;
/// ```
const ALIVE_COUNT_MAX: u64 = 3;

/// Name of the folder under the runtime folder that holds the sockets,
/// copied from `HOST_SOCKET_FOLDER_NAME` in `package/mvm/cli/src/backend/hosts/socket.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_SOCKET_FOLDER_NAME = 'mvm-host-ssh';
/// ```
const HOST_SOCKET_FOLDER_NAME: &str = "mvm-host-ssh";

/// Longest Unix socket path in bytes,
/// copied from `SOCKET_PATH_MAX_BYTES` in `package/mvm/cli/src/backend/hosts/socket.ts:44`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOCKET_PATH_MAX_BYTES = 107;
/// ```
const SOCKET_PATH_MAX_BYTES: usize = 107;

/// Bytes OpenSSH adds to the path while it makes the socket,
/// copied from `SOCKET_TEMPORARY_SUFFIX_BYTES` in `package/mvm/cli/src/backend/hosts/socket.ts:49`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOCKET_TEMPORARY_SUFFIX_BYTES = 17;
/// ```
const SOCKET_TEMPORARY_SUFFIX_BYTES: usize = 17;

/// Environment variable naming the command that runs `ssh` to a Mac guest,
/// copied from `UTM_SSH_COMMAND_ENV` in `package/mvm/cli/src/backend/utm/config.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTM_SSH_COMMAND_ENV = 'MVM_UTM_SSH_COMMAND';
/// ```
const UTM_SSH_COMMAND_ENV: &str = "MVM_UTM_SSH_COMMAND";

/// Hexadecimal characters of one socket name part,
/// copied from `NAME_HASH_CHARACTERS` in `package/mvm/cli/src/backend/hosts/socket.ts:54`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_HASH_CHARACTERS = 12;
/// ```
const NAME_HASH_CHARACTERS: usize = 12;

/// Permission bits of group and everyone else,
/// copied from `OTHERS_MODE_BITS` in `package/mvm/cli/src/backend/hosts/socket.ts:59`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHERS_MODE_BITS = 0o077;
/// ```
const OTHERS_MODE_BITS: u32 = 0o077;

/// Characters OpenSSH would read otherwise inside `ControlPath`,
/// copied from `UNUSABLE_PATH_CHARACTERS` in `package/mvm/cli/src/backend/hosts/socket.ts:64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNUSABLE_PATH_CHARACTERS = ['%', ' ', '\t', '\n', '"', "'", '\\'];
/// ```
const UNUSABLE_PATH_CHARACTERS: [char; 7] = ['%', ' ', '\t', '\n', '"', '\'', '\\'];

/// The SSH program and every setting a host call reads.
/// What:
///     `SshSettings` holds the executable and its leading words,
/// the kept connection's idle seconds and the two deadlines.
///     Its sibling is today's separate reader functions.
/// Why:
///     Loading them once before any host is asked lets a malformed variable hand the call over first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SshSettings = { executable: string; leading: string[]; idleSeconds: number; commandTimeoutMs: number; probeTimeoutMs: number };
/// ```
pub(crate) struct SshSettings {
    /// SSH executable name or path.
    pub(crate) executable: String,
    /// Words placed before ssh's own arguments.
    pub(crate) leading: Vec<String>,
    /// Seconds a kept connection stays open with no call on it.
    pub(crate) idle_seconds: u64,
    /// Milliseconds one host call may take.
    pub(crate) command_timeout_ms: u64,
    /// Milliseconds the connection probe may take.
    pub(crate) probe_timeout_ms: u64,
}

/// Read one positive whole number setting or its fallback.
/// What:
///     `fn positive_number(variable: &str, fallback: u64) -> Option<u64>` reads the variable,
///     answers the fallback when it is exactly empty,
///     and answers nothing when the value is not a whole number above zero.
///     Its sibling is today's `positiveNumber`.
/// Why:
///     Today's program refuses a bad value before a host is asked,
/// so this program hands the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function positiveNumber({ fallback, variable }) { const value = process.env[variable] ?? ''; if (value === '') return fallback; const number = Number(value); if (!Number.isInteger(number) || number <= 0) throw new Error(`${variable} must be a whole number above zero`); return number; }
/// ```
fn positive_number_for(
    who: &WhoAsked,
    variable: &str,
    fallback: u64,
) -> Option<u64> {
    let value: &str = who.environment_text(variable).unwrap_or_default();
    if value.is_empty() {
        return Some(fallback);
    }
    let Ok(number) = value.trim().parse::<f64>() else {
        return None;
    };
    if !number.is_finite() || number.fract() != 0.0 || number <= 0.0 || number > (u64::MAX as f64) {
        return None;
    }
    return Some(number as u64);
}

/// Load every host SSH setting from the environment.
/// What:
///     `pub(crate) fn load() -> Option<SshSettings>` reads the ssh command and the three numbers,
///     answering nothing when a value is malformed.
///     Its sibling is today's `hostSshCommand` and the three number readers.
/// Why:
///     A malformed variable is handed over before the first `ssh` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settings() { return { executable: ..., leading: ..., idleSeconds: hostConnectionIdleSeconds(), commandTimeoutMs: hostCommandTimeoutMs(), probeTimeoutMs: hostProbeTimeoutMs() }; }
/// ```
impl SshSettings {
    /// Read one complete settings set from this process's environment,
    /// or nothing when a variable is malformed.
    /// Its sibling `load_for` reads the caller's environment.
    pub(crate) fn load() -> Option<SshSettings> {
        return SshSettings::load_for(&WhoAsked::of_this_process());
    }

    /// Read one complete settings set from who asked,
    /// or nothing when a variable is malformed.
    pub(crate) fn load_for(who: &WhoAsked) -> Option<SshSettings> {
        let value: &str = who
            .environment_text(HOST_SSH_COMMAND_ENV)
            .unwrap_or_default();
        let (executable, leading) = if value.is_empty() {
            (String::from("ssh"), Vec::new())
        } else {
            parse_json_command(value)?
        };
        let idle_seconds: u64 = positive_number_for(
            who,
            HOST_CONNECTION_IDLE_ENV,
            DEFAULT_CONNECTION_IDLE_SECONDS,
        )?;
        let command_timeout_ms: u64 =
            positive_number_for(who, HOST_COMMAND_TIMEOUT_ENV, DEFAULT_COMMAND_TIMEOUT_MS)?;
        let probe_timeout_ms: u64 =
            positive_number_for(who, HOST_CONNECTION_PROBE_ENV, DEFAULT_PROBE_TIMEOUT_MS)?;
        return Some(SshSettings {
            executable,
            leading,
            idle_seconds,
            command_timeout_ms,
            probe_timeout_ms,
        });
    }
}

/// Read the command that runs `ssh` to a Mac guest.
/// What:
///     `pub(crate) fn guest_ssh_command() -> Option<(String, Vec<String>)>` answers `ssh` with no leading words when the variable is empty,
///     and the parsed JSON array otherwise,
///     or nothing when the variable is malformed.
///     Its sibling is today's `utmSshCommand`.
/// Why:
///     A malformed value is handed over to today's refusal before the guest SSH command starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function utmSshCommand(): readonly [string, ...string[]] { const value = (process.env.MVM_UTM_SSH_COMMAND ?? '').trim(); if (value === '') return ['ssh']; return parseToolCommand({ value, ... }); }
/// ```
pub(crate) fn guest_ssh_command() -> Option<(String, Vec<String>)> {
    let value: String = env::var(UTM_SSH_COMMAND_ENV).unwrap_or_default();
    let trimmed: String = trim_javascript(value.as_str()).to_owned();
    if trimmed.is_empty() {
        return Some((String::from("ssh"), Vec::new()));
    }
    return parse_json_command(trimmed.as_str());
}

/// What finding the socket folder came to.
/// What:
///     `Ready` carries the usable folder,
///     `Refusal` carries today's no-runtime-folder sentence,
///     and `HandOver` asks for today's program when it would log a warning first.
///     Its sibling is today's folder or sentinel.
/// Why:
///     Every host call fails before `ssh` starts when no folder can hold its message file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SocketFolder = { kind: 'ready'; folder: string } | { kind: 'refusal'; message: string } | { kind: 'handOver' };
/// ```
pub(crate) enum SocketFolder {
    /// The folder sockets and message files stand in.
    Ready {
        /// Usable socket folder.
        folder: PathBuf,
    },
    /// Today's failure sentence without the `mvm: ` prefix.
    Refusal {
        /// Failure sentence.
        message: String,
    },
    /// Today's program would warn before failing.
    HandOver,
}

/// Find and make the socket folder before any host call.
/// What:
///     `pub(crate) fn socket_folder() -> SocketFolder` checks `XDG_RUNTIME_DIR`,
///     the path length and characters,
///     makes the folder with mode 0700 and checks its owner and mode.
///     Its sibling is today's `hostSocketFolder`.
/// Why:
///     A missing absolute runtime folder fails with today's sentence and other unusable cases warn in today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function hostSocketFolder() { ... }
/// ```
pub(crate) fn socket_folder() -> SocketFolder {
    return socket_folder_for(&WhoAsked::of_this_process());
}

/// Find and make the socket folder for who asked before any host call.
/// What:
///     `socket_folder_for` reads `XDG_RUNTIME_DIR` from who asked and checks and makes the folder.
///     Its sibling `socket_folder` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server keep their message files in their own runtime folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostSocketFolderFor(who) { ... }
/// ```
pub(crate) fn socket_folder_for(who: &WhoAsked) -> SocketFolder {
    let Some(runtime) = who.environment_text("XDG_RUNTIME_DIR") else {
        return SocketFolder::Refusal {
            message: String::from(
                "no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path",
            ),
        };
    };
    if !Path::new(runtime).is_absolute() {
        return SocketFolder::Refusal {
            message: String::from(
                "no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path",
            ),
        };
    }
    let folder: PathBuf = Path::new(runtime).join(HOST_SOCKET_FOLDER_NAME);
    let folder_text: String = folder.to_string_lossy().into_owned();
    let longest_name: String = format!(
        "{}-{}",
        "0".repeat(NAME_HASH_CHARACTERS),
        "0".repeat(NAME_HASH_CHARACTERS)
    );
    let longest: usize =
        folder.join(longest_name).to_string_lossy().len() + SOCKET_TEMPORARY_SUFFIX_BYTES;
    if longest > SOCKET_PATH_MAX_BYTES
        || UNUSABLE_PATH_CHARACTERS
            .iter()
            .any(|character| return folder_text.contains(*character))
    {
        return SocketFolder::HandOver;
    }
    let made: std::io::Result<()> = fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder.as_path());
    if made.is_err() {
        return SocketFolder::HandOver;
    }
    let Ok(found) = fs::symlink_metadata(folder.as_path()) else {
        return SocketFolder::HandOver;
    };
    let own_uid: u32 = rustix::process::getuid().as_raw();
    let is_private: bool =
        found.is_dir() && found.uid() == own_uid && ((found.mode() & OTHERS_MODE_BITS) == 0);
    if !is_private {
        return SocketFolder::HandOver;
    }
    return SocketFolder::Ready {
        folder,
    };
}

/// First twelve hex digits of the SHA-256 of one text.
/// What:
///     `fn short_hash(text: &str) -> String` hashes the text's UTF-8 bytes and answers twelve lower-case hex digits.
///     Its sibling is today's `shortHash` with Node's `createHash`.
/// Why:
///     Socket names use this digest for the alias and for its reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortHash(text) { return createHash('sha256').update(text).digest('hex').slice(0, 12); }
/// ```
pub(crate) fn short_hash(text: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(text.as_bytes());
    let bytes = digest.finalize();
    // What: the hexadecimal text built from the digest's bytes.
    // Why:  Node's hex digest spells each byte as two lower-case digits.
    let mut hex: String = String::with_capacity(bytes.len() * 2);
    for byte in bytes.iter() {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    return hex[..NAME_HASH_CHARACTERS].to_owned();
}

/// Read the account's SSH configuration text,
/// or empty text when absent.
/// What:
///     `fn ssh_configuration_text() -> String` reads `$HOME/.ssh/config` as UTF-8 and answers empty text on any failure.
///     Its sibling is today's `sshConfigurationText`.
/// Why:
///     Everything deciding what an alias reaches is part of the socket's reach hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sshConfigurationText() { try { return await readFile(join(homedir(), '.ssh/config'), 'utf8'); } catch { return ''; } }
/// ```
fn ssh_configuration_text_for(who: &WhoAsked) -> String {
    let Some(home) = who.home() else {
        return String::new();
    };
    let path: PathBuf = home.join(".ssh").join("config");
    return fs::read_to_string(path.as_path()).unwrap_or_default();
}

/// Path of the socket one alias's kept connection uses.
/// What:
///     `pub(crate) fn socket_path(alias: &str, folder: &Path) -> PathBuf` hashes the alias,
///     the home folder and the SSH configuration text into today's name.
///     Its sibling is today's `hostSocketPath`.
/// Why:
///     Both programs must reach the same socket for one alias.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function hostSocketPath({ alias, folder }) { const reach = shortHash(JSON.stringify([alias, process.env.HOME ?? '', await sshConfigurationText()])); return join(folder, `${shortHash(alias)}-${reach}`); }
/// ```
pub(crate) fn socket_path(
    alias: &str,
    folder: &Path,
) -> PathBuf {
    return socket_path_for(&WhoAsked::of_this_process(), alias, folder);
}

/// Path of the socket one alias's kept connection uses for who asked.
/// What:
///     `socket_path_for` hashes the alias,
///     the caller's home folder and SSH configuration text into today's name.
///     Its sibling `socket_path` keeps the process value for providers not moved yet.
/// Why:
///     Two callers with different home folders reach different sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostSocketPathFor(who, alias, folder) { ... }
/// ```
pub(crate) fn socket_path_for(
    who: &WhoAsked,
    alias: &str,
    folder: &Path,
) -> PathBuf {
    let home: String = who
        .home()
        .and_then(Path::to_str)
        .unwrap_or_default()
        .to_owned();
    let config: String = ssh_configuration_text_for(who);
    let reach_text: String = serde_json::to_string(&[alias, home.as_str(), config.as_str()])
        .unwrap_or_else(|_error| return String::from("[]"));
    let reach: String = short_hash(reach_text.as_str());
    let name: String = format!("{}-{reach}", short_hash(alias));
    return folder.join(name);
}

/// Build an OpenSSH option pair.
/// What:
///     `fn option(name: &str, value: &str) -> [String; 2]` answers `-o` and `name=value`.
///     Its sibling is today's list of string tokens.
/// Why:
///     Every option list is built from these pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const option = (name, value) => ['-o', `${name}=${value}`];
/// ```
fn option(
    name: &str,
    value: &str,
) -> [String; 2] {
    return [String::from("-o"), format!("{name}={value}")];
}

/// OpenSSH options of a call that travels the kept connection or opens it.
/// What:
///     `pub(crate) fn kept_options(socket: &str, idle_seconds: u64) -> Vec<String>` answers today's kept options.
///     Its sibling is `kept_only_options` for a call that never opens a connection.
/// Why:
///     The opener carries `ControlMaster=auto` and `ControlPersist` with today's timing options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostKeptOptions(socket) { return ['-o', `ControlPath=${socket}`, ...]; }
/// ```
pub(crate) fn kept_options(
    socket: &str,
    idle_seconds: u64,
) -> Vec<String> {
    let persist: String = idle_seconds.to_string();
    let connect: String = CONNECT_TIMEOUT_SECONDS.to_string();
    let interval: String = ALIVE_INTERVAL_SECONDS.to_string();
    let count: String = ALIVE_COUNT_MAX.to_string();
    let mut words: Vec<String> = Vec::new();
    words.extend(option("ControlPath", socket));
    words.extend(option("ControlMaster", "auto"));
    words.extend(option("ControlPersist", persist.as_str()));
    words.extend(option("BatchMode", "yes"));
    words.extend(option("ConnectTimeout", connect.as_str()));
    words.extend(option("ServerAliveInterval", interval.as_str()));
    words.extend(option("ServerAliveCountMax", count.as_str()));
    return words;
}

/// OpenSSH options of a call that only travels the kept connection.
/// What:
///     `pub(crate) fn kept_only_options(socket: &str) -> Vec<String>` answers today's kept-only options.
///     Its sibling is `kept_options` for the opener.
/// Why:
///     A call over an existing connection never connects by itself and reports client messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostKeptOnlyOptions(socket) { return ['-o', `ControlPath=${socket}`, ...]; }
/// ```
pub(crate) fn kept_only_options(socket: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    words.extend(option("ControlPath", socket));
    words.extend(option("ControlMaster", "no"));
    words.extend(option("ProxyCommand", "false"));
    words.extend(option("LogLevel", "DEBUG1"));
    words.extend(option("BatchMode", "yes"));
    return words;
}

/// OpenSSH options of a direct call without a kept connection.
/// What:
///     `pub(crate) fn direct_options() -> Vec<String>` answers today's direct options.
///     Its sibling is `kept_only_options`.
/// Why:
///     When no kept connection can be made,
/// the call connects directly with today's limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostDirectOptions() { return ['-o', 'ControlPath=none', ...]; }
/// ```
pub(crate) fn direct_options() -> Vec<String> {
    let connect: String = CONNECT_TIMEOUT_SECONDS.to_string();
    let interval: String = ALIVE_INTERVAL_SECONDS.to_string();
    let count: String = ALIVE_COUNT_MAX.to_string();
    let mut words: Vec<String> = Vec::new();
    words.extend(option("ControlPath", "none"));
    words.extend(option("ControlMaster", "no"));
    words.extend(option("BatchMode", "yes"));
    words.extend(option("ConnectTimeout", connect.as_str()));
    words.extend(option("ServerAliveInterval", interval.as_str()));
    words.extend(option("ServerAliveCountMax", count.as_str()));
    return words;
}

/// Node's lenient base64 decoder:
/// padded or not,
/// trailing bits allowed.
/// What:
///     `BASE64_LENIENT` is a general-purpose engine over the standard alphabet whose decoding accepts absent padding and set trailing bits.
///     Its sibling `BASE64_STANDARD` encodes canonical padded output.
/// Why:
///     Today's note base64 comes without newlines,
/// and Node accepts either padding and ignores trailing bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lenient = { alphabet: standard, padding: 'indifferent', trailingBits: true };
/// ```
const BASE64_LENIENT: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Encode bytes as standard base64 text.
/// What:
///     `pub(crate) fn base64_encode(bytes: &[u8]) -> String` answers the padded standard base64 text.
///     Its sibling is `base64_decode_lenient`.
/// Why:
///     Today's program sends PowerShell scripts and note files as base64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encode = (bytes) => Buffer.from(bytes).toString('base64');
/// ```
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    return BASE64_STANDARD.encode(bytes);
}

/// Decode base64 text with Node's lenient engine settings.
/// What:
///     `pub(crate) fn base64_decode_lenient(text: &str) -> Vec<u8>` decodes with missing padding and trailing bits allowed,
///     answering no bytes when the text is not base64.
///     Its sibling is `base64_encode`.
/// Why:
///     Note files and the old notes file arrive as base64 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decode = (text) => Buffer.from(text, 'base64');
/// ```
pub(crate) fn base64_decode_lenient(text: &str) -> Vec<u8> {
    return BASE64_LENIENT.decode(text.as_bytes()).unwrap_or_default();
}

/// Encode text as UTF-16LE bytes.
/// What:
///     `pub(crate) fn utf16le_bytes(text: &str) -> Vec<u8>` writes each UTF-16 code unit in little-endian order.
///     Its sibling `text.as_bytes()` writes UTF-8.
/// Why:
///     PowerShell's `-EncodedCommand` reads UTF-16LE before base64 decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const utf16le = (text) => Buffer.from(text, 'utf16le');
/// ```
pub(crate) fn utf16le_bytes(text: &str) -> Vec<u8> {
    // What: the little-endian bytes collected.
    // Why:  each UTF-16 unit contributes two bytes.
    let mut bytes: Vec<u8> = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    return bytes;
}
