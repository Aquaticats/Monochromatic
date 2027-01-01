//! What:
//!     Names a Google Cloud kept connection's socket as today's program does,
//!     asks whether it answers,
//!     and carries one command over it with OpenSSH's own kept-only words,
//!     keeping ssh's messages apart from the command's streams.
//! Why:
//!     A standing kept connection answers a second command in a fraction of a second,
//!     where opening a new one takes seconds,
//!     so the Rust program only travels the socket today's program names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{kept-ssh-connection-socket,kept-ssh-connection-way,kept-ssh-connection-master,kept-ssh-connection-client}.ts
//! ```

/// Import the environment reader for the settings every call reads.
/// What:
///     `std::env::var` reads one variable's text value and `vars_os` walks every variable.
///     Its sibling `args` reads the command line,
/// which holds no setting.
/// Why:
///     The ssh command,
/// route,
/// data folder,
/// probe bound and Cloud SDK variables come from variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;
/// Import the filesystem calls that make and inspect the socket folder and read ssh's message file.
/// What:
///     `fs::read` reads a file's bytes,
/// `fs::symlink_metadata` inspects a path without following a link,
///     `fs::DirBuilder` makes folders and `fs::remove_file` removes ssh's message file.
///     Their sibling `fs::read_to_string` refuses bytes outside UTF-8 where Node replaces them.
/// Why:
///     The socket folder must be private,
/// and ssh's messages and the command's streams are decoded like Node's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, mkdir, readFile, rm } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the Unix directory-builder and metadata extensions.
/// What:
///     `DirBuilderExt` gives `mode`,
/// and `MetadataExt` gives a folder's owner and mode bits.
///     Their sibling portable `fs` has neither.
/// Why:
///     The socket folder must be made with mode 0700 and found to belong to this account alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: mkdir mode 0o700 and lstat uid and mode.
/// ```
use std::os::unix::fs::{
    DirBuilderExt as _,
    MetadataExt as _,
};
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     Socket names and configuration files are joined from their folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the project and zone variable names.
/// What:
///     `GCLOUD_PROJECT_ENV` and `GCLOUD_ZONES_ENV` name the variables the socket's reach hash reads.
///     Their sibling is each literal written where it is read.
/// Why:
///     Both programs must hash the same project and zone text into one socket name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GCLOUD_PROJECT_ENV, GCLOUD_ZONES_ENV } from './config.ts';
/// ```
use crate::gcloud_sizes_settings::{
    GCLOUD_PROJECT_ENV,
    GCLOUD_ZONES_ENV,
};
/// Import the shared program runner,
/// its answer type and the missing-program sentence.
/// What:
///     `run_program` starts one program with a deadline and optional input,
///`ProgramAnswer` holds what it answered and `missing_program_sentence` words a missing executable.
///     Their sibling is today's `runClient` and `ExecutableNotFoundError`.
/// Why:
///     Each probe and command is one bounded ssh call whose messages stay in a file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runSshKeepingItsMessagesApart } from './kept-ssh-connection-client.ts';
/// ```
use crate::running_a_program_with_a_deadline::{
    ProgramAnswer,
    missing_program_sentence,
    parse_json_command,
    run_program,
};
/// Import the unique message-file name and the short hash shared with host calls.
/// What:
///     `unique_token` names one message file and `short_hash` gives twelve hex digits of SHA-256.
///     Their sibling is today's `randomUUID` and `shortHash`.
/// Why:
///     The socket's name uses the same digest and each ssh call needs its own message file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID, createHash } from 'node:crypto';
/// ```
use crate::ssh_to_a_host::{
    short_hash,
    unique_token,
};
/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     The route and active configuration name are read after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const raw = (process.env.MVM_GCLOUD_NETWORK ?? '').trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Advice printed when the configured `ssh` command cannot start,
/// copied from `GCLOUD_OPENSSH_REMEDY` in `package/mvm/cli/src/backend/gcloud/ssh-key.ts:56`.
const GCLOUD_OPENSSH_REMEDY: &str = "The gcloud backend needs an OpenSSH client (`ssh-keygen` for its host keypair), on PATH; install the host package that provides it.";
/// Environment variable naming the ssh command as a JSON array of non-empty strings,
/// copied from `GCLOUD_SSH_COMMAND_ENV` in `package/mvm/cli/src/backend/gcloud/config.ts:39`.
const GCLOUD_SSH_COMMAND_ENV: &str = "MVM_GCLOUD_SSH_COMMAND";
/// Environment variable naming the milliseconds the `true` probe may take,
/// copied from `GCLOUD_CONNECTION_PROBE_ENV` in `package/mvm/cli/src/backend/gcloud/config.ts:57`.
const GCLOUD_CONNECTION_PROBE_ENV: &str = "MVM_GCLOUD_CONNECTION_PROBE_MS";
/// Environment variable naming the route a machine reaches the network on,
/// copied from `GCLOUD_NETWORK_ENV` in `package/mvm/cli/src/backend/gcloud/config.ts:157`.
const GCLOUD_NETWORK_ENV: &str = "MVM_GCLOUD_NETWORK";
/// Environment variable moving the gcloud data folder,
/// copied from `GCLOUD_DATA_DIR_ENV` in `package/mvm/cli/src/backend/gcloud/ssh-key.ts:38`.
const GCLOUD_DATA_DIR_ENV: &str = "MVM_GCLOUD_DATA_DIR";
/// Environment variable naming gcloud's configuration folder,
/// copied from `CLOUDSDK_CONFIG` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:161`.
const CLOUDSDK_CONFIG_ENV: &str = "CLOUDSDK_CONFIG";
/// Environment variable naming gcloud's active configuration,
/// copied from `CLOUDSDK_ACTIVE_CONFIG_NAME` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:172`.
const CLOUDSDK_ACTIVE_CONFIG_NAME_ENV: &str = "CLOUDSDK_ACTIVE_CONFIG_NAME";
/// Prefix of every Cloud SDK variable the socket's reach hash reads,
/// copied from `'CLOUDSDK_'` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:181`.
const CLOUDSDK_VARIABLE_PREFIX: &str = "CLOUDSDK_";
/// The route a machine takes when the variable names none,
/// copied from `DEFAULT_NETWORK_ROUTE` in `package/mvm/cli/src/backend/gcloud/config.ts:166`.
const DEFAULT_NETWORK_ROUTE: &str = "iap-nat";
/// Milliseconds the `true` that shows a kept connection alive may take,
/// copied from `PROBE_TIMEOUT_MS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-master.ts:43`.
const DEFAULT_PROBE_TIMEOUT_MS: u64 = 5_000;
/// Destination word of a call that travels a kept connection,
/// copied from `KEPT_DESTINATION` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-way.ts:27`.
const KEPT_DESTINATION: &str = "mvm-kept";
/// Words OpenSSH writes when a call never reached the server,
/// copied from `NEVER_SENT_MARKERS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-master.ts:51`.
const NEVER_SENT_MARKERS: [&str; 3] = [
    "session request failed",
    "Control socket connect(",
    "\" does not exist",
];
/// Name of the folder under the runtime folder holding kept sockets and message files,
/// copied from `GCLOUD_SOCKET_FOLDER_NAME` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:50`.
const SOCKET_FOLDER_NAME: &str = "mvm-gcloud-ssh";
/// Longest Unix socket path in bytes,
/// copied from `SOCKET_PATH_MAX_BYTES` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:55`.
const SOCKET_PATH_MAX_BYTES: usize = 107;
/// Bytes OpenSSH adds to the socket name while making it,
/// copied from `SOCKET_TEMPORARY_SUFFIX_BYTES` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:61`.
const SOCKET_TEMPORARY_SUFFIX_BYTES: usize = 17;
/// Hexadecimal characters of each half of a socket name,
/// copied from `NAME_HASH_CHARACTERS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:66`.
const NAME_HASH_CHARACTERS: usize = 12;
/// Permission bits of group and everyone else,
/// copied from `OTHERS_MODE_BITS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:88`.
const OTHERS_MODE_BITS: u32 = 0o077;
/// Characters OpenSSH would read otherwise inside `ControlPath`,
/// copied from `UNUSABLE_PATH_CHARACTERS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:99`.
const UNUSABLE_PATH_CHARACTERS: [char; 7] = ['%', ' ', '\t', '\n', '"', '\'', '\\'];

