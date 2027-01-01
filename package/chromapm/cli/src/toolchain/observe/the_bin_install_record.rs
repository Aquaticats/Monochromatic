//! What:
//! The versions `bin`'s own configuration file records for the programs it installed.
//! Why:
//! `bin list` reads this same record and prints it,
//! so a run that reads the record gets the version without starting the program.
//! A file that is missing or holds no `bins` object answers `None` and the caller keeps to `bin list`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-bin-install-record.ts
//! export function versionsInBinConfig(text: string): Map<string, string> | undefined
//! ```

/// Imports the sorted map the versions are held in.
use std::collections::BTreeMap;

/// Imports the JSON value type the configuration is read through.
use serde_json::Value;

/// The final path segment,
/// accepting `/` and `\` as separators.
fn base_name(path: &str) -> String {
    return path.rsplit(['/', '\\']).next().unwrap_or(path).to_string();
}

/// The version text without a leading `v`,
/// so `v1.2.3` gives `1.2.3` and a bare `v` stays.
fn without_version_prefix(word: &str) -> String {
    if word.len() > 1 && word.starts_with('v') {
        return word[1..].to_string();
    }
    return word.to_string();
}

/// What:
/// The program name to version map `bin.config.json` holds,
/// or `None` when the text is not a configuration with a `bins` object.
/// Why:
/// The versions are the ones `bin list` prints from this file,
/// so reading them answers the observer without a program start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function versionsInBinConfig(text: string): Map<string, string> | undefined {
///   let value; try { value = JSON.parse(text) } catch { return undefined }
///   const bins = value?.bins; if (typeof bins !== 'object' || bins === null) return undefined
///   const versions = new Map()
///   for (const [key, entry] of Object.entries(bins)) {
///     const version = entry?.version; if (typeof version !== 'string' || !version) continue
///     versions.set(basename(entry?.path ?? key), withoutVersionPrefix(version))
///   }
///   return versions
/// }
/// ```
pub(super) fn versions_in_bin_config(text: &str) -> Option<BTreeMap<String, String>> {
    let value: Value = serde_json::from_str(text).ok()?;
    let bins: &serde_json::Map<String, Value> = value.get("bins")?.as_object()?;
    let mut versions: BTreeMap<String, String> = BTreeMap::new();
    for (key, entry) in bins {
        let version: &str = match entry.get("version").and_then(Value::as_str) {
            Some(found) if !found.is_empty() => found,
            _ => continue,
        };
        let path: &str = entry
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or(key.as_str());
        versions.insert(base_name(path), without_version_prefix(version));
    }
    return Some(versions);
}
