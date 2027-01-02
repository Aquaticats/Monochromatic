//! What:
//!     Names a Google Cloud kept connection's socket as today's program does,
//!     from the project,
//!     zones,
//!     route,
//!     data folder,
//!     Cloud SDK variables and active configuration on this computer,
//!     and finds the private runtime folder that holds it.
//! Why:
//!     Both programs must travel one socket for one machine,
//!     and what stands on this computer decides its name without asking Google.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The socket name and folder come from the caller's environment and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;
/// Import the filesystem calls that make and inspect the socket folder and read gcloud's configuration.
/// What:
///     `fs::read` reads a file's bytes,
///     `fs::symlink_metadata` inspects a path without following a link and `fs::DirBuilder` makes the private folder.
///     Their sibling `fs::read_to_string` refuses bytes outside UTF-8 where Node replaces them.
/// Why:
///     The reach hash hashes gcloud's configuration text and the socket folder must be private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, mkdir, readFile } from 'node:fs/promises';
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
use crate::gcloud::gcloud_sizes_settings::{
    GCLOUD_PROJECT_ENV,
    GCLOUD_ZONES_ENV,
};
/// Import the short hash shared with host calls.
/// What:
///     `short_hash` gives twelve hex digits of SHA-256.
///     Its sibling is today's `shortHash`.
/// Why:
///     The socket's name uses the same digest as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::short_hash;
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
/// copied from `DEFAULT_NETWORK_ROUTE` in `package/mvm/cli/src/backend/gcloud/config.ts:165`.
const DEFAULT_NETWORK_ROUTE: &str = "iap-external-ip";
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

/// Read the network route today's program uses.
/// What:
///     `fn network_route` answers `iap-external-ip` when the variable is empty after JavaScript's trim,
///     either route the variable names,
/// or nothing when it names anything else,
/// including the removed `iap-nat` route.
///     Its sibling is today's `gcloudNetworkRoute`.
/// Why:
///     The route is part of the socket's reach hash and a malformed or removed one hands the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudNetworkRoute(): 'iap-external-ip' | 'external-ip' { ... }
/// ```
pub(crate) fn network_route(who: &WhoAsked) -> Option<String> {
    let raw: &str = who.environment_text(GCLOUD_NETWORK_ENV).unwrap_or_default();
    let trimmed: &str = trim_javascript(raw);
    if trimmed.is_empty() {
        return Some(String::from(DEFAULT_NETWORK_ROUTE));
    }
    if trimmed == "iap-external-ip" || trimmed == "external-ip" {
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
fn home_folder(who: &WhoAsked) -> Option<String> {
    let home: String = who.home()?.to_str()?.to_owned();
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
fn data_folder(
    who: &WhoAsked,
    home: &str,
) -> String {
    let override_value: &str = who
        .environment_text(GCLOUD_DATA_DIR_ENV)
        .unwrap_or_default();
    if !override_value.is_empty() {
        return override_value.to_owned();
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

/// Compare two Cloud SDK variable pairs by name as JavaScript sorts strings.
/// What:
///     `fn compare_variable_names` compares the names by UTF-16 code units.
///     Its sibling is JavaScript's default `toSorted` order.
/// Why:
///     The socket's reach hash hashes the variables in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (left, right) => left[0].localeCompare(right[0]) === NaN ? left[0] < right[0] ? -1 : 1 : 0
/// ```
fn compare_variable_names(
    left: &(String, String),
    right: &(String, String),
) -> std::cmp::Ordering {
    return left.0.encode_utf16().cmp(right.0.encode_utf16());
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
fn cloud_sdk_variables(who: &WhoAsked) -> Vec<String> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (name, value) in who.environment_entries() {
        let Some(key) = name.to_str() else {
            continue;
        };
        if !key.starts_with(CLOUDSDK_VARIABLE_PREFIX) {
            continue;
        }
        pairs.push((key.to_owned(), value.to_string_lossy().into_owned()));
    }
    pairs.sort_by(compare_variable_names);
    let mut entries: Vec<String> = Vec::with_capacity(pairs.len());
    for (key, value) in pairs {
        entries.push(format!("{key}={value}"));
    }
    return entries;
}

/// Name the socket a kept connection to one machine listens on.
/// What:
///     `pub(crate) fn kept_connection_socket` hashes the machine name for the prefix and the project,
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
pub(crate) fn kept_connection_socket(
    who: &WhoAsked,
    name: &str,
    folder: &Path,
) -> Option<PathBuf> {
    let home: String = home_folder(who)?;
    let route: String = network_route(who)?;
    let project: String = who
        .environment_text(GCLOUD_PROJECT_ENV)
        .unwrap_or_default()
        .to_owned();
    let zones: String = who
        .environment_text(GCLOUD_ZONES_ENV)
        .unwrap_or_default()
        .to_owned();
    let data: String = data_folder(who, home.as_str());
    let config_folder: PathBuf = match who.environment_text(CLOUDSDK_CONFIG_ENV) {
        Some(configured) => PathBuf::from(configured),
        None => Path::new(home.as_str()).join(".config").join("gcloud"),
    };
    let active_file: String = configuration_text(config_folder.join("active_config").as_path());
    let active: String = match who.environment_text(CLOUDSDK_ACTIVE_CONFIG_NAME_ENV) {
        Some(configured) => configured.to_owned(),
        None => trim_javascript(active_file.as_str()).to_owned(),
    };
    let settings_path: PathBuf = config_folder
        .join("configurations")
        .join(format!("config_{active}"));
    let settings: String = configuration_text(settings_path.as_path());
    let cloud_sdk: Vec<String> = cloud_sdk_variables(who);
    let reach_parts: serde_json::Value = serde_json::Value::Array(vec![
        serde_json::Value::from(project),
        serde_json::Value::from(zones),
        serde_json::Value::from(route),
        serde_json::Value::from(data),
        serde_json::Value::from(cloud_sdk),
        serde_json::Value::from(settings),
    ]);
    let reach_text: String = match serde_json::to_string(&reach_parts) {
        Ok(text) => text,
        Err(_) => String::from("[]"),
    };
    let prefix: String = short_hash(name);
    let reach: String = short_hash(reach_text.as_str());
    return Some(folder.join(format!("{prefix}-{reach}")));
}

/// Find and make the folder holding kept sockets and ssh's message files.
/// What:
///     `pub(crate) fn kept_connection_folder` checks `XDG_RUNTIME_DIR` is absolute,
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
pub(crate) fn kept_connection_folder(who: &WhoAsked) -> Option<PathBuf> {
    let runtime: &str = who.environment_text("XDG_RUNTIME_DIR")?;
    if !Path::new(runtime).is_absolute() {
        return None;
    }
    let folder: PathBuf = Path::new(runtime).join(SOCKET_FOLDER_NAME);
    let sample: String = format!(
        "{}-{}",
        "0".repeat(NAME_HASH_CHARACTERS),
        "0".repeat(NAME_HASH_CHARACTERS)
    );
    let longest: usize = folder.join(sample).as_os_str().len() + SOCKET_TEMPORARY_SUFFIX_BYTES;
    let folder_text: String = folder.to_string_lossy().into_owned();
    let mut unusable: bool = false;
    for character in UNUSABLE_PATH_CHARACTERS {
        if folder_text.contains(character) {
            unusable = true;
            break;
        }
    }
    if longest > SOCKET_PATH_MAX_BYTES || unusable {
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