/// What one ssh call answered.
/// What:
///     `SshAnswer` holds the command's status,
/// its two streams,
/// ssh's own messages in the message file and the deadline flag.
///     Its sibling is today's `GcloudAnswer` with its messages kept apart.
/// Why:
///     The client's messages decide whether a call never reached the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SshAnswer = { status?: number; stdout: string; stderr: string; messages: string; timedOut: boolean };
/// ```
pub(crate) struct SshAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended the call.
    pub(crate) status: Option<i32>,
    /// Standard output of the remote command.
    pub(crate) stdout: String,
    /// Standard error of the remote command with ssh's messages merged as today.
    pub(crate) stderr: String,
    /// What ssh wrote to its `-E` message file,
    /// empty when it wrote none.
    pub(crate) messages: String,
    /// Whether the deadline ended the call.
    pub(crate) timed_out: bool,
}

/// Read the ssh command today's program runs.
/// What:
///     `pub(crate) fn ssh_command` answers `ssh` when the variable is empty or unset,
///     or the parsed JSON array's executable and leading words.
///     Its sibling is today's `gcloudOpenSshCommand`.
/// Why:
///     A malformed variable hands the call over before any program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudOpenSshCommand({ variable }): readonly [string, ...string[]] { ... }
/// ```
pub(crate) fn ssh_command() -> Option<(String, Vec<String>)> {
    let value: String = env::var(GCLOUD_SSH_COMMAND_ENV).unwrap_or_default();
    if value.is_empty() {
        return Some((String::from("ssh"), Vec::new()));
    }
    return parse_json_command(value.as_str());
}

