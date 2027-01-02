//! What:
//!     Reads the project,
//!     account and auth setting from gcloud's configuration files and environment.
//! Why:
//!     A Google Cloud command names its project and account without running gcloud,
//!     and an auth setting that changes who asks is handed over before any request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-configuration.ts and gcloud-command-config.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The project,
/// account and auth setting come from the caller's environment and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem reader for gcloud's configuration files.
/// What:
///     `std::fs::read` reads a file's whole bytes.
///     Its sibling `read_to_string` refuses bytes outside UTF-8,
/// which Node's reader replaces.
/// Why:
///     The configured project and account sit in text files under gcloud's configuration folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join the configuration folder's path segments.
/// Why:
///     The configuration folder is built from `CLOUDSDK_CONFIG` or HOME.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the variable names this module reads.
/// What:
///     These constants name the environment variables today's program reads.
///     Their sibling is each literal written where it is read.
/// Why:
///     One declaration keeps the variable spellings in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GCLOUD_ACTIVE_CONFIG_ENV, GCLOUD_CONFIG_ENV, GCLOUD_CORE_PROJECT_ENV, GCLOUD_PROJECT_ENV } from './config.ts';
/// ```
use crate::gcloud::gcloud_sizes_settings::{
    GCLOUD_ACTIVE_CONFIG_ENV,
    GCLOUD_CONFIG_ENV,
    GCLOUD_CORE_PROJECT_ENV,
    GCLOUD_PROJECT_ENV,
};

/// Environment variable naming gcloud's core account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_CORE_ACCOUNT_ENV = 'CLOUDSDK_CORE_ACCOUNT';
/// ```
const GCLOUD_CORE_ACCOUNT_ENV: &str = "CLOUDSDK_CORE_ACCOUNT";

/// Prefix gcloud uses for auth settings that change who asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_AUTH_ENV_PREFIX = 'CLOUDSDK_AUTH_';
/// ```
const GCLOUD_AUTH_ENV_PREFIX: &str = "CLOUDSDK_AUTH_";

/// Auth settings in a configuration's `[auth]` section that change who asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUTH_SETTINGS = new Set(['impersonate_service_account', 'access_token_file', 'credential_file_override']);
/// ```
const AUTH_SETTINGS: [&str; 3] = [
    "impersonate_service_account",
    "access_token_file",
    "credential_file_override",
];

/// Environment variable naming the command that stands in for gcloud.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_COMMAND_ENV = 'MVM_GCLOUD_COMMAND';
/// ```
const GCLOUD_COMMAND_ENV: &str = "MVM_GCLOUD_COMMAND";

/// The project,
/// account and auth setting gcloud's configuration holds.
/// What:
///     `GcloudCoreConfiguration` holds the three values as trimmed text,
/// each empty when absent.
///     Its sibling is a failed read,
/// which leaves the caller to hand over.
/// Why:
///     The listing needs the project id for its paths and the account and auth setting for its token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudCoreProperties = { account: string; authSetting: string; project: string };
/// ```
pub(crate) struct GcloudCoreConfiguration {
    /// Configured account name,
    /// empty when absent.
    pub(crate) account: String,
    /// Auth setting that changes who asks,
    /// named as `auth/<key>`,
    /// empty when none.
    pub(crate) auth_setting: String,
    /// Configured project id,
    /// empty when absent.
    pub(crate) project: String,
}

/// Read whether a gcloud stand-in command is configured.
/// What:
///     `fn gcloud_command_is_stand_in() -> bool` answers whether `MVM_GCLOUD_COMMAND` is non-empty.
///     Its sibling is today's parser of that variable into a command array.
/// Why:
///     A stand-in command makes today's program skip its HTTPS path,
/// so this program hands that call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gcloudCommandIsStandIn = () => (process.env.MVM_GCLOUD_COMMAND ?? '') !== '';
/// ```
pub(crate) fn gcloud_command_is_stand_in(who: &WhoAsked) -> bool {
    // What: the variable's value, empty when unset.
    // Why:  an empty value keeps today's HTTPS path.
    let value: &str = who.environment_text(GCLOUD_COMMAND_ENV).unwrap_or_default();
    return !value.is_empty();
}

