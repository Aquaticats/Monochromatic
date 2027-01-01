//! What:
//!     Loads the Google Cloud backend's ssh settings,
//!     finds the runtime socket folder for ssh's own message file,
//!     runs `ssh` with today's OpenSSH options and route,
//!     and keeps ssh's own messages apart from the command's output.
//! Why:
//!     The first cut answers a plain Google Cloud `exec` by opening an `ssh` connection with today's key,
//!     host-key file,
//!     IAP tunnel command and external address,
//!     and words a broken connection with ssh's own messages as today.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{ssh-arguments,ssh-key,kept-ssh-connection-socket,kept-ssh-connection-way,kept-ssh-connection-client}.ts
//! ```

/// Import the program answer and runner shared with the listings.
use crate::running_a_program_with_a_deadline::{
    ProgramAnswer,
    missing_program_sentence,
    parse_json_command,
    run_program,
};
/// Import the shell-line builder shared with Beam's and Podman's exec.
use crate::shell_line_from_exec_words::shell_line_from_words;
/// Import the unique message-file name shared with host calls.
use crate::ssh_to_a_host::unique_token;
/// Import the environment reader for the settings every call reads.
use std::env;
/// Import the filesystem calls that make and inspect the socket folder and read the message file.
use std::fs;
/// Import the Unix mode extensions for the socket folder.
use std::os::unix::fs::{
    DirBuilderExt as _,
    MetadataExt as _,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Advice printed when the configured `ssh` command cannot start,
/// copied from `GCLOUD_OPENSSH_REMEDY` in `package/mvm/cli/src/backend/gcloud/ssh-key.ts:52`.
const GCLOUD_OPENSSH_REMEDY: &str = "The gcloud backend needs an OpenSSH client (`ssh-keygen` for its host keypair), on PATH; install the host package that provides it.";
/// Environment variable naming the ssh command,
/// as a JSON array.
const GCLOUD_SSH_COMMAND_ENV: &str = "MVM_GCLOUD_SSH_COMMAND";
/// Environment variable naming the kept connection's idle seconds.
const GCLOUD_CONNECTION_IDLE_ENV: &str = "MVM_GCLOUD_CONNECTION_IDLE_SECONDS";
/// Environment variable naming the route a machine reaches the network on.
const GCLOUD_NETWORK_ENV: &str = "MVM_GCLOUD_NETWORK";
/// Environment variable moving the gcloud data folder.
const GCLOUD_DATA_DIR_ENV: &str = "MVM_GCLOUD_DATA_DIR";
/// Name of the folder under the runtime folder holding kept sockets and message files.
const SOCKET_FOLDER_NAME: &str = "mvm-gcloud-ssh";
/// Longest Unix socket path in bytes.
const SOCKET_PATH_MAX_BYTES: usize = 107;
/// Bytes OpenSSH adds to the socket name while making it.
const SOCKET_TEMPORARY_SUFFIX_BYTES: usize = 17;
/// Hexadecimal characters of each half of a socket name.
const NAME_HASH_CHARACTERS: usize = 12;
/// Permission bits of group and everyone else.
const OTHERS_MODE_BITS: u32 = 0o077;
/// Characters OpenSSH would read otherwise inside `ControlPath`.
const UNUSABLE_PATH_CHARACTERS: [char; 7] = ['%', ' ', '\t', '\n', '"', '\'', '\\'];
/// Seconds a kept connection stays open with no call on it by default.
const DEFAULT_CONNECTION_IDLE_SECONDS: u64 = 60;

/// The settings every ssh call reads.
pub(crate) struct GcloudSshSettings {
    /// Configured ssh executable.
    pub(crate) executable: String,
    /// Words placed before ssh's own arguments.
    pub(crate) leading: Vec<String>,
    /// Route the machine reaches the network on.
    pub(crate) network_route: String,
    /// Path of the managed private key.
    pub(crate) key_path: String,
    /// Path of the managed known-hosts file.
    pub(crate) known_hosts_path: String,
}

/// What one ssh call answered.
pub(crate) struct SshAnswer {
    /// Exit status,
    /// or nothing when a signal or deadline ended the call.
    pub(crate) status: Option<i32>,
    /// Standard output of the remote command.
    pub(crate) stdout: String,
    /// Standard error of the remote command,
    /// with ssh's own messages merged.
    pub(crate) stderr: String,
    /// Whether the deadline ended the call.
    pub(crate) timed_out: bool,
}

/// Parse a positive whole number variable,
/// answering its fallback when empty.
/// What:
///     `fn positive_number` accepts only a whole number above zero,
/// as today's `gcloudConnectionIdleSeconds` does.
///     Its sibling is `milliseconds_or_fallback`,
///which this cut does not need.
/// Why:
///     A malformed idle setting is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function positiveNumber(variable: string, fallback: number): number | undefined { ... }
/// ```
fn positive_number(
    variable: &str,
    fallback: u64,
) -> Option<u64> {
    let value: String = env::var(variable).unwrap_or_default();
    if value.is_empty() {
        return Some(fallback);
    }
    let Ok(number) = value.trim().parse::<f64>() else {
        return None;
    };
    if !number.is_finite() || number.fract() != 0.0 || number <= 0.0 || number > u64::MAX as f64 {
        return None;
    }
    return Some(number as u64);
}

/// Load the ssh settings,
/// or nothing when one belongs to a malformed call.
/// What:
///     `pub(crate) fn load_settings` reads the ssh command,
///     idle setting,
///     route and managed key paths,
///     and answers nothing when one is malformed.
///     Its sibling is today's separate readers.
/// Why:
///     A malformed variable is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settings() { return { executable, leading, networkRoute, keyPath, knownHostsPath }; }
/// ```
pub(crate) fn load_settings() -> Option<GcloudSshSettings> {
    let command_text: String = env::var(GCLOUD_SSH_COMMAND_ENV).unwrap_or_default();
    let (executable, leading): (String, Vec<String>) = if command_text.is_empty() {
        (String::from("ssh"), Vec::new())
    } else {
        parse_json_command(command_text.as_str())?
    };
    let _idle_seconds: u64 =
        positive_number(GCLOUD_CONNECTION_IDLE_ENV, DEFAULT_CONNECTION_IDLE_SECONDS)?;
    let raw_route: String = env::var(GCLOUD_NETWORK_ENV).unwrap_or_default();
    let route: &str = raw_route.trim();
    let network_route: String = if route.is_empty() {
        String::from("iap-nat")
    } else if route == "iap-nat" || route == "external-ip" {
        route.to_owned()
    } else {
        return None;
    };
    let home: String = env::var("HOME").ok()?;
    let data_override: String = env::var(GCLOUD_DATA_DIR_ENV).unwrap_or_default();
    let data_dir: String = if data_override.is_empty() {
        format!("{home}/.local/share/mvm/gcloud")
    } else {
        data_override
    };
    return Some(GcloudSshSettings {
        executable,
        leading,
        network_route,
        key_path: format!("{data_dir}/id_ed25519"),
        known_hosts_path: format!("{data_dir}/known_hosts"),
    });
}

/// Find and make the folder holding kept sockets and ssh's message files,
/// or nothing when it cannot be used.
/// What:
///     `pub(crate) fn socket_folder` checks `XDG_RUNTIME_DIR`,
///     the path length and characters,
///     makes the folder private and answers it.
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

/// Build today's OpenSSH option tokens for a gcloud connection.
/// What:
///     `pub(crate) fn open_ssh_options` answers today's `-F`,
/// `-i`,
/// known-hosts,
/// strict-host-key,
/// identity and keep-alive options.
///     Its sibling is today's `gcloudOpenSshOptionTokens`.
/// Why:
///     Every direct connection passes the same managed key and host-key policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gcloudOpenSshOptionTokens = ({ keyPath, knownHostsPath }) => ['-F', '/dev/null', ...];
/// ```
pub(crate) fn open_ssh_options(settings: &GcloudSshSettings) -> Vec<String> {
    let mut options: Vec<String> = vec![
        String::from("-F"),
        String::from("/dev/null"),
        String::from("-i"),
        settings.key_path.clone(),
        String::from("-o"),
        format!("UserKnownHostsFile={}", settings.known_hosts_path),
        String::from("-o"),
        String::from("StrictHostKeyChecking=accept-new"),
        String::from("-o"),
        String::from("IdentitiesOnly=yes"),
        String::from("-o"),
        String::from("ConnectTimeout=10"),
        String::from("-o"),
        String::from("ServerAliveInterval=15"),
        String::from("-o"),
        String::from("ServerAliveCountMax=3"),
    ];
    options.shrink_to_fit();
    return options;
}

/// The route options that reach a machine with `ssh`.
/// What:
///     `pub(crate) fn route_options` answers an IAP tunnel proxy command for `iap-nat`
///     or `-o HostName=` for `external-ip`.
///     Its sibling is today's `directWay` route options.
/// Why:
///     The connection follows the same route today's program uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function routeOptions(route, zone, name, projectArgs, externalAddress) { ... }
/// ```
pub(crate) fn route_options(
    route: &str,
    zone: &str,
    name: &str,
    project_args: &[String],
    external_address: &str,
) -> Vec<String> {
    if route == "iap-nat" {
        let mut tunnel: Vec<String> = vec![
            String::from("gcloud"),
            String::from("compute"),
            String::from("start-iap-tunnel"),
            format!("mvm-{name}"),
            String::from("22"),
            String::from("--listen-on-stdin"),
            format!("--zone={zone}"),
        ];
        tunnel.extend_from_slice(project_args);
        tunnel.push(String::from("--verbosity=warning"));
        let quoted: String = shell_line_from_words(tunnel.as_slice());
        let proxy: String = format!("{quoted} 2>/dev/null").replace('%', "%%");
        return vec![
            String::from("-o"),
            format!("ProxyCommand={proxy}"),
            String::from("-o"),
            String::from("ProxyUseFdpass=no"),
        ];
    }
    return vec![String::from("-o"), format!("HostName={external_address}")];
}

/// The account one machine logs in as,
/// from its guest-account label.
/// What:
///     `pub(crate) fn guest_account` answers `cachyos` for a machine carrying that label,
///     else `ubuntu`.
///     Its sibling is today's `gcloudGuestAccountOf`.
/// Why:
///     The destination is built from this account and the instance number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gcloudGuestAccountOf = (labels) => labels['mvm-guest-account'] === 'cachyos' ? 'cachyos' : 'ubuntu';
/// ```
pub(crate) fn guest_account(labels: &std::collections::HashMap<String, String>) -> &'static str {
    if labels.get("mvm-guest-account").map(String::as_str) == Some("cachyos") {
        return "cachyos";
    }
    return "ubuntu";
}

