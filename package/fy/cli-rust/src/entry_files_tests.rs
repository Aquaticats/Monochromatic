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
///     `TempDir` creates a disposable folder and removes it on drop,
///     and `Builder` names its prefix.
/// Why:
///     Write and lock controls need real files in a folder of their own.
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
///     `HEX_DIGITS_PER_BYTE` is the number of hexadecimal characters in one digest byte.
/// Why:
///     The expected digest text length follows from the digest size times this relation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEX_DIGITS_PER_BYTE = 2;
/// ```
const HEX_DIGITS_PER_BYTE: usize = 2;
/// What:
///     `LOCK_WAIT_POLL_MILLIS` bounds how long the control waits to observe a blocked lock.
/// Why:
///     The second thread must stay blocked while the first holder keeps the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK_WAIT_POLL_MILLIS = 50;
/// ```
const LOCK_WAIT_POLL_MILLIS: u64 = 50;
/// What:
///     `LOCK_WAIT_SECONDS` bounds how long the control waits for the second lock to arrive.
/// Why:
///     A helper thread must not hang the test if the lock is not released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK_WAIT_SECONDS = 2;
/// ```
const LOCK_WAIT_SECONDS: u64 = 2;
/// What:
///     `mpsc` passes the lock acquisition result from a helper thread to the control.
/// Why:
///     The lock control needs a second thread trying to take the same entry lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a message port between workers.
/// ```
use std::sync::mpsc::{
    self,
    RecvTimeoutError,
};
/// What:
///     `thread` starts the helper that tries to take the held lock.
/// Why:
///     One thread holds the lock while a second asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // worker_threads
/// ```
use std::thread;
/// What:
///     `Duration` bounds the wait for the helper thread's lock attempt.
/// Why:
///     A blocked lock attempt must be observed without waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout milliseconds
/// ```
use std::time::Duration;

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
        tokio_requirement: None,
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
    assert_eq!(first.script_package_name, second.script_package_name);
    assert!(
        first
            .entry_directory
            .starts_with(Path::new("/target/rust-cli-fy"))
    );
    assert!(
        first
            .script_path
            .ends_with(format!("{}.rs", first.script_package_name))
    );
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
    assert_ne!(first.script_package_name, second.script_package_name);
    assert_ne!(first.script_path, second.script_path);
}

/// What:
///     Checks that SHA-256 text has two hexadecimal characters per digest byte and changes with its input.
/// Why:
///     The digest names the entry folder and must separate different inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const a = sha256Hex(Buffer.from('a'));
/// expect(a).toHaveLength(sha256OutputSize * 2);
/// expect(a).not.toBe(sha256Hex(Buffer.from('b')));
/// ```
#[test]
fn the_digest_is_hexadecimal_and_differs_for_different_bytes() {
    let first = sha256_hex(b"a");
    let second = sha256_hex(b"b");
    // `Sha256::output_size()` gives digest bytes; each byte formats as two hexadecimal characters.
    let expected_length: usize = Sha256::output_size() * HEX_DIGITS_PER_BYTE;
    assert_eq!(first.len(), expected_length);
    assert!(
        first
            .chars()
            .all(|character| return character.is_ascii_hexdigit())
    );
    assert_ne!(first, second);
}

/// What:
///     Checks that writing a new file and rewriting a changed file works,
///     and that an unchanged write keeps the file's inode.
/// Why:
///     An unchanged generated script must not be rewritten on every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeIfChanged(file, Buffer.from('one'));
/// const before = statSync(file).ino;
/// writeIfChanged(file, Buffer.from('one'));
/// expect(statSync(file).ino).toBe(before);
/// writeIfChanged(file, Buffer.from('two'));
/// expect(statSync(file).ino).not.toBe(before);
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
    write_if_changed(&file_path, b"one").expect("write new content");
    let first_inode: u64 = inode_of(&file_path);
    write_if_changed(&file_path, b"one").expect("unchanged content");
    assert_eq!(
        inode_of(&file_path),
        first_inode,
        "unchanged content must not replace the file"
    );
    assert_eq!(fs::read(&file_path).expect("read content"), b"one");
    write_if_changed(&file_path, b"two").expect("write changed content");
    assert_eq!(fs::read(&file_path).expect("read content"), b"two");
    assert_ne!(
        inode_of(&file_path),
        first_inode,
        "changed content replaced the file"
    );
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

/// What:
///     `inode_of` reads the inode number of one Unix file.
/// Why:
///     Replacing a file by atomic rename gives it a new inode;
///     an unchanged file keeps its inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inodeOf(path: string): number { return statSync(path).ino; }
/// ```
#[cfg(unix)]
fn inode_of(path: &Path) -> u64 {
    // `MetadataExt` adds the Unix inode field to `Metadata`.
    use std::os::unix::fs::MetadataExt as _;
    // `metadata` reads the file's own record without opening its contents.
    return fs::metadata(path).expect("read the file metadata").ino();
}

/// What:
///     Checks that two holders cannot both take the entry lock at once.
/// Why:
///     Two calls on one entry must serialize their writes and builds,
///     and the second must wait until the first guard is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = lockEntry(paths);
/// const pending = worker(() => lockEntry(paths));
/// expect(await withTimeout(pending, 50)).toBe('pending');
/// close(first);
/// expect(await pending).toBe('acquired');
/// ```
#[test]
fn a_second_holder_waits_for_the_entry_lock_to_be_dropped() {
    let target_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target_directory).expect("create the package target folder");
    let folder: TempDir = Builder::new()
        .prefix("rust-cli-fy-lock-")
        .tempdir_in(&target_directory)
        .expect("make the fixture folder");
    let paths: EntryPaths = entry_paths(&target(Path::new("/a/Cargo.toml"), folder.path()));
    create_entry_directory(&paths).expect("create the entry folder");
    let first_guard = lock_entry(&paths).expect("take the first entry lock");
    let (sender, receiver) = mpsc::channel();
    let second_guard_paths: EntryPaths =
        entry_paths(&target(Path::new("/a/Cargo.toml"), folder.path()));
    // `spawn` starts the second lock attempt on its own thread.
    let handle = thread::spawn(move || {
        let guard = lock_entry(&second_guard_paths).expect("take the second entry lock");
        sender.send(guard).expect("send the second guard");
    });
    // `recv_timeout` must time out while the first guard is still held.
    match receiver.recv_timeout(Duration::from_millis(LOCK_WAIT_POLL_MILLIS)) {
        Err(RecvTimeoutError::Timeout) => {}
        Ok(_) => panic!("the second lock was acquired while the first was held"),
        Err(other) => panic!("the lock helper failed: {other}"),
    }
    // Dropping the first guard releases the lock so the second thread can proceed.
    drop(first_guard);
    let second_guard = receiver
        .recv_timeout(Duration::from_secs(LOCK_WAIT_SECONDS))
        .expect("the second lock is acquired after the first is dropped");
    drop(second_guard);
    handle.join().expect("the lock helper thread ends");
}