/// Read the trimmed project override from the environment.
/// What:
///     `pub(crate) fn gcloud_project_override() -> String` answers `MVM_GCLOUD_PROJECT` trimmed.
///     Its sibling is the configured project read from gcloud's files.
/// Why:
///     The override wins over every configured value and names `--project` for a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gcloudProjectOverride = () => (process.env.MVM_GCLOUD_PROJECT ?? '').trim();
/// ```
pub(crate) fn gcloud_project_override(who: &WhoAsked) -> String {
    let raw: &str = who.environment_text(GCLOUD_PROJECT_ENV).unwrap_or_default();
    return raw.trim().to_owned();
}

/// Read whether a text has the shape of a Google Cloud project id.
/// What:
///     `pub(crate) fn looks_like_project_id(value: &str) -> bool` requires six to thirty lowercase letters,
///     digits and hyphens,
///     beginning with a letter and not ending with a hyphen.
///     Its sibling is today's `looksLikeGcloudProjectId`.
/// Why:
///     Today's program only accepts a configured id of that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeGcloudProjectId(value: string): boolean { ... }
/// ```
pub(crate) fn looks_like_project_id(value: &str) -> bool {
    // What: the number of ASCII bytes, since every allowed character is one byte.
    // Why:  the shape allows only ASCII characters.
    let length: usize = value.len();
    if !(6..=30).contains(&length) {
        return false;
    }
    for character in value.chars() {
        let allowed: bool =
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-';
        if !allowed {
            return false;
        }
    }
    // What: the first character, or false for an empty text.
    // Why:  a project id must begin with a lowercase letter.
    let Some(first) = value.chars().next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    return !value.ends_with('-');
}

/// Read the project id from the environment or gcloud's configuration files.
/// What:
///     `pub(crate) fn project_id() -> Option<String>` reads `MVM_GCLOUD_PROJECT` first,
///     else gcloud's active configuration file under `CLOUDSDK_CONFIG` or `~/.config/gcloud`,
///     with `CLOUDSDK_CORE_PROJECT` winning over the file,
///     and answers it only when it has a project id's shape.
///     Its sibling is today's `resolveGcloudProject`,
/// which may also run gcloud.
/// Why:
///     The kept machine-types file is named by the digest of this id and a call needing gcloud is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function projectId(): string | undefined { ... }
/// ```
pub(crate) fn project_id(who: &WhoAsked) -> Option<String> {
    let override_text: String = gcloud_project_override(who);
    if !override_text.is_empty() {
        if looks_like_project_id(override_text.as_str()) {
            // What: the valid override text as an owned id.
            // Why:  the caller keeps it past this function.
            //
            // In TS you'd write (pseudocode):
            // return override;
            return Some(override_text);
        }
        // What: nothing for a malformed override.
        // Why:  today's program refuses it and this hands the call over.
        //
        // In TS you'd write (pseudocode):
        // return undefined;
        return None;
    }
    // What: the active configuration's values, or nothing when a file is unreadable.
    // Why:  a read this program cannot make is handed over to today's program.
    let configuration: GcloudCoreConfiguration = read_gcloud_core_configuration(who)?;
    if looks_like_project_id(configuration.project.as_str()) {
        // What: the configured project as an owned id.
        // Why:  the kept file's name is its digest.
        //
        // In TS you'd write (pseudocode):
        // return configured.project;
        return Some(configuration.project);
    }
    // What: nothing when no configured project has the id's shape.
    // Why:  today's program asks gcloud or refuses, which this hands over.
    //
    // In TS you'd write (pseudocode):
    // return undefined;
    return None;
}