/// Read the network route today's program uses.
/// What:
///     `fn network_route` answers `iap-nat` when the variable is empty after JavaScript's trim,
///     either route the variable names,
/// or nothing when it names anything else.
///     Its sibling is today's `gcloudNetworkRoute`.
/// Why:
///     The route is part of the socket's reach hash and a malformed one hands the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudNetworkRoute(): 'iap-nat' | 'external-ip' { ... }
/// ```
fn network_route() -> Option<String> {
    let raw: String = env::var(GCLOUD_NETWORK_ENV).unwrap_or_default();
    let trimmed: &str = trim_javascript(raw.as_str());
    if trimmed.is_empty() {
        return Some(String::from(DEFAULT_NETWORK_ROUTE));
    }
    if trimmed == "iap-nat" || trimmed == "external-ip" {
        return Some(trimmed.to_owned());
    }
    return None;
}

/// Read the home folder today's program builds the data and configuration paths from.
/// What:
///     `fn home_folder` answers `HOME` when it is set and not empty,
/// else nothing.
///     Its sibling is Node's `os.homedir`,
/// which falls back to the account database.
/// Why:
///     A home this program cannot name is handed over before the socket's path is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homedir } from 'node:os';
/// ```
fn home_folder() -> Option<String> {
    let home: String = env::var("HOME").ok()?;
    if home.is_empty() {
        return None;
    }
    return Some(home);
}

