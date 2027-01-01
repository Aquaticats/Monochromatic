//! What:
//!     Finds the folders,
//!     project id and zones the Google Cloud sizes listing reads from.
//! Why:
//!     The kept machine-types file is named by the project digest and its zone answers are looked up by name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{config,zones}.ts and gcloud-configuration.ts
//! ```

/// Import the environment reader for the variables today's program reads.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     Project,
///zones and folders come from the same variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the filesystem call that reads gcloud's configuration files.
/// What:
///     `std::fs::read` reads a file's whole bytes.
///     Its sibling `read_to_string` refuses bytes outside UTF-8,
///which Node's `readFile(..., 'utf8')` never does.
/// Why:
///     The configured project is read from gcloud's own configuration folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The kept folders sit under the account's cache folder and gcloud's configuration folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the wall clock.
/// What:
///     `SystemTime` is the system clock's moment and `UNIX_EPOCH` its zero point.
///     Its sibling `Instant` measures spans and cannot say the date.
/// Why:
///     Both kept files are judged young against the current moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now().
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the fixed variable names and folder names this module reads.
/// What:
///     These constants name the environment variables and folders the listing uses.
///     Their sibling is the config module's string literals,
///which today's program writes where it reads them.
/// Why:
///     One declaration keeps every reader of a variable using the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GCLOUD_CONFIG_ENV } from './config.ts';
/// ```
use crate::gcloud_sizes_settings::{
    GCLOUD_ACTIVE_CONFIG_ENV,
    GCLOUD_CONFIG_ENV,
    GCLOUD_CORE_PROJECT_ENV,
    GCLOUD_PROJECT_ENV,
    GCLOUD_ZONES_ENV,
    PRICE_LISTS_DIR_ENV,
    PRICE_LISTS_DIR_NAME,
};

//region Folders, project and zones

/// Read the current wall clock as milliseconds since 1970.
/// What:
///     `fn system_clock_ms() -> i64` subtracts `UNIX_EPOCH` from `SystemTime::now()`,
///     answering negative milliseconds for a moment before it.
///     Its sibling is the test clock the spot-machine log reads.
/// Why:
///     Both kept files' ages are judged against the real current moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemClockMs(): number { return Date.now(); }
/// ```
pub(crate) fn system_clock_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        // `Ok(span)` is the time since 1970; its whole milliseconds become the count.
        Ok(span) => return i64::try_from(span.as_millis()).unwrap_or(i64::MAX),
        // Before 1970 the span is how far before, answered as a negative count.
        Err(error) => {
            return -i64::try_from(error.duration().as_millis()).unwrap_or(i64::MAX);
        }
    }
}

/// Read the account's mvm cache folder.
/// What:
///     `fn cache_dir() -> Option<PathBuf>` answers `$XDG_CACHE_HOME/mvm` when that variable holds an absolute path,
///     else `$HOME/.cache/mvm`,
///     and nothing when HOME is unset.
///     Its sibling `price_lists_dir` joins the dated copies onto it.
/// Why:
///     Both kept folders live under it and the kept line prints its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheDir() {
///   const home = homedir();
///   const xdg = process.env.XDG_CACHE_HOME ?? '';
///   return join(isAbsolute(xdg) ? xdg : join(home, '.cache'), 'mvm');
/// }
/// ```
pub(crate) fn cache_dir() -> Option<PathBuf> {
    let home_text: String = env::var("HOME").ok()?;
    // What: the XDG cache folder when it is an absolute path.
    // Why:  the XDG rules ignore a relative value and fall back to the home folder.
    //
    // In TS you'd write (pseudocode):
    // const xdg = process.env.XDG_CACHE_HOME ?? '';
    let xdg_cache: String = env::var("XDG_CACHE_HOME").unwrap_or_default();
    let base: PathBuf = if xdg_cache.starts_with('/') {
        PathBuf::from(xdg_cache)
    } else {
        PathBuf::from(home_text).join(".cache")
    };
    return Some(base.join("mvm"));
}

/// Read the folder holding dated price copies.
/// What:
///     `fn price_lists_dir(cache: &Path) -> PathBuf` answers `MVM_PRICE_LISTS_DIR` when it names
///     a non-empty trimmed folder,
///     else `price-lists` under the cache folder.
///     Its sibling `cache_dir` holds the cache folder it falls back to.
/// Why:
///     Today's program moves the dated copies with that variable for tests and throwaway homes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function priceListsDir() {
///   const override = (process.env.MVM_PRICE_LISTS_DIR ?? '').trim();
///   return override !== '' ? override : join(CACHE_DIR, 'price-lists');
/// }
/// ```
pub(crate) fn price_lists_dir(cache: &Path) -> PathBuf {
    let override_text: String = env::var(PRICE_LISTS_DIR_ENV).unwrap_or_default();
    let trimmed: &str = override_text.trim();
    if !trimmed.is_empty() {
        return PathBuf::from(trimmed);
    }
    return cache.join(PRICE_LISTS_DIR_NAME);
}

