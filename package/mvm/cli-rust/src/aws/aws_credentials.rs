//! What:
//!     Reads the profile's cached Identity Center role credentials from the AWS CLI's store
//!     and keeps them in memory for one listing.
//! Why:
//!     Today's listing signs with one `aws configure export-credentials` call per hour,
//!     while a fresh cached role credential spares that call and any write to the CLI's store;
//!     every case that would need a new token,
//!     a browser or a cache write hands the call over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/aws-credentials.ts and installed awscli botocore credentials.py
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     The profile,
/// command stand-in,
/// AWS folder path and sign-in files come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem calls that read the configuration and the cached credentials.
/// What:
///     `std::fs::read` reads a file's whole bytes.
///     Its sibling `read_to_string` refuses bytes outside UTF-8.
/// Why:
///     Node's reader replaces invalid bytes and reports an absent file as a read failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join the configuration and cache segments.
/// Why:
///     The AWS configuration and cache sit under the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the sorted map that holds each configuration section's keys.
/// What:
///     `BTreeMap` keeps keys sorted and looks them up by name.
///     Its sibling `HashMap` does not keep a stable order.
/// Why:
///     One parsed file's profiles and SSO sessions are read by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const profiles = new Map<string, Map<string, string>>();
/// ```
use std::collections::BTreeMap;

/// Import the JSON value type the cache file parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling a struct deriving `Deserialize` refuses an unknown shape with its own error.
/// Why:
///     The cache file's fields are checked by hand and any other shape hands the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the SHA-1 digest that names an AWS CLI role-credential cache file.
/// What:
///     `Sha1` is a stateful digest and `Digest` gives `new`,
/// `update` and `finalize`.
///     Their sibling `Sha256` names the provider-record and kept-file digests.
/// Why:
///     Installed botocore's SSO fetcher names its cache file by the SHA-1 of its profile arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha1::{
    Digest,
    Sha1,
};

/// Import the shared RFC 3339 moment reader and the system clock.
/// What:
///     `parse_moment` reads a cache expiration into milliseconds and `system_clock_ms` reads now.
///     Their sibling `format_iso_millis` writes moments back as text.
/// Why:
///     Credentials inside botocore's fifteen-minute renewal window hand the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(text) and Date.now().
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;
/// Import more names from the shared module.
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// Environment variable naming the configured AWS profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_PROFILE_ENV = 'MVM_AWS_PROFILE';
/// ```
const AWS_PROFILE_ENV: &str = "MVM_AWS_PROFILE";

/// Profile used when the variable names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_OWN_PROFILE = 'mvm';
/// ```
const AWS_OWN_PROFILE: &str = "mvm";

/// Environment variable naming the command that stands in for `aws`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_COMMAND_ENV = 'MVM_AWS_COMMAND';
/// ```
const AWS_COMMAND_ENV: &str = "MVM_AWS_COMMAND";

/// Environment variable naming the AWS CLI configuration file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_CONFIG_FILE_ENV = 'AWS_CONFIG_FILE';
/// ```
const AWS_CONFIG_FILE_ENV: &str = "AWS_CONFIG_FILE";

/// Environment variables that would supply static credentials ahead of the profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREDENTIAL_VARIABLES = ['AWS_ACCESS_KEY_ID', 'AWS_SECRET_ACCESS_KEY', 'AWS_SESSION_TOKEN'];
/// ```
const CREDENTIAL_VARIABLES: [&str; 3] = [
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
];

/// Profile keys whose presence changes how today's program resolves credentials.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHER_CREDENTIAL_SOURCES = ['aws_access_key_id', 'aws_secret_access_key', 'aws_session_token', 'credential_process', 'role_arn', 'source_profile', 'credential_source', 'web_identity_token_file', 'login_session', 'services'];
/// ```
const OTHER_CREDENTIAL_SOURCES: [&str; 10] = [
    "aws_access_key_id",
    "aws_secret_access_key",
    "aws_session_token",
    "credential_process",
    "role_arn",
    "source_profile",
    "credential_source",
    "web_identity_token_file",
    "login_session",
    "services",
];

/// Milliseconds before `Expiration` when botocore treats cached role credentials as expired.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROLE_CACHE_RENEW_WINDOW_MS = 15 * 60 * 1_000;
/// ```
const ROLE_CACHE_RENEW_WINDOW_MS: i64 = 15 * 60 * 1_000;

/// Credentials one listing signs its requests with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsCredentials = { accessKeyId: string; secretAccessKey: string; sessionToken: string };
/// ```
#[derive(Clone)]
pub(crate) struct AwsCredentials {
    /// Access key id Amazon names in the Authorization header.
    pub(crate) access_key_id: String,
    /// Secret access key that derives the signing key.
    pub(crate) secret_access_key: String,
    /// Temporary session token sent with every request.
    pub(crate) session_token: String,
}