/// Read the gcloud data folder today's program uses.
/// What:
///     `fn data_folder` answers `MVM_GCLOUD_DATA_DIR` when it is set and not empty,
///     else `<home>/.local/share/mvm/gcloud`.
///     Its sibling is today's `gcloudDataDir`.
/// Why:
///     The data folder is part of the socket's reach hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudDataDir(): string { const override = process.env.MVM_GCLOUD_DATA_DIR; return (override === undefined || override === '') ? join(DATA_DIR, 'gcloud') : override; }
/// ```
fn data_folder(home: &str) -> String {
    let override_value: String = env::var(GCLOUD_DATA_DIR_ENV).unwrap_or_default();
    if !override_value.is_empty() {
        return override_value;
    }
    return Path::new(home)
        .join(".local")
        .join("share")
        .join("mvm")
        .join("gcloud")
        .to_string_lossy()
        .into_owned();
}

/// Read one gcloud configuration file's text,
/// or the word `unread` when it cannot be read.
/// What:
///     `fn configuration_text` answers the file's lossy UTF-8 text or `unread` on any read failure.
///     Its sibling is today's `configurationText`.
/// Why:
///     The socket's reach hash hashes both files and a file that cannot be read hashes as `unread`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function configurationText(path: string): Promise<string> { try { return await readFile(path, 'utf8'); } catch { return 'unread'; } }
/// ```
fn configuration_text(path: &Path) -> String {
    return match fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        Err(_) => String::from("unread"),
    };
}

/// Read every Cloud SDK variable in the order today's program hashes them.
/// What:
///     `fn cloud_sdk_variables` answers `NAME=value` entries for variables starting `CLOUDSDK_`,
///     sorted by their name as JavaScript sorts strings.
///     Its sibling is the sorted map of today's `reachHash`.
/// Why:
///     Every Cloud SDK variable is part of the socket's reach hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.keys(variables).filter((key) => key.startsWith('CLOUDSDK_')).toSorted().map((key) => `${key}=${variables[key] ?? ''}`);
/// ```
fn cloud_sdk_variables() -> Vec<String> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (name, value) in env::vars_os() {
        let Some(key) = name.to_str() else {
            continue;
        };
        if !key.starts_with(CLOUDSDK_VARIABLE_PREFIX) {
            continue;
        }
        pairs.push((key.to_owned(), value.to_string_lossy().into_owned()));
    }
    pairs.sort_by(|left, right| return left.0.encode_utf16().cmp(right.0.encode_utf16()));
    let mut entries: Vec<String> = Vec::with_capacity(pairs.len());
    for (key, value) in pairs {
        entries.push(format!("{key}={value}"));
    }
    return entries;
}

/// Name the socket a kept connection to one machine listens on.
/// What:
///     `pub(crate) fn socket_path` hashes the machine name for the prefix and
///     the project,
/// zones,
/// route,
/// data folder,
/// Cloud SDK variables and active configuration for the reach,
///     and answers nothing when the route is malformed or no home folder can be named.
///     Its sibling is today's `gcloudSocketPath`.
/// Why:
///     Both programs must travel the same socket for one machine on this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gcloudSocketPath({ folder, name }): Promise<string> { return join(folder, `${gcloudSocketNamePrefix(name)}${await reachHash()}`); }
/// ```
pub(crate) fn socket_path(
    name: &str,
    folder: &Path,
) -> Option<PathBuf> {
    let home: String = home_folder()?;
    let route: String = network_route()?;
    let project: String = env::var(GCLOUD_PROJECT_ENV).unwrap_or_default();
    let zones: String = env::var(GCLOUD_ZONES_ENV).unwrap_or_default();
    let data: String = data_folder(home.as_str());
    let config_folder: PathBuf = match env::var(CLOUDSDK_CONFIG_ENV) {
        Ok(configured) => PathBuf::from(configured),
        Err(_) => Path::new(home.as_str()).join(".config").join("gcloud"),
    };
    let active_file: String = configuration_text(config_folder.join("active_config").as_path());
    let active: String = match env::var(CLOUDSDK_ACTIVE_CONFIG_NAME_ENV) {
        Ok(configured) => configured,
        Err(_) => trim_javascript(active_file.as_str()).to_owned(),
    };
    let settings_path: PathBuf = config_folder
        .join("configurations")
        .join(format!("config_{active}"));
    let settings: String = configuration_text(settings_path.as_path());
    let cloud_sdk: Vec<String> = cloud_sdk_variables();
    let reach_parts: serde_json::Value = serde_json::Value::Array(vec![
        serde_json::Value::from(project),
        serde_json::Value::from(zones),
        serde_json::Value::from(route),
        serde_json::Value::from(data),
        serde_json::Value::from(cloud_sdk),
        serde_json::Value::from(settings),
    ]);
    let reach_text: String =
        serde_json::to_string(&reach_parts).unwrap_or_else(|_error| return String::from("[]"));
    let prefix: String = short_hash(name);
    let reach: String = short_hash(reach_text.as_str());
    return Some(folder.join(format!("{prefix}-{reach}")));
}

