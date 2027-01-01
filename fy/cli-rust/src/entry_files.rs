//! What:
//!     Names and manages the files of one generated call entry under the crate's target directory.
//! Why:
//!     Generated source,
//!     the copied lockfile and the entry lock live together,
//!     and a partial write must never be compiled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function entryPaths(target: CrateTarget): EntryPaths
//! ```

/// What:
///     `CrateTarget` carries the manifest path and target directory the entry hangs under.
/// Why:
///     The entry folder name comes from the manifest path and sits in the crate's target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `CliError` carries messages for failed directory,
///     lock and file writes.
/// Why:
///     Every failure names the file or operation that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `Sha256` hashes the canonical manifest path into the entry folder name.
///     Its sibling `Sha512` is longer and equally collision resistant but not needed.
/// Why:
///     Different crates sharing a target directory need different entry folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// What:
///     `fmt::Write` gives `write!` its formatting into a `String`.
/// Why:
///     Each digest byte becomes two lowercase hexadecimal characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `buffer.toString('hex')`.
/// ```
use std::fmt::Write as _;
/// What:
///     `File`,
///     `OpenOptions`,
///     `fs` and `io` read,
///     write,
///     rename and lock entry files.
/// Why:
///     The entry is stored as ordinary files and locked with an open descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, openSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
    OpenOptions,
};
/// What:
///     `io` is the standard input/output module,
///     holding the `ErrorKind` values and the `Write` trait used here.
///     Its sibling shape calls free functions such as `std::io::copy`.
/// Why:
///     `io::ErrorKind::NotFound` tells a missing entry file apart from an unreadable one,
///     and `Write` provides `write_all` and `flush`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io::{
    self,
    Write,
};
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
/// Why:
///     Entry paths are built by joining names under the target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `SCRIPT_NAME_PREFIX` starts the generated script's unique file and package name.
/// Why:
///     Cargo script derives the root package and binary name from the file stem,
///     and the entry hash in the stem keeps workspace members on different binaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRIPT_NAME_PREFIX = 'rust_cli_fy_call_';
/// ```
pub(crate) const SCRIPT_NAME_PREFIX: &str = "rust_cli_fy_call_";

/// What:
///     The paths of one call entry.
/// Why:
///     One value carries every file path the build steps touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryPaths = {
///   entryDirectory: string;
///   scriptPackageName: string;
///   scriptPath: string;
///   lockPath: string;
///   snapshotPath: string;
///   guardPath: string;
///   tokioDecisionPath: string;
/// };
/// ```
pub(crate) struct EntryPaths {
    /// Folder holding this crate's generated call.
    pub(crate) entry_directory: PathBuf,
    /// Root package and binary name Cargo derives from the script stem.
    pub(crate) script_package_name: String,
    /// Generated Cargo script.
    pub(crate) script_path: PathBuf,
    /// Copied and resolved Cargo.lock for the script.
    pub(crate) lock_path: PathBuf,
    /// Snapshot of the called crate's lockfile from the last verification.
    pub(crate) snapshot_path: PathBuf,
    /// Advisory lock file guarding writes and builds of this entry.
    pub(crate) guard_path: PathBuf,
    /// Cached Tokio runtime decision keyed by the lock,
    /// manifests and host target.
    pub(crate) tokio_decision_path: PathBuf,
}

/// What:
///     `entry_paths` builds the entry paths under the called crate's target directory.
/// Why:
///     `cargo clean` in the called crate removes the entry along with its build output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryPaths(target: CrateTarget): EntryPaths {
///   const hash = sha256(target.manifestPath);
///   const scriptName = `rust_cli_fy_call_${hash}`;
///   const entry = join(target.targetDirectory, 'rust-cli-fy', hash);
///   return { entryDirectory: entry, scriptPackageName: scriptName, scriptPath: join(entry, `${scriptName}.rs`), ... };
/// }
/// ```
pub(crate) fn entry_paths(target: &CrateTarget) -> EntryPaths {
    // The manifest path identifies the crate even when a workspace shares one target directory.
    let digest: String = sha256_hex(target.manifest_path.as_os_str().as_encoded_bytes());
    let script_package_name: String = format!("{SCRIPT_NAME_PREFIX}{digest}");
    let entry_directory: PathBuf = target.target_directory.join("rust-cli-fy").join(&digest);
    return EntryPaths {
        script_path: entry_directory.join(format!("{script_package_name}.rs")),
        lock_path: entry_directory.join("Cargo.lock"),
        snapshot_path: entry_directory.join("source-Cargo.lock"),
        guard_path: entry_directory.join(".lock"),
        tokio_decision_path: entry_directory.join("tokio-decision.json"),
        entry_directory,
        script_package_name,
    };
}

