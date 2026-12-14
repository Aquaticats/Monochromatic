//! What:
//! Cargo's own install record,
//! `<cargo home>/.crates.toml` (the `[v1]` file),
//! read as crate,
//! version and the binaries each install placed.
//! Why:
//! `cargo uninstall` decides from this file alone
//! (measured 2026-11-01 with cargo 1.101.0-nightly in disposable homes:
//! a crate named only in `.crates2.json` is "did not match any packages"),
//! and the old-copy cleanup needs to know which crate a binary in the shared cargo bin directory belongs to.
//! The registry cache uses this reader for versions too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cargo-record.ts
//! export type RecordedInstall = { crateName: string; version: string; bins: string[] };
//! export function parseRecordedInstalls(text: string): RecordedInstall[] | undefined
//! export function installNamingBin(installs: RecordedInstall[], bin: string): RecordedInstall | undefined
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// One install the record names:
/// the crate,
/// its version and the binaries it placed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordedInstall {
    /// The crate name.
    pub crate_name: String,
    /// The version cargo recorded.
    pub version: String,
    /// The binaries the install placed in the cargo bin directory.
    pub bins: Vec<String>,
}

/// Read just the install table.
/// TOML handles escaped names,
/// comments and multiline arrays.
/// Preserve Cargo's row order so a repeated binary name keeps its first owner.
/// A malformed row invalidates the record for deletion purposes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installs = Object.entries(parseToml(text).v1);
/// ```
pub fn parse_recorded_installs(text: &str) -> Option<Vec<RecordedInstall>> {
    let document = text.parse::<toml::Table>().ok()?;
    let mut installs = Vec::new();
    // Some stored installations have a root table without a v1 header. The same key
    // and binary validation applies, and an explicit v1 table always wins.
    let entries = match document.get("v1") {
        Some(table) => table.as_table()?,
        None => &document,
    };
    for (key, bins) in entries {
        let mut words = key.split_whitespace();
        installs.push(RecordedInstall {
            crate_name: words.next()?.to_owned(),
            version: words.next()?.to_owned(),
            bins: bins
                .as_array()?
                .iter()
                .map(|bin| return bin.as_str().map(str::to_owned))
                .collect::<Option<_>>()?,
        });
    }
    return Some(installs);
}

/// A missing record means no program is registered.
/// Treat a damaged or unreadable record
/// separately because a binary may belong to another crate.
pub fn read_recorded_installs(cargo_home: &Path) -> Result<Vec<RecordedInstall>, String> {
    let file = cargo_home.join(".crates.toml");
    return match fs::read_to_string(&file) {
        Ok(text) => parse_recorded_installs(&text).ok_or_else(|| {
            return "Cargo's .crates.toml has no valid v1 install table, so the copy stays"
                .to_owned();
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!(
            "could not read Cargo's .crates.toml ({error}), so the copy stays"
        )),
    };
}

/// The install that placed the binary `bin`,
/// or `None` when no install names it.
pub fn install_naming_bin<'a>(
    installs: &'a [RecordedInstall],
    bin: &str,
) -> Option<&'a RecordedInstall> {
    for install in installs {
        for name in &install.bins {
            if name == bin {
                return Some(install);
            }
        }
    }
    return None;
}
