//! What:
//!  The locked tool releases a rented machine installs,
//!  read from `chromapm.lock.json`.
//! Why:
//!  No version is typed in a script:
//!  rust,
//!  cargo-nextest,
//!  pnpm,
//!  Node,
//!  the repository linter and Pants all come from the lock's own rows.
//!  Captured from `package/git-policy/cli/bin/native-rented-machine-pins.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await rentedMachinePins({ lockPath })
//! ```

/// What:
/// imports LOCK_FILE_NAME,
/// repository_root.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_base_image_constants::{
    LOCK_FILE_NAME,
    repository_root,
};
/// What:
/// imports crate::fuzz_options_paths::path_text.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports DownloadedRelease,
/// RentedMachinePins.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::remote_prepare_release_types::{
    DownloadedRelease,
    RentedMachinePins,
};
/// What:
/// imports git_policy_rented_try::rented_commit_error::RentedMachineError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::rented_commit_error::RentedMachineError;
/// What:
/// imports serde_json::Value.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use serde_json::Value;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::path::PathBuf.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::PathBuf;

/// What:
///  `NEXTEST_ROW`,
///  `PNPM_ROW`,
///  `NODE_ROW`,
///  `LINT_ROW` and `PANTS_ROW` are the lock rows the pins read.
/// Why:
///  Each release is named by the lock's own table key rather than a version in this package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_ROW = 'cargo:cargo-nextest'; const PNPM_ROW = 'pnpm'; const NODE_ROW = 'node'; const LINT_ROW = 'cargo:monochromatic-lint'; const PANTS_ROW = 'pants';
/// ```
/// What:
/// `NEXTEST_ROW` is the lock row of cargo-nextest.
/// Why:
/// the preparation reads its pinned release from that row.
const NEXTEST_ROW: &str = "cargo:cargo-nextest";
/// What:
/// `PNPM_ROW` is the lock row of pnpm.
/// Why:
/// both preparation scripts install its release and archive.
const PNPM_ROW: &str = "pnpm";
/// What:
/// `NODE_ROW` is the lock row of Node.
/// Why:
/// the gate preparation installs the locked Node runtime.
const NODE_ROW: &str = "node";
/// What:
/// `LINT_ROW` is the lock row of the repository linter.
/// Why:
/// the gate preparation installs the published linter release.
const LINT_ROW: &str = "cargo:monochromatic-lint";
/// What:
/// `PANTS_ROW` is the lock row of Pants.
/// Why:
/// both preparation scripts install the locked Pants executable.
const PANTS_ROW: &str = "pants";
/// What:
/// `PWSH_ROW` is the lock row of PowerShell 7.
/// Why:
/// the preparation installs the locked PowerShell 7 archive the shell controls ask for.
const PWSH_ROW: &str = "pwsh";

/// What:
///  `PNPM_PLATFORM` is the lock artifact row a c3-16-flex machine installs.
/// Why:
///  Every archive row is read under this platform name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PNPM_PLATFORM = 'linux-x64';
/// ```
const PNPM_PLATFORM: &str = "linux-x64";

/// What:
///  `toolchain_lock_path` returns the repository root's `chromapm.lock.json` path.
/// Why:
///  The preparation reads the lock that sits above this package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_LOCK_PATH = resolve(import.meta.dirname, '..', '..', '..', '..', 'chromapm.lock.json');
/// ```
pub fn toolchain_lock_path() -> PathBuf {
    return repository_root().join(LOCK_FILE_NAME);
}

/// What:
///  `field_of` reads one member of a parsed JSON object.
/// Why:
///  A non-object value has no members and the walk returns none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldOf({ value, key }) { return typeof value === 'object' && value !== null ? value[key] : undefined; }
/// ```
fn field_of<'value>(
    value: &'value Value,
    key: &str,
) -> Option<&'value Value> {
    match value {
        Value::Object(members) => return members.get(key),
        _other => return None,
    }
}

/// What:
///  `walk_lock` follows field names from the root value.
/// Why:
///  Release and text rows are addressed by dot-separated lock paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(lock, names) { return names.reduce((value, name) => fieldOf({ value, key: name }), lock); }
/// ```
fn walk_lock<'value>(
    lock: &'value Value,
    names: &[&str],
) -> Option<&'value Value> {
    let mut current: &Value = lock;
    for name in names {
        let next: &Value = field_of(current, name)?;
        current = next;
    }
    return Some(current);
}

/// What:
///  `release_of` reads the non-empty version string under one row.
/// Why:
///  A row with no release is refused with a sentence naming the lock and row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function releaseOf({ lock, lockPath, row }) { const found = walk([...row.split('.'), 'version']); if (typeof found !== 'string' || found.length === 0) throw new RentedMachineError(...); return found; }
/// ```
fn release_of(
    lock: &Value,
    lock_path: &str,
    row: &str,
) -> Result<String, RentedMachineError> {
    let mut names: Vec<&str> = row.split('.').collect();
    names.push("version");
    let found: Option<&Value> = walk_lock(lock, names.as_slice());
    if let Some(Value::String(text)) = found
        && !text.is_empty()
    {
        return Ok(text.clone());
    }
    return Err(RentedMachineError::new(format!(
        "{lock_path} names no release for {row}, and a rented machine installs only what this repository pins"
    )));
}