/// What:
///     `sha256_hex` formats the SHA-256 digest of bytes as lowercase hexadecimal.
/// Why:
///     The digest becomes one directory name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sha256Hex(bytes: Uint8Array): string {
///   return createHash('sha256').update(bytes).digest('hex');
/// }
/// ```
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    // `Sha256::digest` hashes the bytes into a fixed digest value.
    let digest = Sha256::digest(bytes);
    // `String::with_capacity` reserves room for two characters per digest byte.
    let mut text: String = String::with_capacity(digest.len() * 2);
    for byte in digest {
        // `write!` appends the two lowercase hexadecimal digits of the byte.
        write!(text, "{byte:02x}").expect("writing hex to a String cannot fail");
    }
    return text;
}

/// What:
///     `create_entry_directory` creates the entry folder and its parents.
/// Why:
///     An entry folder may be the first file written under a crate's target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createEntryDirectory(paths: EntryPaths): void {
///   mkdirSync(paths.entryDirectory, { recursive: true });
/// }
/// ```
pub(crate) fn create_entry_directory(paths: &EntryPaths) -> Result<(), CliError> {
    if let Err(error) = fs::create_dir_all(&paths.entry_directory) {
        return Err(CliError::new(format!(
            "cannot create the call entry folder {}: {error}",
            paths.entry_directory.display()
        )));
    }
    return Ok(());
}

/// What:
///     `lock_entry` opens the guard file and waits for its exclusive advisory lock.
/// Why:
///     Two processes calling the same crate must not overwrite the generated source or lock mid-build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockEntry(paths: EntryPaths): File {
///   const file = openSync(paths.guardPath, 'a+');
///   file.lock();
///   return file;
/// }
/// ```
pub(crate) fn lock_entry(paths: &EntryPaths) -> Result<File, CliError> {
    // Opening for writing also works on file systems that emulate flock with write locks.
    let guard_file: File = match OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&paths.guard_path)
    {
        Ok(file) => file,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot open the call entry lock {}: {error}",
                paths.guard_path.display()
            )));
        }
    };
    // `File::lock` waits until this process holds the exclusive operating-system file lock.
    if let Err(error) = guard_file.lock() {
        return Err(CliError::new(format!(
            "cannot lock the call entry {}: {error}",
            paths.guard_path.display()
        )));
    }
    return Ok(guard_file);
}

/// What:
///     `write_if_changed` writes bytes only when the file is missing or differs.
/// Why:
///     An unchanged generated script keeps its timestamp,
///     so Cargo does not rebuild it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeIfChanged(path: string, content: Uint8Array): void {
///   try { if (readFileSync(path).equals(content)) return; } catch {}
///   writeAtomic(path, content);
/// }
/// ```
pub(crate) fn write_if_changed(
    path: &Path,
    content: &[u8],
) -> Result<(), CliError> {
    // `fs::read` checks whether the existing bytes already match.
    match fs::read(path) {
        Ok(existing) if existing == content => return Ok(()),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read {}: {error}",
                path.display()
            )));
        }
    }
    write_atomic(path, content)?;
    return Ok(());
}

/// What:
///     `write_atomic` writes a temporary sibling and renames it over the destination.
/// Why:
///     A killed process leaves either the old complete file or the new complete file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAtomic(path: string, content: Uint8Array): void {
///   const temp = `${path}.tmp`;
///   writeFileSync(temp, content);
///   renameSync(temp, path);
/// }
/// ```
pub(crate) fn write_atomic(
    path: &Path,
    content: &[u8],
) -> Result<(), CliError> {
    let file_name = match path.file_name() {
        Some(name) => name,
        None => {
            return Err(CliError::new(format!(
                "cannot write {}: the path has no file name",
                path.display()
            )));
        }
    };
    // `OsString` is the owned form of a file name; the sibling `&OsStr` only borrows one.
    let mut temporary_name = file_name.to_os_string();
    temporary_name.push(".tmp");
    let temporary_path: PathBuf = path.with_file_name(temporary_name);
    let mut file: File = match OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&temporary_path)
    {
        Ok(file) => file,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot write {}: {error}",
                temporary_path.display()
            )));
        }
    };
    // `write_all` writes every byte or returns the system error.
    if let Err(error) = file.write_all(content) {
        return Err(CliError::new(format!(
            "cannot write {}: {error}",
            temporary_path.display()
        )));
    }
    if let Err(error) = file.flush() {
        return Err(CliError::new(format!(
            "cannot flush {}: {error}",
            temporary_path.display()
        )));
    }
    drop(file);
    if let Err(error) = fs::rename(&temporary_path, path) {
        return Err(CliError::new(format!(
            "cannot replace {}: {error}",
            path.display()
        )));
    }
    return Ok(());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "entry_files_tests.rs"]
mod tests;