/// Read gcloud's active configuration values from files and environment.
/// What:
///     `pub(crate) fn read_gcloud_core_configuration() -> Option<GcloudCoreConfiguration>`
///     finds the configuration folder,
///     reads the active configuration file or legacy properties file,
///     applies the project and account environment overrides,
///     and names an auth setting from the environment or the `[auth]` section.
///     Its sibling is today's `readGcloudCoreConfiguration`,
///which throws on an unreadable file.
/// Why:
///     A file this program cannot read is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readGcloudCoreConfiguration(): Promise<GcloudCoreProperties> { ... }
/// ```
pub(crate) fn read_gcloud_core_configuration(who: &WhoAsked) -> Option<GcloudCoreConfiguration> {
    // What: the folder gcloud keeps its configuration in, or nothing when HOME is unset.
    // Why:  every path below is joined onto it.
    let folder: PathBuf = gcloud_configuration_folder(who)?;
    // What: the active configuration name, from its variable, `active_config` file or `default`.
    // Why:  the named configuration's file holds the project and account.
    let name: String = active_configuration_name(folder.as_path(), who)?;
    // What: the configuration values collected so far.
    // Why:  the file's values are overridden by the environment below.
    //
    // In TS you'd write (pseudocode):
    // let values = { account: '', authSetting: '', project: '' };
    let mut values: GcloudCoreConfiguration = GcloudCoreConfiguration {
        account: String::new(),
        auth_setting: String::new(),
        project: String::new(),
    };
    if name != "NONE" {
        // What: path of the active named configuration file.
        // Why:  today's program reads this file before the legacy one.
        let config_path: PathBuf = folder.join("configurations").join(format!("config_{name}"));
        match read_text_or_absent(config_path.as_path())? {
            // The named configuration file holds the values.
            Some(text) => {
                values = core_properties_of(text.as_str());
            }
            // Without it today's program reads the legacy properties file.
            None => {
                let legacy_path: PathBuf = folder.join("properties");
                if let Some(legacy) = read_text_or_absent(legacy_path.as_path())? {
                    values = core_properties_of(legacy.as_str());
                }
            }
        }
    }
    // What: the project environment override, trimmed.
    // Why:  it wins over the file's value.
    let project_env: String = who
        .environment_text(GCLOUD_CORE_PROJECT_ENV)
        .unwrap_or_default()
        .trim()
        .to_owned();
    if !project_env.is_empty() {
        values.project = project_env;
    }
    // What: the account environment override, trimmed.
    // Why:  it wins over the file's value.
    let account_env: String = who
        .environment_text(GCLOUD_CORE_ACCOUNT_ENV)
        .unwrap_or_default()
        .trim()
        .to_owned();
    if !account_env.is_empty() {
        values.account = account_env;
    }
    // What: the first non-empty `CLOUDSDK_AUTH_*` variable's name, or empty.
    // Why:  such a variable changes who asks and makes today's program use gcloud instead of HTTPS.
    let mut auth_env: String = String::new();
    for (variable_name, variable_value) in who.environment_entries() {
        let Some(key) = variable_name.to_str() else {
            continue;
        };
        if !key.starts_with(GCLOUD_AUTH_ENV_PREFIX) {
            continue;
        }
        let value_text: String = variable_value.to_string_lossy().trim().to_owned();
        if !value_text.is_empty() {
            auth_env = key.to_owned();
            break;
        }
    }
    if !auth_env.is_empty() {
        values.auth_setting = auth_env;
    }
    return Some(values);
}

/// Read the folder gcloud keeps its configuration in.
/// What:
///     `fn gcloud_configuration_folder() -> Option<PathBuf>` answers `CLOUDSDK_CONFIG` when non-empty,
///     else `HOME/.config/gcloud`.
///     Its sibling is the folder of the token database,
/// which sits in the same place.
/// Why:
///     Both the project and account files live under this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudConfigurationFolder(): string { const configured = process.env.CLOUDSDK_CONFIG; if (configured) return configured; return join(homedir(), '.config', 'gcloud'); }
/// ```
pub(crate) fn gcloud_configuration_folder(who: &WhoAsked) -> Option<PathBuf> {
    let configured: &str = who.environment_text(GCLOUD_CONFIG_ENV).unwrap_or_default();
    if !configured.is_empty() {
        // What: the configured folder as an owned path.
        // Why:  gcloud's files are read under it.
        //
        // In TS you'd write (pseudocode):
        // return configured;
        return Some(PathBuf::from(configured));
    }
    // What: the home folder, or nothing when HOME is unset.
    // Why:  the default configuration folder stands under it.
    let home: String = who.home()?.to_str()?.to_owned();
    // What: the default configuration folder as an owned path.
    // Why:  the caller joins configuration file names onto it.
    //
    // In TS you'd write (pseudocode):
    // return join(homedir(), '.config', 'gcloud');
    return Some(PathBuf::from(home).join(".config").join("gcloud"));
}