/// Read the project id from the environment or gcloud's configuration files.
/// What:
///     `fn project_id() -> Option<String>` reads `MVM_GCLOUD_PROJECT` first,
///     else gcloud's active configuration file under `CLOUDSDK_CONFIG` or `~/.config/gcloud`,
///     with `CLOUDSDK_CORE_PROJECT` winning over the file,
///     and answers it only when it has a project id's shape.
///     Its sibling is today's `resolveGcloudProject`,
///which may also run gcloud.
/// Why:
///     The kept machine-types file is named by the digest of this id;
/// a call needing gcloud to learn it is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function projectId(): string | undefined { ... }
/// ```
pub(crate) fn project_id() -> Option<String> {
    let override_text: String = env::var(GCLOUD_PROJECT_ENV).unwrap_or_default();
    let trimmed_override: &str = override_text.trim();
    if !trimmed_override.is_empty() {
        // What: the project id the variable names, only when it has a project id's shape.
        // Why:  today's program refuses a malformed id, which a hand-over lets it do.
        //
        // In TS you'd write (pseudocode):
        // return looksLikeGcloudProjectId(override) ? override : undefined;
        if looks_like_project_id(trimmed_override) {
            return Some(trimmed_override.to_owned());
        }
        return None;
    }
    let config_dir: String = env::var("CLOUDSDK_CONFIG").unwrap_or_default();
    let folder: PathBuf = if config_dir.is_empty() {
        PathBuf::from(env::var("HOME").ok()?)
            .join(".config")
            .join("gcloud")
    } else {
        PathBuf::from(config_dir)
    };
    let active_from_env: String = env::var(GCLOUD_ACTIVE_CONFIG_ENV).unwrap_or_default();
    let active_trimmed: String = active_from_env.trim().to_owned();
    let name: String = if !active_trimmed.is_empty() {
        active_trimmed
    } else {
        // What: the text of the configuration folder's `active_config` file.
        // Why:  its trimmed text names the active configuration, or `default` when absent or empty.
        //
        // In TS you'd write (pseudocode):
        // const text = await readTextOrAbsent(join(folder, 'active_config'));
        let text: Option<String> = read_text_or_absent(folder.join("active_config").as_path())?;
        match text {
            // The file's trimmed text names the configuration when non-empty.
            Some(content) => {
                let trimmed: String = content.trim().to_owned();
                if trimmed.is_empty() {
                    String::from("default")
                } else {
                    trimmed
                }
            }
            // Without the file the default configuration is active.
            None => String::from("default"),
        }
    };
    // What: the project id the configuration files hold, empty when none.
    // Why:  a configured project lets the listing answer without running gcloud.
    //
    // In TS you'd write (pseudocode):
    // let configured = '';
    let mut file_project: String = String::new();
    if name != "NONE" {
        let config_path: PathBuf = folder.join("configurations").join(format!("config_{name}"));
        match read_text_or_absent(config_path.as_path())? {
            // The named configuration file holds the project when it sets one.
            Some(content) => {
                file_project = core_project_of(content.as_str());
            }
            // Without it today's program reads the legacy properties file.
            None => {
                let legacy_path: PathBuf = folder.join("properties");
                if let Some(legacy) = read_text_or_absent(legacy_path.as_path())? {
                    file_project = core_project_of(legacy.as_str());
                }
            }
        }
    }
    let core_project_env: String = env::var(GCLOUD_CORE_PROJECT_ENV).unwrap_or_default();
    let core_trimmed: String = core_project_env.trim().to_owned();
    let project: String = if core_trimmed.is_empty() {
        file_project
    } else {
        core_trimmed
    };
    if looks_like_project_id(project.as_str()) {
        return Some(project);
    }
    return None;
}

/// Read one file as text,
/// telling an absent file apart from an unreadable one.
/// What:
///     `fn read_text_or_absent(path: &Path) -> Option<Option<String>>` answers nothing when the file
///     could not be read for another reason than absence,
///     and otherwise outer presence with the file's text when it exists.
///     Its sibling is today's `readTextOrAbsent`,
///which throws on such a failure.
/// Why:
///     An unreadable configuration file makes today's program run gcloud for the project,
/// so this program hands the call over.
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

/// Read the `[core]` project value out of one gcloud configuration file's text.
/// What:
///     `fn core_project_of(text: &str) -> String` walks the file's sections and answers the last
///     `project` value under `[core]`,
///     or empty text when it sets none.
///     Its sibling is the reading of the file that holds this text.
/// Why:
///     gcloud's configuration files are the place today's program reads a configured project from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coreProjectOf(text: string): string {
///   let inCore = false; let project = '';
///   for (const rawLine of text.split('\n')) { ... }
///   return project;
/// }
/// ```
fn core_project_of(text: &str) -> String {
    let mut in_core: bool = false;
    let mut project: String = String::new();
    for raw_line in text.split('\n') {
        let line: &str = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            // What: the section name between the brackets, empty for a one-character line.
            // Why:  only the `[core]` section holds the project setting.
            //
            // In TS you'd write (pseudocode):
            // const section = line.slice(1, -1); inCore = section === 'core';
            let section: &str = line
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .unwrap_or("");
            in_core = section == "core";
            continue;
        }
        if !in_core {
            continue;
        }
        // What: where the property's name ends and its value begins.
        // Why:  a line without an equals sign or starting with it names no property.
        //
        // In TS you'd write (pseudocode):
        // const equals = line.indexOf('='); if (equals <= 0) continue;
        let Some(equals) = line.find('=') else {
            continue;
        };
        if equals == 0 {
            continue;
        }
        let key: &str = line[..equals].trim();
        let value: &str = line[equals + 1..].trim();
        if key == "project" {
            project = value.to_owned();
        }
    }
    return project;
}

