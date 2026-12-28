//! What:
//!  The fields of one unit's Cargo fingerprint that identify the unit,
//!  and the fields that make an older result unusable when they differ.
//! Why:
//!  Cargo writes a fingerprint JSON beside each unit in the new build-dir layout.
//!  `profile` holds the profile and the compile mode,
//!  `compile_kind` holds the target kind,
//!  and `target`,
//!  `features`,
//!  `declared_features` and `path` identify the unit;
//!  `rustc`,
//!  `deps`,
//!  `config` and `rustflags` change when the same unit is rebuilt for a changed toolchain,
//!  dependency graph,
//!  configuration or flags.
//!  A fingerprint that is missing,
//!  unreadable or lacks a field returns no value,
//!  so the caller copies that folder rather than guess.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fp = readUnitFingerprint(folder);
//! if (fp && fp.identity === newest.identity && fp.differsFrom(newest)) leftOut.add(folder);
//! ```

/// Import `Read` for the bounded read of a fingerprint file.
use std::io::Read as _;
/// Import the borrowed and owned paths named here.
use std::path::{
    Path,
    PathBuf,
};

/// How many bytes of a fingerprint JSON are read.
const FINGERPRINT_BYTES: u64 = 64 * 1024;

/// The fields that identify a unit.
const IDENTITY_FIELDS: [&str; 6] = [
    "target",
    "profile",
    "features",
    "declared_features",
    "compile_kind",
    "path",
];

/// What:
///  One unit's fingerprint read from its JSON file.
/// Why:
///  The identity fields form the unit key;
///  the other four fields say whether an older folder of that unit is unusable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitFingerprint = { identity: string; rustc: number; deps: unknown; config: number; rustflags: unknown };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitFingerprint {
    /// The six identity fields as one canonical text.
    pub identity: String,
    /// Hash of the compiler version that built the unit.
    pub rustc: u64,
    /// Fingerprints of dependencies.
    pub deps: serde_json::Value,
    /// Hash of configuration settings that change compilation.
    pub config: u64,
    /// Flags passed through RUSTFLAGS or cargo rustc.
    pub rustflags: serde_json::Value,
}

/// What:
///  The fingerprint JSON file in a unit folder's `fingerprint` directory.
/// Why:
///  Cargo writes one `.json` file for the unit's role;
///  any `.json` file is read when no exact role name matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsonFile = (fingerprint) => readdirSync(fingerprint).filter((n) => n.endsWith('.json')).sort()[0];
/// ```
fn fingerprint_file(
    fingerprint_directory: &Path,
    role: &str,
) -> Option<PathBuf> {
    let named: PathBuf = fingerprint_directory.join(format!("{role}.json"));
    if !role.contains('+') && named.is_file() {
        return Some(named);
    }
    let listing = std::fs::read_dir(fingerprint_directory).ok()?;
    let mut names: Vec<PathBuf> = listing
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path| return path.extension().and_then(std::ffi::OsStr::to_str) == Some("json"))
        .collect();
    names.sort();
    return names.into_iter().next();
}

/// What:
///  The unsigned integer value of a required JSON field.
/// Why:
///  Cargo writes these fields as positive numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numberField = (value, name) => typeof value?.[name] === 'number' ? value[name] : undefined;
/// ```
fn number_field(
    value: &serde_json::Value,
    name: &str,
) -> Option<u64> {
    return value.get(name)?.as_u64();
}

/// What:
///  Read one unit's fingerprint beside its `fingerprint` directory.
/// Why:
///  A missing file,
///  unreadable file,
///  invalid JSON or missing or wrong-typed field returns nothing,
///  so the caller copies the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readUnitFingerprint(folder: string, role: string): UnitFingerprint | undefined;
/// ```
pub fn read_unit_fingerprint(
    hash_directory: &Path,
    role: &str,
) -> Option<UnitFingerprint> {
    let fingerprint_directory: PathBuf = hash_directory.join("fingerprint");
    let path: PathBuf = fingerprint_file(fingerprint_directory.as_path(), role)?;
    let file = std::fs::File::open(path.as_path()).ok()?;
    let mut text: String = String::new();
    file.take(FINGERPRINT_BYTES)
        .read_to_string(&mut text)
        .ok()?;
    let value: serde_json::Value = serde_json::from_str(text.as_str()).ok()?;
    let mut identities: Vec<String> = Vec::with_capacity(IDENTITY_FIELDS.len());
    for field in IDENTITY_FIELDS {
        let field_value: &serde_json::Value = value.get(field)?;
        if !field_value.is_string() && !field_value.is_number() {
            return None;
        }
        identities.push(format!("{field}={field_value}"));
    }
    let rustc: u64 = number_field(&value, "rustc")?;
    let config: u64 = number_field(&value, "config")?;
    let deps: serde_json::Value = value.get("deps")?.clone();
    let rustflags: serde_json::Value = value.get("rustflags")?.clone();
    if !deps.is_array() || !rustflags.is_array() {
        return None;
    }
    return Some(UnitFingerprint {
        identity: identities.join("\n"),
        rustc,
        deps,
        config,
        rustflags,
    });
}

/// What:
///  Whether an older result of the same unit can no longer be reused beside `newest`.
/// Why:
///  Only a changed compiler,
///  dependency graph,
///  configuration or flags makes it unusable;
///  a build of another compile mode,
///  feature set,
///  target kind or source path is another unit and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusableBesideNewest = (older, newest) => older.identity === newest.identity && (older.rustc !== newest.rustc || JSON.stringify(older.deps) !== JSON.stringify(newest.deps) || older.config !== newest.config || JSON.stringify(older.rustflags) !== JSON.stringify(newest.rustflags));
/// ```
pub fn unusable_beside_newest(
    older: &UnitFingerprint,
    newest: &UnitFingerprint,
) -> bool {
    if older.identity != newest.identity {
        return false;
    }
    return older.rustc != newest.rustc
        || older.deps != newest.deps
        || older.config != newest.config
        || older.rustflags != newest.rustflags;
}

/// The controls of reading one unit's fingerprint.
#[cfg(test)]
#[path = "package_repair_prewarm_job_unit_fingerprint_tests.rs"]
mod tests;