/// Find and make the folder holding kept sockets and ssh's message files.
/// What:
///     `pub(crate) fn socket_folder` checks `XDG_RUNTIME_DIR` is absolute,
///     the path is short enough and holds no character OpenSSH reads otherwise,
///     makes the folder private and answers it,
///     or nothing when it cannot be used.
///     Its sibling is today's `gcloudSocketFolder`.
/// Why:
///     Today's program hands over when no folder can hold a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gcloudSocketFolder(): Promise<string | typeof NO_SOCKET_FOLDER> { ... }
/// ```
pub(crate) fn socket_folder() -> Option<PathBuf> {
    let runtime: String = env::var("XDG_RUNTIME_DIR").ok()?;
    if !Path::new(runtime.as_str()).is_absolute() {
        return None;
    }
    let folder: PathBuf = Path::new(runtime.as_str()).join(SOCKET_FOLDER_NAME);
    let sample: String = format!(
        "{}-{}",
        "0".repeat(NAME_HASH_CHARACTERS),
        "0".repeat(NAME_HASH_CHARACTERS)
    );
    let longest: usize = folder.join(sample).as_os_str().len() + SOCKET_TEMPORARY_SUFFIX_BYTES;
    let folder_text: String = folder.to_string_lossy().into_owned();
    if longest > SOCKET_PATH_MAX_BYTES
        || UNUSABLE_PATH_CHARACTERS
            .iter()
            .any(|character| return folder_text.contains(*character))
    {
        return None;
    }
    let made: std::io::Result<()> = fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder.as_path());
    if made.is_err() {
        return None;
    }
    let found = fs::symlink_metadata(folder.as_path()).ok()?;
    let own_uid: u32 = rustix::process::getuid().as_raw();
    let private: bool =
        found.is_dir() && found.uid() == own_uid && ((found.mode() & OTHERS_MODE_BITS) == 0);
    if !private {
        return None;
    }
    return Some(folder);
}

/// Read the probe's deadline as today's program does.
/// What:
///     `fn probe_timeout_ms` answers `MVM_GCLOUD_CONNECTION_PROBE_MS` when it is a finite number above zero,
///     and the five-second default otherwise.
///     Its sibling is today's `probeTimeoutMs`.
/// Why:
///     A live connection taken for dead only costs a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeTimeoutMs(): number { const named = Number(process.env.MVM_GCLOUD_CONNECTION_PROBE_MS ?? ''); return (Number.isFinite(named) && named > 0) ? named : PROBE_TIMEOUT_MS; }
/// ```
fn probe_timeout_ms() -> u64 {
    let raw: String = env::var(GCLOUD_CONNECTION_PROBE_ENV).unwrap_or_default();
    let trimmed: &str = trim_javascript(raw.as_str());
    if trimmed.is_empty() {
        return DEFAULT_PROBE_TIMEOUT_MS;
    }
    let Ok(number) = trimmed.parse::<f64>() else {
        return DEFAULT_PROBE_TIMEOUT_MS;
    };
    if !number.is_finite() || number <= 0.0 {
        return DEFAULT_PROBE_TIMEOUT_MS;
    }
    return number as u64;
}