/// Remove ssh's debug lines and trailing whitespace from its messages.
/// What:
///     `pub(crate) fn without_debug_lines` drops lines beginning with `debug1:` and trims the end.
///     Its sibling is today's `withoutDebugLines`.
/// Why:
///     A client message file keeps debug lines the caller never asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutDebugLines = (messages) => messages.split('\n').filter((line) => !line.startsWith('debug1:')).join('\n').trimEnd();
/// ```
pub(crate) fn without_debug_lines(messages: &str) -> String {
    let kept: Vec<&str> = messages
        .split('\n')
        .filter(|line| return !line.starts_with("debug1:"))
        .collect();
    return kept.join("\n").trim_end().to_owned();
}

/// Join the remote standard error and ssh's own messages as today does.
/// What:
///     `fn merged_stderr` keeps ssh's messages without debug lines,
/// joining both non-empty parts with a newline;
///     an empty remote standard error keeps the messages' own trailing newline,
///which is the fallback answer's shape.
///     Its sibling is today's `runSshKeepingItsMessagesApart` stderr join.
/// Why:
///     A broken connection and a fallback failure keep today's exact trailing bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const join = (stderr, messages) => [stderr, withoutDebugLines(messages)].filter((text) => text !== '').join('\n');
/// ```
fn merged_stderr(
    stderr: &str,
    messages: &str,
) -> String {
    if stderr.is_empty() {
        let kept: Vec<&str> = messages
            .split('\n')
            .filter(|line| return !line.starts_with("debug1:"))
            .collect();
        return kept.join("\n");
    }
    let clean: String = without_debug_lines(messages);
    if clean.is_empty() {
        return stderr.to_owned();
    }
    return format!("{stderr}\n{clean}");
}

