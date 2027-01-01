//! What:
//!  The file steps that the migration's writers share:
//! write bytes and flush them to disk,
//! flush a directory,
//! replace a small file beside the tree without following a link at its name,
//!  and the switch a control uses to keep those writes in the page cache.
//! Why:
//!  Each writer ran "write,
//! and only if that worked,
//! flush" as a chain of `and_then` closures,
//! which `rust/avoidable-closure` reports;
//! one named function per step reads the same everywhere.
//!  The switch exists because a control that simulates a kill in the process does not lose the page cache,
//! so the flush proves nothing there and costs the disk it shares with every other session:
//! measured 2026-11-08,
//! the same control took 35.4 s and 32.2 s with the flushes and 2.1 s and 2.4 s without them
//!  (`doc/troubleshooting/git-policy-cli-unit-test-watchdog-judges-progress.md`).
//! A stand-in platform says so itself
//!  (`Platform::flushes_to_disk`),
//! and the tests that run against the real platform keep every flush.
//! The switch is the answer of the platform whose call is running,
//! installed for that call's whole extent and put back when it ends,
//! so a call on a platform that flushes keeps its flushes inside a call on one that does not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await file.write(bytes); await file.sync();   // the second line runs only if the first did not throw
//! await (await open(directory)).sync();
//! ```

use std::io::Write as _;
use std::path::Path;