/// Build the OpenSSH option words of a call that only travels the kept connection.
/// What:
///     `pub(crate) fn kept_options` answers today's `-F /dev/null`,
/// `ControlPath`,
/// `ControlMaster=no`,
/// `ProxyCommand=false`,
/// `LogLevel=DEBUG1` and `BatchMode=yes` words.
///     Its sibling is today's `keptOptions` in the gcloud backend.
/// Why:
///     A call over an existing connection never connects by itself and reports the client's own messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptOptions = (socket) => ['-F', '/dev/null', '-o', `ControlPath=${socket}`, '-o', 'ControlMaster=no', '-o', 'ProxyCommand=false', '-o', 'LogLevel=DEBUG1', '-o', 'BatchMode=yes'];
/// ```
pub(crate) fn kept_options(socket: &str) -> Vec<String> {
    return vec![
        String::from("-F"),
        String::from("/dev/null"),
        String::from("-o"),
        format!("ControlPath={socket}"),
        String::from("-o"),
        String::from("ControlMaster=no"),
        String::from("-o"),
        String::from("ProxyCommand=false"),
        String::from("-o"),
        String::from("LogLevel=DEBUG1"),
        String::from("-o"),
        String::from("BatchMode=yes"),
    ];
}

/// Remove ssh's debug lines and trailing whitespace from its messages.
/// What:
///     `fn without_debug_lines` drops lines beginning with `debug1:` and trims the end.
///     Its sibling is today's `withoutDebugLines`.
/// Why:
///     The merged standard error keeps only the lines the caller never asked for out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutDebugLines = (messages) => messages.split('\n').filter((line) => !line.startsWith('debug1:')).join('\n').trimEnd();
/// ```
fn without_debug_lines(messages: &str) -> String {
    let kept: Vec<&str> = messages
        .split('\n')
        .filter(|line| return !line.starts_with("debug1:"))
        .collect();
    return kept.join("\n").trim_end().to_owned();
}

/// Join the remote standard error and ssh's own messages as today does.
/// What:
///     `fn merged_stderr` keeps both non-empty parts joined by a newline,
/// after removing ssh's debug lines.
///     Its sibling is today's `runSshKeepingItsMessagesApart` standard-error join.
/// Why:
///     A broken connection and a failed command keep today's exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [answer.stderr, withoutDebugLines(messages)].filter((text) => text !== '').join('\n');
/// ```
fn merged_stderr(
    remote_stderr: &str,
    messages: &str,
) -> String {
    let cleaned: String = without_debug_lines(messages);
    let mut parts: Vec<&str> = Vec::new();
    if !remote_stderr.is_empty() {
        parts.push(remote_stderr);
    }
    if !cleaned.is_empty() {
        parts.push(cleaned.as_str());
    }
    return parts.join("\n");
}

/// Whether the client's own messages say the call never reached the server.
/// What:
///     `pub(crate) fn was_never_sent` checks the three markers OpenSSH writes for a refused session or absent socket.
///     Its sibling is today's `wasNeverSent`.
/// Why:
///     A call that never reached the server ran nothing and may be handed over whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wasNeverSent = (messages) => NEVER_SENT_MARKERS.some((marker) => messages.includes(marker));
/// ```
pub(crate) fn was_never_sent(messages: &str) -> bool {
    for marker in NEVER_SENT_MARKERS {
        if messages.contains(marker) {
            return true;
        }
    }
    return false;
}