/// Run `ssh` once with its `-E` message file and answer its streams.
/// What:
///     `pub(crate) fn send_with_ssh` prepends `-E <log>`,
/// starts today's configured ssh with `SHELL=/bin/sh`,
/// reads and removes the message file,
/// merges its messages into standard error,
/// and answers status,
/// streams and the deadline flag.
///     Its sibling is today's `runSshKeepingItsMessagesApart`.
/// Why:
///     A call that never reached the server must be told from a command's own error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runSshKeepingItsMessagesApart({ folder, args, deadlineMs }) { ... }
/// ```
pub(crate) fn send_with_ssh(
    settings: &GcloudSshSettings,
    args: &[String],
    deadline_ms: u64,
    folder: &Path,
) -> Result<SshAnswer, String> {
    let log: PathBuf = folder.join(format!("log-{}", unique_token()));
    let log_text: String = log.to_string_lossy().into_owned();
    let mut tail: Vec<String> = Vec::with_capacity(args.len() + 2);
    tail.push(String::from("-E"));
    tail.push(log_text);
    tail.extend_from_slice(args);
    let tail_refs: Vec<&str> = tail.iter().map(|word| return word.as_str()).collect();
    let answer: Result<ProgramAnswer, std::io::Error> = run_program(
        settings.executable.as_str(),
        settings.leading.as_slice(),
        tail_refs.as_slice(),
        &[("SHELL", "/bin/sh")],
        None,
        Some(deadline_ms),
    );
    let messages: String = fs::read_to_string(log.as_path()).unwrap_or_default();
    let _ = fs::remove_file(log.as_path());
    return match answer {
        Ok(finished) => Ok(SshAnswer {
            status: finished.status,
            stdout: finished.stdout,
            stderr: merged_stderr(finished.stderr.as_str(), messages.as_str()),
            timed_out: finished.timed_out,
        }),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(missing_program_sentence(
                    settings.executable.as_str(),
                    GCLOUD_OPENSSH_REMEDY,
                ));
            }
            return Err(error.to_string());
        }
    };
}
