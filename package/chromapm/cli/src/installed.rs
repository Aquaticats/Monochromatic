//! The registry cache only needs the version of each crate.
//! Use Cargo's installation record reader so the cache and ownership checks agree about the file.

/// Decode the v1 table with the same TOML parser used for binary ownership.
use crate::toolchain::cargo_record::read_recorded_installs;
/// The last entry for a crate wins,
/// as in the previous cache reader.
use std::collections::BTreeMap;
/// The caller supplies the Cargo home.
use std::path::Path;

/// A missing or damaged record gives the cache no preferred version.
/// Cache cleanup can retain the newest archive in that case.
/// Removing installed programs
/// instead uses the fallible reader directly and keeps the program on any read error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return new Map(readInstalls(home).map(item => [item.crateName, item.version]));
/// ```
pub fn installed_versions(cargo_home: &Path) -> BTreeMap<String, String> {
    return read_recorded_installs(cargo_home)
        .unwrap_or_default()
        .into_iter()
        .map(|item| return (item.crate_name, item.version))
        .collect();
}
