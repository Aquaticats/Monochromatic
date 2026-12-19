//! What:
//!     Controls for entry paths,
//!     hashing and changed-file writes.
//! Why:
//!     Repeated calls must reuse one entry and unchanged files must keep their timestamps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as entryFiles from './entry_files.ts';
//! ```

/// What:
///     Every item in `entry_files.rs`.
/// Why:
///     The controls call the path,
///     hash and write helpers directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as entryFiles from './entry_files.ts';
/// ```
use super::*;
/// What:
///     `TempDir` creates a disposable folder and removes it on drop.
/// Why:
///     Write controls need real files in a folder of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync, rmSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Builds a crate target record for path controls.
/// Why:
///     Entry paths depend only on the manifest path and target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function target(manifestPath: string, targetDirectory: string): CrateTarget { ... }
/// ```
fn target(
    manifest_path: &Path,
    target_directory: &Path,
) -> CrateTarget {
    return CrateTarget {
        manifest_path: manifest_path.to_path_buf(),
        package_name: String::from("fixture"),
        library_name: String::from("fixture"),
        crate_directory: PathBuf::from("/fixture"),
        workspace_lock_path: PathBuf::from("/fixture/Cargo.lock"),
        target_directory: target_directory.to_path_buf(),
        build_directory: None,
    };
}

/// What:
///     Checks that one manifest gives one stable entry under the target's rust-cli-fy folder.
/// Why:
///     Repeated calls must hit the same generated script and build artifacts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(entryPaths(t).scriptPath).toBe(entryPaths(t).scriptPath);
/// expect(entryPaths(t).entryDirectory.startsWith(join(target, 'rust-cli-fy'))).toBe(true);
/// ```
#[test]
fn one_manifest_names_one_stable_entry_under_the_target_directory() {
    let first = entry_paths(&target(Path::new("/a/Cargo.toml"), Path::new("/target")));
    let second = entry_paths(&target(Path::new("/a/Cargo.toml"), Path::new("/target")));
    assert_eq!(first.entry_directory, second.entry_directory);
    assert!(
        first
            .entry_directory
            .starts_with(Path::new("/target/rust-cli-fy"))
    );
    assert!(first.script_path.ends_with(SCRIPT_FILE_NAME));
    assert!(first.lock_path.ends_with("Cargo.lock"));
    assert!(first.snapshot_path.ends_with("source-Cargo.lock"));
    assert!(first.guard_path.ends_with(".lock"));
}

/// What:
///     Checks that two manifest paths get different entry folders.
/// Why:
///     Crates sharing one target directory must not overwrite each other's generated script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(entryPaths(targetA).entryDirectory).not.toBe(entryPaths(targetB).entryDirectory);
/// ```
#[test]
fn different_manifest_paths_get_different_entries() {
    let first = entry_paths(&target(Path::new("/a/Cargo.toml"), Path::new("/target")));
    let second = entry_paths(&target(Path::new("/b/Cargo.toml"), Path::new("/target")));
    assert_ne!(first.entry_directory, second.entry_directory);
}

/// What:
///     Checks that SHA-256 text is 64 hexadecimal characters and changes with its input.
/// Why:
///     The digest names the entry folder and must separate different inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const a = sha256Hex(Buffer.from('a'));
/// expect(a).toHaveLength(64);
/// expect(a).not.toBe(sha256Hex(Buffer.from('b')));
/// ```
#[test]
fn the_digest_is_hexadecimal_and_differs_for_different_bytes() {
    let first = sha256_hex(b"a");
    let second = sha256_hex(b"b");
    assert_eq!(first.len(), 64);
    assert!(
        first
            .chars()
            .all(|character| return character.is_ascii_hexdigit())
    );
    assert_ne!(first, second);
}

/// What:
///     Checks that writing a new file and rewriting a changed file works and an unchanged write reports false.
/// Why:
///     An unchanged generated script must not be rewritten on every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(writeIfChanged(file, Buffer.from('one'))).toBe(true);
/// expect(writeIfChanged(file, Buffer.from('one'))).toBe(false);
/// expect(writeIfChanged(file, Buffer.from('two'))).toBe(true);
/// ```
#[test]
fn write_if_changed_writes_new_and_changed_content_only() {
    let target_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target_directory).expect("create the package target folder");
    let folder: TempDir = Builder::new()
        .prefix("rust-cli-fy-write-")
        .tempdir_in(&target_directory)
        .expect("make the fixture folder");
    let file_path: PathBuf = folder.path().join("call.rs");
    assert!(write_if_changed(&file_path, b"one").expect("write new content"));
    assert!(!write_if_changed(&file_path, b"one").expect("unchanged content"));
    assert_eq!(fs::read(&file_path).expect("read content"), b"one");
    assert!(write_if_changed(&file_path, b"two").expect("write changed content"));
    assert_eq!(fs::read(&file_path).expect("read content"), b"two");
    let temporary_path: PathBuf = folder.path().join("call.rs.tmp");
    assert!(
        !temporary_path.exists(),
        "the temporary file was renamed away"
    );
}

/// What:
///     Checks that writing to a path without a file name is refused.
/// Why:
///     The temporary sibling needs a file name to sit beside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => writeAtomic('/', Buffer.from('x'))).toThrow();
/// ```
#[test]
fn a_path_with_no_file_name_is_refused_by_write_atomic() {
    let error = write_atomic(Path::new("/"), b"x").expect_err("a root path has no file name");
    assert!(error.to_string().contains("no file name"));
}
