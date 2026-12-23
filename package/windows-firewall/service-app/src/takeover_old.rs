//! What:
//!     Reading the older wfwc's watch list and its rule descriptions as plain values.
//! Why:
//!     Taking over must understand the exact version 1 file and metadata format the older version wrote,
//!     without calling any code from the older crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parseOldWatches(text: string): OldWatchConfig
//! export function parseOldMeta(description: string): OldMeta | null
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn the older JSON shapes into values and back.
/// Why:
///     `watches.json` and each rule description are JSON written by the older version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `OLD_WATCH_VERSION` is the only `watches.json` format version this takeover reads.
/// Why:
///     An unknown version must be refused rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_WATCH_VERSION = 1;
/// ```
pub const OLD_WATCH_VERSION: u32 = 1;
/// What:
///     `OLD_META_VERSION` is the only rule-description schema version the older version wrote.
/// Why:
///     A rule whose description has another version is not treated as an older managed rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_META_VERSION = 1;
/// ```
pub const OLD_META_VERSION: u32 = 1;
/// What:
///     `OLD_DEFAULT_EXTENSION` is the single extension the older folder rules used by default.
/// Why:
///     A folder with other extensions cannot become a new folder answer without guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_DEFAULT_EXTENSION = ".exe";
/// ```
pub const OLD_DEFAULT_EXTENSION: &str = ".exe";
/// What:
///     `ALL_PROFILES_MASK` is Windows' all-network sentinel the older version stored.
/// Why:
///     Only a folder that applied on every network can become one new folder answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_PROFILES_MASK = 0x7fffffff;
/// ```
pub const ALL_PROFILES_MASK: i64 = 0x7FFF_FFFF;

/// What:
///     `OldDirection` is the older watch's direction word,
///     incoming or outgoing.
/// Why:
///     Old folders stored a list of directions and the new folder answer only covers outgoing decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldDirection = 'in' | 'out';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OldDirection {
    /// Traffic arriving at this PC.
    In,
    /// Traffic leaving this PC.
    Out,
}

/// What:
///     `OldAction` is the older watch's allow or block choice.
/// Why:
///     The new folder or program answer keeps the same action as the older folder or program rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldAction = 'allow' | 'block';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OldAction {
    /// Let matching traffic through.
    Allow,
    /// Stop matching traffic.
    Block,
}

/// What:
///     `OldWatch` is one folder rule the older `watches.json` holds.
/// Why:
///     Its id,
///     root,
///     action and restrictions decide whether one new folder answer can replace it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldWatch = {
///   id: string; root: string; label?: string; directions: OldDirection[];
///   action: OldAction; profiles: number; enabled?: boolean; recursive?: boolean;
///   max_depth?: number; exclude?: string[]; ext?: string[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OldWatch {
    /// The twelve-hex-character id the older version gave this folder.
    pub id: String,
    /// The absolute folder path the older version watched.
    pub root: String,
    /// The optional human label the older version showed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The directions the older folder made Windows rules for.
    #[serde(default)]
    pub directions: Vec<OldDirection>,
    /// Whether the older folder allowed or blocked its programs.
    pub action: OldAction,
    /// The Windows profile bit mask the older folder applied to.
    #[serde(default = "all_profiles")]
    pub profiles: i64,
    /// Whether the older folder was switched on.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Whether the older folder included subfolders.
    #[serde(default = "default_true")]
    pub recursive: bool,
    /// The older folder's optional maximum depth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<u64>,
    /// The older folder's exclusion globs.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// The file extensions the older folder considered programs.
    #[serde(default = "default_ext")]
    pub ext: Vec<String>,
}

/// What:
///     `all_profiles` gives the older default of every network profile.
/// Why:
///     Older files may omit the field,
///     which meant all profiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allProfiles(): number { return 0x7fffffff; }
/// ```
fn all_profiles() -> i64 {
    return ALL_PROFILES_MASK;
}

/// What:
///     `default_true` supplies the older default for enabled and recursive.
/// Why:
///     Older files may omit either flag and the older program treated both as true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultTrue(): boolean { return true; }
/// ```
fn default_true() -> bool {
    return true;
}