/// What:
///  `text_of` reads one non-empty text field of a lock row.
/// Why:
///  An absent url or digest is refused with a sentence naming the field and row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf({ lock, lockPath, row, field }) { const found = walk([...row.split('.'), field]); if (typeof found !== 'string' || found.length === 0) throw new RentedMachineError(...); return found; }
/// ```
fn text_of(
    lock: &Value,
    lock_path: &str,
    row: &str,
    field: &str,
) -> Result<String, RentedMachineError> {
    let mut names: Vec<&str> = row.split('.').collect();
    names.push(field);
    let found: Option<&Value> = walk_lock(lock, names.as_slice());
    if let Some(Value::String(text)) = found
        && !text.is_empty()
    {
        return Ok(text.clone());
    }
    return Err(RentedMachineError::new(format!(
        "{lock_path} names no {field} for {row}, and a rented machine installs only what this repository pins"
    )));
}

/// What:
///  `lock_of` parses lock text and turns a parse failure into the TypeScript refusal.
/// Why:
///  A lock that is not JSON cannot name any release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockOf({ text, lockPath }) { try { return JSON.parse(text); } catch (error) { throw new RentedMachineError(`${lockPath} is not JSON (${caughtValueText(error)}), so the releases a rented machine installs cannot be read`, { cause: error }); } }
/// ```
fn lock_of(
    text: &str,
    lock_path: &str,
) -> Result<Value, RentedMachineError> {
    match serde_json::from_str::<Value>(text) {
        Ok(value) => return Ok(value),
        Err(error) => {
            return Err(RentedMachineError::new(format!(
                "{lock_path} is not JSON ({error}), so the releases a rented machine installs cannot be read"
            )));
        }
    }
}

/// What:
///  `archive_of` reads one release's archive row under `linux-x64`.
/// Why:
///  pnpm,
///  Node,
///  the linter and Pants share the same three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function archiveOf(lock, lockPath, row) { return { release: releaseOf(...), tarballUrl: textOf(...artifacts.linux-x64, 'url'), tarballSha256: textOf(...artifacts.linux-x64, 'sha256') }; }
/// ```
fn archive_of(
    lock: &Value,
    lock_path: &str,
    row: &str,
) -> Result<DownloadedRelease, RentedMachineError> {
    let release_row: String = format!("tools.{row}");
    let artifact_row: String = format!("tools.{row}.artifacts.{PNPM_PLATFORM}");
    return Ok(DownloadedRelease {
        release: release_of(lock, lock_path, release_row.as_str())?,
        tarball_url: text_of(lock, lock_path, artifact_row.as_str(), "url")?,
        tarball_sha256: text_of(lock, lock_path, artifact_row.as_str(), "sha256")?,
    });
}

/// What:
///  `rented_machine_pins` reads every locked release the rented scripts install.
/// Why:
///  Both preparation scripts take this record instead of typed versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rentedMachinePins({ lockPath = TOOLCHAIN_LOCK_PATH } = {}): Promise<RentedMachinePins>
/// ```
pub fn rented_machine_pins(lock_path: &Path) -> Result<RentedMachinePins, RentedMachineError> {
    let path_text: String = path_text(lock_path);
    let text: String = match std::fs::read_to_string(lock_path) {
        Ok(value) => value,
        Err(error) => return Err(RentedMachineError::new(error.to_string())),
    };
    let lock: Value = lock_of(text.as_str(), path_text.as_str())?;
    let nextest_row: String = format!("tools.{NEXTEST_ROW}");
    let rust: String = release_of(&lock, path_text.as_str(), "tools.rust")?;
    let nextest: String = release_of(&lock, path_text.as_str(), nextest_row.as_str())?;
    let pnpm: DownloadedRelease = archive_of(&lock, path_text.as_str(), PNPM_ROW)?;
    let node: DownloadedRelease = archive_of(&lock, path_text.as_str(), NODE_ROW)?;
    let lint: DownloadedRelease = archive_of(&lock, path_text.as_str(), LINT_ROW)?;
    let pants: DownloadedRelease = archive_of(&lock, path_text.as_str(), PANTS_ROW)?;
    let pwsh: DownloadedRelease = archive_of(&lock, path_text.as_str(), PWSH_ROW)?;
    return Ok(RentedMachinePins {
        rust,
        nextest,
        pnpm,
        node,
        lint,
        pants,
        pwsh,
    });
}

/// What:
///  `repository_rented_machine_pins` reads this repository's own `chromapm.lock.json`.
/// Why:
///  Production callers need no explicit path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rentedMachinePins();
/// ```
pub fn repository_rented_machine_pins() -> Result<RentedMachinePins, RentedMachineError> {
    return rented_machine_pins(toolchain_lock_path().as_path());
}
