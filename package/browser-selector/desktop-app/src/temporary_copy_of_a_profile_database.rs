//! A temporary copy of a Firefox profile database,
//! which is read in place of the file Firefox uses and is deleted after the reading.

/// Import the file calls.
/// What:
///     `fs` is the standard library's module for whole files and folders:
///     copying,
///     deleting and making them.
/// Why:
///     The database and its log are copied and the copies deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, rmSync } from 'node:fs';
/// ```
use std::fs;
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` one that its holder owns,
///     as `&str` and `String` are for text.
/// Why:
///     The database to copy is only looked at,
///     and the copy keeps its own path until it is deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the counter that threads may share.
/// What:
///     `AtomicU64` is a whole number that several threads can count up without a lock.
///     `Ordering` says how strictly other memory follows the count.
///     A plain `u64` may not be changed by two threads,
///     and a `Mutex` around one would be a lock.
/// Why:
///     Two readings at a time each need a number of their own for their copy's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number does it.
/// let reads = 0;
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// What:
/// A counter that names each copy of a Firefox profile database.
/// Why:
/// Two readings of one folder at a time must not write the same temporary file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let reads = 0;
/// ```
static READS: AtomicU64 = AtomicU64::new(0);

/// What:
/// A temporary copy of a Firefox profile database while it is read.
/// Why:
/// SQLite in WAL mode creates or changes its `-shm` and `-wal` files even when opened read-only;
/// reading a copy keeps the watched folder free of the server's own writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopiedDatabase = { path: string };
/// ```
pub(crate) struct CopiedDatabase {
    /// Where the copy stands.
    pub(crate) path: PathBuf,
}

/// Removes the copy and the side files SQLite may write beside it.
impl Drop for CopiedDatabase {
    /// What:
    ///     `drop` runs by itself when the last holder of the copy lets go of it.
    ///     `&mut self` lends the value for changing.
    /// Why:
    ///     No reading has to remember to delete its copy,
    ///     also when it ends early.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void;
    /// ```
    fn drop(&mut self) {
        // `let _ =` discards the answer; the folder may already be gone.
        let _ = fs::remove_file(&self.path);
        for ending in ["-wal", "-shm", "-journal"] {
            let mut side = self.path.as_os_str().to_os_string();
            side.push(ending);
            let _ = fs::remove_file(PathBuf::from(side));
        }
    }
}

/// What:
/// Copies `original` and its WAL log when there is one into a temporary file.
/// Why:
/// The copy is opened instead of the original so that SQLite's own writes touch no watched folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copiedDatabase(original: string): CopiedDatabase | undefined;
/// ```
pub(crate) fn copied_database(original: &Path) -> Option<CopiedDatabase> {
    // `user_runtime_dir` is GLib's answer for the login's runtime folder, from `XDG_RUNTIME_DIR`.
    let base = gio::glib::user_runtime_dir().join("monochromatic-browser-selector-reads");
    fs::create_dir_all(&base).ok()?;
    // `fetch_add` reserves one number for this copy.
    let number = READS.fetch_add(1, Ordering::Relaxed);
    let path = base.join(format!("{}-{number}.sqlite", std::process::id()));
    let copied = CopiedDatabase {
        path: path.clone(),
    };
    fs::copy(original, &path).ok()?;
    let mut source_wal = original.as_os_str().to_os_string();
    source_wal.push("-wal");
    let source_wal_path = PathBuf::from(source_wal);
    if source_wal_path.is_file() {
        let mut target_wal = path.as_os_str().to_os_string();
        target_wal.push("-wal");
        fs::copy(&source_wal_path, PathBuf::from(target_wal)).ok()?;
    }
    return Some(copied);
}