/// Run `ssh` once with its `-E` message file and answer its streams and messages.
/// What:
///     `fn run_ssh` prepends `-E <log>` to the call's words,
/// starts today's configured ssh with `SHELL=/bin/sh`,
/// reads and removes the message file and joins the messages into standard error.
///     Its sibling is today's `runSshKeepingItsMessagesApart`.
/// Why:
///     A call that never reached the server must be told from a command's own error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runSshKeepingItsMessagesApart({ folder, args, deadlineMs }) { ... }
/// ```
fn run_ssh(
    program: &(String, Vec<String>),
    args: &[String],
    deadline_ms: u64,
    folder: &Path,
) -> Result<SshAnswer, String> {
    let (executable, leading) = program;
    let log: PathBuf = folder.join(format!("log-{}", unique_token()));
    let log_text: String = log.to_string_lossy().into_owned();
    let mut tail: Vec<String> = Vec::with_capacity(args.len() + 2);
    tail.push(String::from("-E"));
    tail.push(log_text);
    tail.extend_from_slice(args);
    let tail_refs: Vec<&str> = tail.iter().map(|word| return word.as_str()).collect();
    let answer: Result<ProgramAnswer, std::io::Error> = run_program(
        executable.as_str(),
        leading.as_slice(),
        tail_refs.as_slice(),
        &[("SHELL", "/bin/sh")],
        None,
        Some(deadline_ms),
    );
    let messages: String = match fs::read(log.as_path()) {
        Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        Err(_) => String::new(),
    };
    let _ = fs::remove_file(log.as_path());
    return match answer {
        Ok(finished) => Ok(SshAnswer {
            status: finished.status,
            stdout: finished.stdout,
            stderr: merged_stderr(finished.stderr.as_str(), messages.as_str()),
            messages,
            timed_out: finished.timed_out,
        }),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(missing_program_sentence(
                    executable.as_str(),
                    GCLOUD_OPENSSH_REMEDY,
                ));
            }
            return Err(error.to_string());
        }
    };
}

/// Ask whether the kept connection at one socket answers.
/// What:
///     `pub(crate) fn kept_connection_answers` runs `true` over the kept-only words within the probe bound,
///     answering alive only when it finished with status zero.
///     Its sibling is today's `askKeptConnection` for its alive case.
/// Why:
///     A connection that does not answer hands the whole call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askKeptConnection({ folder, socket }): Promise<'alive' | 'dead' | 'full'> { ... }
/// ```
pub(crate) fn kept_connection_answers(
    program: &(String, Vec<String>),
    socket: &str,
    folder: &Path,
) -> bool {
    let mut args: Vec<String> = kept_options(socket);
    args.push(String::from("-T"));
    args.push(String::from(KEPT_DESTINATION));
    args.push(String::from("--"));
    args.push(String::from("true"));
    let answer: Result<SshAnswer, String> =
        run_ssh(program, args.as_slice(), probe_timeout_ms(), folder);
    return match answer {
        Ok(finished) => !finished.timed_out && finished.status == Some(0),
        Err(_) => false,
    };
}

/// Send one command over the kept connection at one socket.
/// What:
///     `pub(crate) fn send_over_kept` runs `ssh` with the kept-only words,
/// `-T`,
/// the kept destination and the command line.
///     Its sibling is today's `sendOverKept`.
/// Why:
///     The command reaches the machine without opening any connection of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendOverKept({ call, socket }) { return await send({ call, way: { destination: KEPT_DESTINATION, options: keptOptions(socket) } }); }
/// ```
pub(crate) fn send_over_kept(
    program: &(String, Vec<String>),
    socket: &str,
    command: &str,
    deadline_ms: u64,
    folder: &Path,
) -> Result<SshAnswer, String> {
    let mut args: Vec<String> = kept_options(socket);
    args.push(String::from("-T"));
    args.push(String::from(KEPT_DESTINATION));
    args.push(String::from("--"));
    args.push(command.to_owned());
    return run_ssh(program, args.as_slice(), deadline_ms, folder);
}

/// Give the real `ssh -G` the words our kept call builds.
#[cfg(test)]
#[path = "gcloud_exec_kept_tests.rs"]
mod tests;