/// Read the active configuration name.
/// What:
///     `fn active_configuration_name(folder: &Path) -> Option<String>` reads the trimmed
///     `CLOUDSDK_ACTIVE_CONFIG_NAME` first,
///     else the trimmed `active_config` file,
///     else `default`,
///     and nothing when a file cannot be read.
///     Its sibling is the configuration file reader.
/// Why:
///     The active configuration names the file holding the values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function activeConfigurationName(folder: string): Promise<string> { ... }
/// ```
pub(crate) fn active_configuration_name(
    folder: &Path,
    who: &WhoAsked,
) -> Option<String> {
    let from_environment: String = who
        .environment_text(GCLOUD_ACTIVE_CONFIG_ENV)
        .unwrap_or_default()
        .trim()
        .to_owned();
    if !from_environment.is_empty() {
        return Some(from_environment);
    }
    let text: Option<String> = read_text_or_absent(folder.join("active_config").as_path())?;
    return match text {
        // The file's trimmed text names the configuration when non-empty.
        Some(content) => {
            let trimmed: String = content.trim().to_owned();
            if trimmed.is_empty() {
                Some(String::from("default"))
            } else {
                Some(trimmed)
            }
        }
        // Without the file the default configuration is active.
        None => Some(String::from("default")),
    };
}

/// Read one file as text,
/// telling an absent file apart from an unreadable one.
/// What:
///     `fn read_text_or_absent(path: &Path) -> Option<Option<String>>` answers nothing when the file
///     could not be read for another reason than absence,
///     and otherwise outer presence with the file's text when it exists.
///     Its sibling is today's `readTextOrAbsent`,
/// which throws on such a failure.
/// Why:
///     An unreadable configuration file makes today's program run gcloud,
/// so this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readTextOrAbsent(path: string): Promise<{ text?: string }> {
///   try { return { text: await readFile(path, 'utf8') }; }
///   catch (error) { if (error.code === 'ENOENT') return {}; throw error; }
/// }
/// ```
fn read_text_or_absent(path: &Path) -> Option<Option<String>> {
    match fs::read(path) {
        // `Ok(bytes)` is the file's bytes; invalid UTF-8 is replaced like Node's utf8 reader does.
        Ok(bytes) => {
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            return Some(Some(text));
        }
        // An absent file is answered as no text.
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Some(None);
            }
            return None;
        }
    }
}

/// Read `[core]` and `[auth]` values out of one gcloud configuration file's text.
/// What:
///     `fn core_properties_of(text: &str) -> GcloudCoreConfiguration` walks the sections,
///     keeps the last `project` and `account` under `[core]`,
///     and names the first non-empty changing key under `[auth]`.
///     Its sibling is the reading of the file that holds this text.
/// Why:
///     gcloud's configuration files are where today's program reads its project and account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function corePropertiesOf(text: string): GcloudCoreProperties { ... }
/// ```
fn core_properties_of(text: &str) -> GcloudCoreConfiguration {
    // What: whether the current section is `[core]`.
    // Why:  project and account are read only there.
    let mut in_core: bool = false;
    // What: the name of the current section.
    // Why:  the `[auth]` section's changing keys are named by it.
    let mut section: String = String::new();
    // What: the values read so far.
    // Why:  each matching line updates them.
    let mut values: GcloudCoreConfiguration = GcloudCoreConfiguration {
        account: String::new(),
        auth_setting: String::new(),
        project: String::new(),
    };
    for raw_line in text.split('\n') {
        let line: &str = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            // What: the section name between the brackets, empty for a one-character line.
            // Why:  only `[core]` and `[auth]` hold the values read here.
            let open_section: &str = line.strip_prefix('[').unwrap_or("");
            let name: &str = open_section.strip_suffix(']').unwrap_or("");
            section = name.to_owned();
            in_core = name == "core";
            continue;
        }
        if !in_core && section != "auth" {
            continue;
        }
        // What: where the property's name ends and its value begins.
        // Why:  a line without an equals sign or starting with it names no property.
        let Some(equals) = line.find('=') else {
            continue;
        };
        if equals == 0 {
            continue;
        }
        let key: &str = line[..equals].trim();
        let value: &str = line[equals + 1..].trim();
        if in_core && key == "project" {
            values.project = value.to_owned();
        }
        if in_core && key == "account" {
            values.account = value.to_owned();
        }
        if section == "auth"
            && AUTH_SETTINGS.contains(&key)
            && !value.is_empty()
            && values.auth_setting.is_empty()
        {
            values.auth_setting = format!("auth/{key}");
        }
    }
    return values;
}