/// One configuration file's profile and SSO-session sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsConfiguration = { profiles: Map<string, Map<string, string>>; sessions: Map<string, Map<string, string>> };
/// ```
struct AwsConfiguration {
    /// Profile sections by profile name.
    profiles: BTreeMap<String, BTreeMap<String, String>>,
    /// `sso-session` sections by session name.
    sessions: BTreeMap<String, BTreeMap<String, String>>,
}

/// Answer the trimmed profile variable,
/// or today's own profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awsProfile(): string { const named = (process.env.MVM_AWS_PROFILE ?? '').trim(); return named === '' ? 'mvm' : named; }
/// ```
pub(crate) fn aws_profile(who: &WhoAsked) -> String {
    let raw: &str = who.environment_text(AWS_PROFILE_ENV).unwrap_or_default();
    let named: String = raw.trim().to_owned();
    if named.is_empty() {
        return String::from(AWS_OWN_PROFILE);
    }
    return named;
}

/// Whether a stand-in command takes every Amazon read today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const awsCommandIsStandIn = () => (process.env.MVM_AWS_COMMAND ?? '') !== '';
/// ```
pub(crate) fn aws_command_is_stand_in(who: &WhoAsked) -> bool {
    let value: &str = who.environment_text(AWS_COMMAND_ENV).unwrap_or_default();
    return !value.is_empty();
}

/// Quote one text as Python's `json.dumps` does with its default ASCII escaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsonString = (text) => JSON.stringify(text).replace(/[^\x20-\x7e]/g, c => ...);
/// ```
fn json_string(text: &str) -> String {
    let mut out: String = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => {
                out.push_str(format!("\\u{:04x}", other as u32).as_str());
            }
            other if (' '..='~').contains(&other) => out.push(other),
            other => {
                let mut buffer: [u16; 2] = [0; 2];
                for unit in other.encode_utf16(&mut buffer).iter() {
                    out.push_str(format!("\\u{:04x}", *unit).as_str());
                }
            }
        }
    }
    out.push('"');
    return out;
}

/// Parse an AWS configuration file's plain INI sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAwsConfig(text: string): AwsConfiguration | undefined { ... }
/// ```
fn parse_aws_config(text: &str) -> Option<AwsConfiguration> {
    let mut profiles: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut sessions: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    // What: whether the current section is a profile or an SSO session.
    // Why:  the two header spellings fill different maps.
    let mut in_session: bool = false;
    // What: name of the section currently being read.
    // Why:  each key line belongs to this section.
    let mut current_name: String = String::new();
    // What: whether the reader stands inside a section it records.
    // Why:  keys of ignored sections such as `[services]` are skipped.
    let mut recording: bool = false;
    for raw_line in text.lines() {
        let line: &str = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            let inner = line.strip_prefix('[').and_then(|rest| {
                return rest.strip_suffix(']');
            })?;
            let name: &str = inner.trim();
            if name == "default" {
                in_session = false;
                current_name = String::from("default");
                profiles.entry(current_name.clone()).or_default();
                recording = true;
            } else if let Some(profile_name) = name.strip_prefix("profile ") {
                in_session = false;
                current_name = profile_name.trim().to_owned();
                profiles.entry(current_name.clone()).or_default();
                recording = true;
            } else if let Some(session_name) = name.strip_prefix("sso-session ") {
                in_session = true;
                current_name = session_name.trim().to_owned();
                sessions.entry(current_name.clone()).or_default();
                recording = true;
            } else {
                recording = false;
            }
            continue;
        }
        if !recording {
            continue;
        }
        let (key_part, value_part) = line.split_once('=')?;
        let key: String = key_part.trim().to_owned();
        let value: String = value_part.trim().to_owned();
        if in_session {
            sessions.get_mut(current_name.as_str())?.insert(key, value);
        } else {
            profiles.get_mut(current_name.as_str())?.insert(key, value);
        }
    }
    return Some(AwsConfiguration {
        profiles,
        sessions,
    });
}

/// Read the JSON the AWS CLI cached for one profile's SSO role credentials.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function credentialsOfCache(value: unknown, nowMs: number): AwsCredentials | undefined { ... }
/// ```
fn credentials_of_cache(
    value: &Value,
    now_ms: i64,
) -> Option<AwsCredentials> {
    let object: &serde_json::Map<String, Value> = value.as_object()?;
    if let Some(provider_type) = object.get("ProviderType").and_then(Value::as_str)
        && provider_type != "sso"
    {
        return None;
    }
    let credentials: &serde_json::Map<String, Value> = object.get("Credentials")?.as_object()?;
    let access_key_id: &str = credentials.get("AccessKeyId")?.as_str()?;
    let secret_access_key: &str = credentials.get("SecretAccessKey")?.as_str()?;
    let session_token: &str = credentials.get("SessionToken")?.as_str()?;
    let expiration: &str = credentials.get("Expiration")?.as_str()?;
    if access_key_id.is_empty() || secret_access_key.is_empty() || session_token.is_empty() {
        return None;
    }
    let expires_at_ms: i64 = parse_moment(expiration)?;
    if expires_at_ms - now_ms < ROLE_CACHE_RENEW_WINDOW_MS {
        return None;
    }
    return Some(AwsCredentials {
        access_key_id: access_key_id.to_owned(),
        secret_access_key: secret_access_key.to_owned(),
        session_token: session_token.to_owned(),
    });
}