/// Whether a text has the shape of a Google Cloud project id.
/// What:
///     `fn looks_like_project_id(value: &str) -> bool` requires six to thirty lowercase letters,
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
fn looks_like_project_id(value: &str) -> bool {
    let length: usize = value.len();
    if !(6..=30).contains(&length) {
        return false;
    }
    for character in value.chars() {
        let allowed: bool = (character >= 'a' && character <= 'z')
            || (character >= '0' && character <= '9')
            || character == '-';
        if !allowed {
            return false;
        }
    }
    let Some(first) = value.chars().next() else {
        return false;
    };
    if first < 'a' || first > 'z' {
        return false;
    }
    return !value.ends_with('-');
}

/// Read the zone entries a caller named through `--location` or `MVM_GCLOUD_ZONES`,
/// and answer the ordered unique zones,
/// or nothing when today's program would ask gcloud for the zone listing.
/// What:
///     `fn selected_zones(location: Option<&str>) -> Option<Vec<String>>` parses the location text first
///     and the variable when it names nothing,
///     refuses an empty list and any entry that is not a zone name,
///     and deduplicates the rest in the order first seen.
///     Its sibling is today's `resolveGcloudZones`,
///which expands region entries with a zone listing.
/// Why:
///     A region entry or an empty list needs `gcloud compute zones list`,
/// which is a provider request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveGcloudZones({ location }) { ... }
/// ```
pub(crate) fn selected_zones(location: Option<&str>) -> Option<Vec<String>> {
    let mut entries: Vec<String> = Vec::new();
    if let Some(location_text) = location {
        entries = parse_zone_list(location_text);
    }
    if entries.is_empty() {
        let env_zones: String = env::var(GCLOUD_ZONES_ENV).unwrap_or_default();
        entries = parse_zone_list(env_zones.as_str());
    }
    if entries.is_empty() {
        return None;
    }
    // What: `Vec::new()` starts the ordered unique zone names.
    // Why:  a repeated entry appears once, where it was first named.
    //
    // In TS you'd write (pseudocode):
    // const zones = [];
    let mut zones: Vec<String> = Vec::new();
    for entry in entries {
        // What: the entry's last character, which tells a zone from a region.
        // Why:  only a zone name can be kept without the zone listing.
        //
        // In TS you'd write (pseudocode):
        // const last = entry.slice(-1);
        let last: Option<char> = entry.chars().last();
        let is_zone: bool = match last {
            // An entry ending in a lowercase letter is a zone name.
            Some(character) => character >= 'a' && character <= 'z',
            // An empty entry names no zone.
            None => false,
        };
        if !is_zone {
            return None;
        }
        if !zones.contains(&entry) {
            zones.push(entry);
        }
    }
    return Some(zones);
}

/// Split one zone-list text into its non-empty entries.
/// What:
///     `fn parse_zone_list(raw: &str) -> Vec<String>` splits on commas and ASCII whitespace,
///     keeping every run of other characters as one entry in order.
///     Its sibling is the selection that filters the entries for zone names.
/// Why:
///     Today's `MVM_GCLOUD_ZONES` and `--location` text are comma- or whitespace-separated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGcloudZoneList(raw: string): string[] { ... }
/// ```
fn parse_zone_list(raw: &str) -> Vec<String> {
    if raw.trim().is_empty() {
        return Vec::new();
    }
    // What: `Vec::new()` starts the entries collected so far.
    // Why:  each run of non-separating characters becomes one entry.
    //
    // In TS you'd write (pseudocode):
    // const entries = [];
    let mut entries: Vec<String> = Vec::new();
    // What: the entry being collected, empty while standing on a separator.
    // Why:  a run closes at the next separator or at the end of the text.
    //
    // In TS you'd write (pseudocode):
    // let entry = '';
    let mut entry: String = String::new();
    for character in raw.chars() {
        let is_separator: bool = character == ','
            || character == ' '
            || character == '\t'
            || character == '\n'
            || character == '\r';
        if is_separator {
            if !entry.is_empty() {
                entries.push(std::mem::take(&mut entry));
            }
            continue;
        }
        entry.push(character);
    }
    if !entry.is_empty() {
        entries.push(entry);
    }
    return entries;
}

//endregion Folders, project and zones