/// What:
///     `default_ext` supplies the older default extension list.
/// Why:
///     Older files may omit `ext`,
///     which meant `.exe` only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultExt(): string[] { return ['.exe']; }
/// ```
fn default_ext() -> Vec<String> {
    return vec![OLD_DEFAULT_EXTENSION.to_string()];
}

/// What:
///     `OldWatchConfig` is the whole version 1 `watches.json` document.
/// Why:
///     Its version is checked before any folder is trusted or changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldWatchConfig = { version: number; watches: OldWatch[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OldWatchConfig {
    /// The format version found in the file.
    pub version: u32,
    /// The older folder rules in list order.
    #[serde(default)]
    pub watches: Vec<OldWatch>,
}

/// What:
///     `parse_old_watches` reads version 1 `watches.json` text and refuses other versions.
/// Why:
///     Taking over must not reinterpret a file from another format version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOldWatches(text: string): OldWatchConfig
/// ```
pub fn parse_old_watches(text: &str) -> Result<OldWatchConfig, String> {
    // `map_err` turns the JSON parser error into the plain message callers print.
    let config: OldWatchConfig = match serde_json::from_str(text) {
        Ok(config) => config,
        Err(error) => {
            return Err(format!("the older watch list is not valid JSON: {error}"));
        }
    };
    if config.version != OLD_WATCH_VERSION {
        return Err(format!(
            "the older watch list declares version {} but only version {OLD_WATCH_VERSION} is taken over",
            config.version
        ));
    }
    return Ok(config);
}

/// What:
///     `OldMeta` is the JSON document the older version stored in each rule's description.
/// Why:
///     Its kind and watch id tell whether a Windows rule belonged to a folder or to a single program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldMeta = { v: number; k: 'watch' | 'manual'; w?: string; p?: string; t?: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OldMeta {
    /// The description schema version.
    pub v: u32,
    /// Whether the rule came from a folder watch or a manual decision.
    pub k: String,
    /// The owning folder id for a watch rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<String>,
    /// The program path the older version recorded beside the rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p: Option<String>,
    /// The older creation time in Unix seconds.
    #[serde(default)]
    pub t: u64,
}

/// What:
///     `parse_old_meta` reads one rule description written by the older version.
/// Why:
///     An empty or foreign description marks a rule the takeover must leave untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOldMeta(description: string): OldMeta | null
/// ```
pub fn parse_old_meta(description: &str) -> Option<OldMeta> {
    // `trimmed` removes surrounding whitespace before the cheap first-character check.
    let trimmed: &str = description.trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    // `serde_json::from_str` parses the JSON object or returns `None` for prose and damage.
    let meta: OldMeta = serde_json::from_str(trimmed).ok()?;
    if meta.v != OLD_META_VERSION {
        return None;
    }
    if meta.k == "watch" {
        let owner: &Option<String> = &meta.w;
        if owner.as_deref().is_none_or(str::is_empty) {
            return None;
        }
        return Some(meta);
    }
    if meta.k == "manual" {
        return Some(meta);
    }
    return None;
}

/// What:
///     `parse_old_rule_id` takes the twelve lowercase hex digits out of an older rule's display name.
/// Why:
///     The older identity scheme put the id after the `wfwc` tag in the display name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOldRuleId(name: string): string | null
/// ```
pub fn parse_old_rule_id(name: &str) -> Option<String> {
    // `split(' ')` reads the tag and id words in order.
    let mut parts = name.split(' ');
    if parts.next()? != "wfwc" {
        return None;
    }
    // `id` is the second word; `?` returns `None` when the name has too few words.
    let id: &str = parts.next()?;
    if id.len() != 12 {
        return None;
    }
    let mut valid: bool = true;
    for byte in id.bytes() {
        if !byte.is_ascii_hexdigit() || byte.is_ascii_uppercase() {
            valid = false;
            break;
        }
    }
    if !valid {
        return None;
    }
    // `Some(id.to_string())` owns the id text for the classification record.
    return Some(id.to_string());
}

/// What:
///     `mod tests` declares the sidecar controls for parsing older files.
/// Why:
///     Parsing rules are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_old_tests.rs` beside `takeover_old.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_old_tests.rs"]
mod tests;