/// Read the AWS CLI's cached role credentials for one profile,
/// or nothing when today's program would need a token,
/// browser or store write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cachedCredentials(profile: string): AwsCredentials | undefined { ... }
/// ```
pub(crate) fn read_cached_credentials(
    who: &WhoAsked,
    profile: &str,
) -> Option<AwsCredentials> {
    for variable in CREDENTIAL_VARIABLES {
        if !who
            .environment_text(variable)
            .unwrap_or_default()
            .is_empty()
        {
            return None;
        }
    }
    let home_path: &Path = who.home()?;
    let home: &str = home_path.to_str()?;
    if home.is_empty() {
        return None;
    }
    let config_env: &str = who
        .environment_text(AWS_CONFIG_FILE_ENV)
        .unwrap_or_default();
    let config_path: PathBuf = if config_env.trim().is_empty() {
        PathBuf::from(home).join(".aws").join("config")
    } else {
        let trimmed: &str = config_env.trim();
        if let Some(rest) = trimmed.strip_prefix("~/") {
            PathBuf::from(home).join(rest)
        } else {
            PathBuf::from(trimmed)
        }
    };
    let config_text: String = match fs::read(&config_path) {
        Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        Err(_) => return None,
    };
    let configuration: AwsConfiguration = parse_aws_config(config_text.as_str())?;
    let profile_values: &BTreeMap<String, String> = configuration.profiles.get(profile)?;
    for key in OTHER_CREDENTIAL_SOURCES {
        if profile_values
            .get(key)
            .map(|value| {
                return !value.is_empty();
            })
            .unwrap_or(false)
        {
            return None;
        }
    }
    let account: String = profile_values.get("sso_account_id")?.trim().to_owned();
    let role: String = profile_values.get("sso_role_name")?.trim().to_owned();
    if account.is_empty() || role.is_empty() {
        return None;
    }
    // What: the session name when the profile names an SSO session.
    // Why:  installed botocore keys the role cache by session name, or by start URL without one.
    let session_name: Option<String> = match profile_values.get("sso_session") {
        Some(value) => {
            let trimmed: &str = value.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(trimmed.to_owned())
        }
        None => None,
    };
    // What: the start address used by a legacy profile.
    // Why:  old profiles have no session section and key the cache by their start URL.
    let start_url: String = match session_name.as_ref() {
        Some(named) => {
            let session: &BTreeMap<String, String> = configuration.sessions.get(named)?;
            let start: String = session.get("sso_start_url")?.trim().to_owned();
            let region: String = session.get("sso_region")?.trim().to_owned();
            if start.is_empty() || region.is_empty() {
                return None;
            }
            if let Some(profile_start) = profile_values.get("sso_start_url")
                && profile_start.trim() != start
            {
                return None;
            }
            if let Some(profile_region) = profile_values.get("sso_region")
                && profile_region.trim() != region
            {
                return None;
            }
            start
        }
        None => {
            let start: String = profile_values.get("sso_start_url")?.trim().to_owned();
            let region: String = profile_values.get("sso_region")?.trim().to_owned();
            if start.is_empty() || region.is_empty() {
                return None;
            }
            start
        }
    };
    let arguments: String = match session_name.as_ref() {
        Some(named) => format!(
            "{{\"accountId\":{},\"roleName\":{},\"sessionName\":{}}}",
            json_string(account.as_str()),
            json_string(role.as_str()),
            json_string(named.as_str())
        ),
        None => format!(
            "{{\"accountId\":{},\"roleName\":{},\"startUrl\":{}}}",
            json_string(account.as_str()),
            json_string(role.as_str()),
            json_string(start_url.as_str())
        ),
    };
    let mut hasher = Sha1::new();
    hasher.update(arguments.as_bytes());
    let digest = hasher.finalize();
    let mut hash_hex: String = String::new();
    for byte in digest {
        hash_hex.push_str(format!("{byte:02x}").as_str());
    }
    let cache_path: PathBuf = PathBuf::from(home)
        .join(".aws")
        .join("cli")
        .join("cache")
        .join(format!("{hash_hex}.json"));
    let cache_text: Vec<u8> = fs::read(cache_path.as_path()).ok()?;
    let parsed: Value = serde_json::from_slice(cache_text.as_slice()).ok()?;
    let now_ms: i64 = system_clock_ms();
    return credentials_of_cache(&parsed, now_ms);
}