#[cfg(test)]
thread_local! {
    /// Whether this thread's writes are kept in the page cache.
    /// Only a call on a platform that says it does not flush sets it,
    /// and the call puts the switch back when it ends,
    /// so no other test of the same process inherits it
    ///  and a call on a platform that flushes inside such a call turns the flushes back on.
    static KEEPING_WRITES_IN_MEMORY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What:
///  Whether the calling thread's writes may skip the flush.
/// Why:
///   The steps below ask once per call,
/// and a release build always flushes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepInMemory = () => false;
/// ```
fn keeping_writes_in_memory() -> bool {
    #[cfg(test)]
    return KEEPING_WRITES_IN_MEMORY.with(std::cell::Cell::get);
    // A build that is not a test has no switch to read.
    #[cfg(not(test))]
    return false;
}

/// What:
///  The flush question answered as a platform answers it,
/// put back when this value goes.
/// Why:
///   A guard puts the answer back however the scope ends,
/// so a run that panics inside it does not leave the rest of its thread flushing into the page cache;
/// every call installs its own platform's answer,
/// so a call on a platform that flushes inside a call on one that does not keeps its flushes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = keepingWritesInMemory(); try { run() } finally { kept.restore() }
/// ```
pub(crate) struct WritesKeptInMemory {
    /// What the switch was before.
    before: bool,
}

impl WritesKeptInMemory {
    /// Use the answer of a platform that says `flushes_to_disk` until the value goes.
    pub(crate) fn for_flush_policy(flushes_to_disk: bool) -> WritesKeptInMemory {
        #[cfg(test)]
        return WritesKeptInMemory {
            before: KEEPING_WRITES_IN_MEMORY.with(|flag| {
                return flag.replace(!flushes_to_disk);
            }),
        };
        // A build that is not a test keeps every write on its way to the disk and has no switch to set.
        #[cfg(not(test))]
        let _ = flushes_to_disk;
        #[cfg(not(test))]
        return WritesKeptInMemory {
            before: false,
        };
    }

    /// Turn the switch on for the calling thread until the value goes.
    #[cfg(test)]
    pub(crate) fn for_this_thread() -> WritesKeptInMemory {
        return WritesKeptInMemory::for_flush_policy(false);
    }
}

impl Drop for WritesKeptInMemory {
    /// Put the switch back,
    /// which is the only thing this value does.
    fn drop(&mut self) {
        #[cfg(test)]
        KEEPING_WRITES_IN_MEMORY.with(|flag| {
            flag.set(self.before);
        });
        // A build that is not a test has no switch, so there is nothing to put back.
        #[cfg(not(test))]
        let _ = self.before;
    }
}

/// Write all of `bytes` into `file`,
/// then flush the file to disk;
/// the flush runs only if the write worked,
/// and no flush runs
///  where the calling thread keeps its writes in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAllThenSync(file: FileHandle, bytes: Uint8Array): Promise<void>; // rejects with the first failure
/// ```
pub fn write_all_then_sync(
    file: &mut std::fs::File,
    bytes: &[u8],
) -> std::io::Result<()> {
    file.write_all(bytes)?;
    let keeping: bool = keeping_writes_in_memory();
    #[cfg(test)]
    sync_counts::note_file_sync(keeping);
    if keeping {
        return Ok(());
    }
    return file.sync_all();
}

/// Flush a directory to disk,
/// so a rename or a new name inside it survives a crash,
/// unless the calling thread keeps its writes in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function syncDirectory(directory: string): Promise<void>; // (await open(directory)).sync()
/// ```
pub fn sync_directory_to_disk(directory: &Path) -> std::io::Result<()> {
    let keeping: bool = keeping_writes_in_memory();
    #[cfg(test)]
    sync_counts::note_directory_sync(keeping);
    if keeping {
        return Ok(());
    }
    let handle: std::fs::File = std::fs::File::open(directory)?;
    return handle.sync_all();
}

/// The dot and the word that stand between a record's own name and the rest of the sibling name.
/// That rest is the process number and the clock reading,
/// which `write_beside_then_rename` fills before its rename.
/// This is the second shape of a staging name this crate makes,
/// where `waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::staging_beside` makes the first:
/// a leading dot and the record's name,
/// then a random text,
/// then `.partial`.
/// A look that lists a folder this writer fills asks this shape's own test,
/// `is_a_rename_staging_name`,
/// and types no pattern of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENAME_STAGING_SEPARATOR = '.tmp.';
/// ```
const RENAME_STAGING_SEPARATOR: &str = ".tmp.";

/// What:
///  The name `write_beside_then_rename` fills beside `target`:
/// the record's own name,
/// then [`RENAME_STAGING_SEPARATOR`],
/// then the process number,
/// then a dot,
/// then the clock reading in nanoseconds.
/// Why:
///   The maker and the reader of this shape build it from one function,
/// so a record's own name cannot be read as one part here and another there.
/// The process number is what a sweep of a killed writer's leavings reads to ask whether its maker still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renameStagingName = (target, process, nanos) => `${target}.tmp.${process}.${nanos}`;
/// ```
fn rename_staging_name(
    target: &Path,
    process: u32,
    nanos: u128,
) -> std::ffi::OsString {
    // The suffix is appended to the path's own bytes,
    // so a name that is not text keeps every byte of itself.
    let mut name: std::ffi::OsString = target.as_os_str().to_os_string();
    name.push(RENAME_STAGING_SEPARATOR);
    name.push(process.to_string());
    name.push(".");
    name.push(nanos.to_string());
    return name;
}

/// What:
///  Whether one text is a whole number this crate's own writers spell,
///  as `7`,
///  and never as `07x`,
///  as an empty text or as a negative one.
/// Why:
///   A staging name's last two fields are numbers the writer wrote from its own process number and clock,
/// and a reader that asked only for a dot and something would take a record of the person's for a staging file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDigits = (text) => text.length > 0 && /^[0-9]+$/.test(text);
/// ```
fn is_digits(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///  Whether one name is the sibling name `write_beside_then_rename` makes beside some record of the folder.
/// That name is a record's own name,
/// then `.tmp.`,
/// then a process number,
/// then a clock reading.
/// Why:
///   A staging file is not a record:
/// a look that lists a folder while another command fills one must leave it where it stands,
/// and a remover must not take it from the command that publishes it.
///  The separator and the two numbers are the parts [`rename_staging_name`] builds from,
/// so this test and that maker cannot drift apart.
/// The limit that leaves:
/// a published file of a person's whose own name ends in `.tmp.` and two numbers
/// is read as a staging file and left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRenameStagingName = (name) => { const at = name.lastIndexOf('.tmp.'); if (at < 1) return false; const [process, nanos] = name.slice(at + 5).split('.'); return isDigits(process) && isDigits(nanos); };
/// ```
pub(crate) fn is_a_rename_staging_name(name: &str) -> bool {
    let Some((record, after)) = name.rsplit_once(RENAME_STAGING_SEPARATOR) else {
        return false;
    };
    let Some((process, nanos)) = after.split_once('.') else {
        return false;
    };
    return !record.is_empty() && is_digits(process) && is_digits(nanos);
}

/// What:
///  The sibling of `target` that `write_beside_then_rename` fills,
///  made and opened as that writer makes it:
/// created exclusively,
/// which refuses a name another writer holds rather than sharing it,
/// and refuses a link at the name,
/// with mode `0600`.
/// Why:
///   The writer and a control that stops it before its rename build the file by one function,
/// so the control holds the very file and name the writer would have published,
/// and types no name of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stagingSiblingBeside = (target) => openExclusively(renameStagingName(target, process.pid, clockNanos())); // [path, handle]
/// ```
pub(crate) fn staging_sibling_beside(
    target: &Path
) -> std::io::Result<(std::path::PathBuf, std::fs::File)> {
    // The trait adds `.mode` to open options on Unix.
    use std::os::unix::fs::OpenOptionsExt as _;
    let nanos: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos(),
        Err(_before_epoch) => 0,
    };
    let name: std::ffi::OsString = rename_staging_name(target, std::process::id(), nanos);
    // `PathBuf` owns the path bytes the writer needs after the file is closed, which a `&Path` into the name could not.
    let sibling: std::path::PathBuf = std::path::PathBuf::from(name);
    let file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(sibling.as_path())?;
    return Ok((sibling, file));
}

/// What:
///  Write `bytes` to `target`,
/// by writing them into a sibling created exclusively under a name of its own and renaming it over `target`.
/// Why:
///   A plain write follows a symbolic link and truncates whatever it points at,
/// so a link planted at a list's name would let the command overwrite a file of the person's own.
/// A rename replaces the link itself,
/// never its target,
/// and the exclusive create refuses a name that already exists.
/// A failure removes what this call made,
/// so a failed write leaves neither a half file nor a temporary one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeBesideThenRename(listPath, bytes); // O_EXCL sibling, fsync, rename, fsync the directory
/// ```
pub fn write_beside_then_rename(
    target: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    return publish_a_sibling_over(target, bytes, true);
}

/// What:
///  `write_beside_then_rename`,
/// without waiting until the file and the directory are on the disk.
/// Why:
///   A record that only lets a later command finish what this one does not costs that finish when a power cut loses it,
/// and nothing of the person's,
/// so the command a person waits for does not wait for the disk to keep it.
/// The rename is the same,
/// so a kill leaves either the record that was there or the whole new one,
/// and the sibling has the name `is_a_rename_staging_name` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeBesideThenRenameUnsynced(recordPath, bytes); // O_EXCL sibling, rename
/// ```
pub(crate) fn write_beside_then_rename_unsynced(
    target: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    return publish_a_sibling_over(target, bytes, false);
}

/// What:
///  Write `bytes` into a sibling of `target` and rename it over that name,
/// waiting for the disk only when `waits_for_the_disk` says so.
/// Why:
///   The two writers differ only in that wait,
/// so the exclusive sibling,
/// the rename and the cleanup of a failed write stand once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function publishASiblingOver(target: string, bytes: Uint8Array, waitsForTheDisk: boolean): Promise<void>;
/// ```
fn publish_a_sibling_over(
    target: &Path,
    bytes: &[u8],
    waits_for_the_disk: bool,
) -> std::io::Result<()> {
    let (sibling, mut file): (std::path::PathBuf, std::fs::File) = staging_sibling_beside(target)?;
    let written: std::io::Result<()> = if waits_for_the_disk {
        write_all_then_sync(&mut file, bytes)
    } else {
        file.write_all(bytes)
    };
    drop(file);
    if let Err(error) = written {
        let _removed: std::io::Result<()> = std::fs::remove_file(sibling.as_path());
        return Err(error);
    }
    if let Err(error) = std::fs::rename(sibling.as_path(), target) {
        let _removed: std::io::Result<()> = std::fs::remove_file(sibling.as_path());
        return Err(error);
    }
    return match target.parent() {
        Some(directory) if waits_for_the_disk => sync_directory_to_disk(directory),
        _ => Ok(()),
    };
}

/// Controls for the steps,
/// the writer and the switch stay out of the release executable.
#[cfg(test)]
#[path = "subvolume_file_write_steps_tests.rs"]
mod tests;

/// The control's own count of the syncs the steps made and skipped.
#[cfg(test)]
#[path = "subvolume_file_write_steps_sync_counts_test_support.rs"]
pub(crate) mod sync_counts;
