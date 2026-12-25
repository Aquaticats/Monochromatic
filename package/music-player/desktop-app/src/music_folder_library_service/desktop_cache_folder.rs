//! Real-folder implementation of the shared cache-folder trait.

/// Import the shared record file trait and folder traits.
use truepeak_core::appended_records::{
    FileKind,
    RecordFile,
    parse_file_name,
};
/// What:
/// imports `` so desktop cache folder can reach the shared types and helpers it names.
use truepeak_core::music_folder_library::{
    CacheFileEntry,
    CacheFolder,
};
/// The folder force the segment store uses too.
use truepeak_core::cache_store::sync_dir;
/// Import the lock that guards the handle of the listing made ahead.
/// What:
///     `std::sync::Mutex` holds a value only one thread at a time may reach.
/// Why:
///     A cache folder is shared between threads,
/// and its listing ahead is taken once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread runs the code, so there is nothing to import.
/// ```
use std::sync::Mutex;
/// Import the handle of a started thread.
/// What:
///     `JoinHandle<T>` is what `spawn` returns;
/// joining it gives the thread's `T`.
/// Why:
///     The listing made ahead is waited for through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `Promise<T>`.
/// ```
use std::thread::JoinHandle;
/// Import path and I/O types.
use std::ffi::{
    OsStr,
    OsString,
};
/// What:
/// imports `std::fs::File` so desktop cache folder can reach the shared types and helpers it names.
use std::fs::File;
/// What:
/// imports `std::io` so desktop cache folder can reach the shared types and helpers it names.
use std::io;
/// What:
/// imports `` so desktop cache folder can reach the shared types and helpers it names.
use std::path::{
    Path,
    PathBuf,
};
/// Import the timestamp conversion used by the cache listing.
use crate::peakcache::system_time_ns;

/// Production operations on the hidden folder under the music library.
/// What:
/// `DesktopCacheFolder` implements the shared trait with ordinary files and paths.
/// Why:
/// desktop can list names and open paths directly,
/// while Android implements the same trait from its folder grant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DesktopCacheFolder implements CacheFolder { constructor(cacheFolder: string, openedFolder: string) {} }
/// ```
pub(crate) struct DesktopCacheFolder {
    /// The hidden cache folder under the library root or an ancestor.
    pub(crate) cache_folder: PathBuf,
    /// The folder the user opened,
    /// used to notice that the library vanished.
    pub(crate) opened_folder: PathBuf,
    /// What:
    ///     `Mutex<Option<JoinHandle<..>>>` is a slot,
    /// empty or holding a running thread's handle,
    /// behind a lock.
    ///     `Mutex` is chosen over `RefCell`,
    /// which threads may not share.
    /// Why:
    ///     `list` takes the handle through `&self`,
    /// and a cache folder must be shareable between threads.
    pub(crate) listing_ahead: Mutex<Option<JoinHandle<io::Result<Vec<CacheFileEntry>>>>>,
    /// Test-only callbacks for open counting,
    /// injected failures and process stops.
    #[cfg(test)]
    pub(crate) hooks: Option<std::sync::Arc<super::DesktopTestHooks>>,
}

/// What:
/// the methods of `impl DesktopCacheFolder` used while desktop cache folder runs.
impl DesktopCacheFolder {
    /// What:
    /// `fn test_operation(&self, operation: &str)` runs the test hook for one cache operation.
    /// Why:
    /// a test blocks an operation to prove the controller never waits for the worker.
    #[cfg(test)]
    fn test_operation(
        &self,
        operation: &str,
    ) {
        if let Some(hooks) = &self.hooks
            && let Some(callback) = &hooks.on_cache_operation
        {
            callback(operation);
        }
    }

    /// What:
    /// `fn test_operation(&self, _operation: &str)` is the production no-op.
    /// Why:
    /// production has no test hooks.
    #[cfg(not(test))]
    fn test_operation(
        &self,
        _operation: &str,
    ) {}

    /// What:
    /// `fn ensure_folder(&self, folder: &Path) -> io::Result<()>` creates the hidden folder only for a real write.
    /// Why:
    /// opening a library creates nothing;
    /// the first real write makes the hidden folder,
    /// and a vanished music folder is not silently recreated.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function ensureFolder(cacheFolder, openedFolder) {
    ///   if (!existsDir(openedFolder)) throw new Error("music folder is gone");
    ///   mkdirSync(cacheFolder, { recursive: true });
    /// }
    /// ```
    fn ensure_folder(
        &self,
        folder: &Path,
    ) -> io::Result<()> {
        let opened = std::fs::metadata(&self.opened_folder)?;
        if !opened.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the opened music folder is gone",
            ));
        }
        std::fs::create_dir_all(folder)?;
        return Ok(());
    }

    /// What:
    ///     `fn list_ahead(&mut self)` starts the first listing on a thread of its own and keeps its handle.
    ///     `&mut self` is a loan that may change the value.
    /// Why:
    ///     The library's mark is read meanwhile,
    ///     so a kept list waits for the slower of the two,
    ///     not for both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listAhead() { this.listingAhead = listCacheFolder(this.cacheFolder); }
    /// ```
    pub(crate) fn list_ahead(&mut self) {
        // `clone` copies the path, so the thread owns what it lists.
        let cache_folder: PathBuf = self.cache_folder.clone();
        #[cfg(test)]
        let hooks = self.hooks.clone();
        // What:     `thread::spawn(move || ...)` starts a thread; `move` hands it the values the closure names.
        // Why:      This thread goes on to the mark.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listing = listCacheFolder(cacheFolder);
        // ```
        let listing = std::thread::spawn(move || {
            #[cfg(test)]
            if let Some(present) = &hooks
                && let Some(callback) = &present.on_cache_operation
            {
                callback("list");
            }
            return list_cache_folder(&cache_folder);
        });
        // `Mutex::new(Some(..))` is a fresh slot holding the handle.
        self.listing_ahead = Mutex::new(Some(listing));
    }
}

/// What:
///     `fn list_cache_folder(cache_folder: &Path) -> io::Result<Vec<CacheFileEntry>>` asks the drive for the
///     folder's files with their sizes and times.
///     `Vec` is a growable list (sibling `[T; N]`,
///     a fixed one).
/// Why:
///     The listing ahead and every later listing are one piece of code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listCacheFolder(cacheFolder: string): CacheFileEntry[];
/// ```
fn list_cache_folder(cache_folder: &Path) -> io::Result<Vec<CacheFileEntry>> {
    let metadata = match std::fs::metadata(cache_folder) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    if !metadata.is_dir() {
        return Ok(Vec::new());
    }
    let mut out: Vec<CacheFileEntry> = Vec::new();
    for raw_entry in std::fs::read_dir(cache_folder)? {
        let directory_entry = raw_entry?;
        let file_type = directory_entry.file_type()?;
        if !file_type.is_file() {
            continue;
        }
        let file_metadata = directory_entry.metadata()?;
        let modified = file_metadata.modified()?;
        out.push(CacheFileEntry {
            name: OsString::from(directory_entry.file_name()),
            size: file_metadata.len(),
            modified_nanos: system_time_ns(modified),
        });
    }
    return Ok(out);
}

/// What:
/// the methods of `DesktopCacheFolder` used while desktop cache folder runs.
impl CacheFolder for DesktopCacheFolder {
    /// List the cache folder's files,
    /// answering empty when the folder is absent or is a file.
    /// The first listing takes what `list_ahead` asked for.
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        // What:     `lock_recovering_from_poison(..)` waits for the lock, and `take()` moves the thread's handle
        //           out of the slot, leaving `None`.
        // Why:      The listing made ahead answers once; a later listing asks the drive again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ahead = this.listingAhead; this.listingAhead = undefined;
        // ```
        let ahead = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.listing_ahead).take();
        if let Some(listing) = ahead {
            // What:     `join()` waits for the thread; `Err` carries its panic, which `resume_unwind` continues.
            // Why:      The answer is the thread's answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await ahead;
            // ```
            return match listing.join() {
                Ok(answer) => answer,
                Err(panic) => std::panic::resume_unwind(panic),
            };
        }
        self.test_operation("list");
        return list_cache_folder(&self.cache_folder);
    }

    /// Open one cache file read-only and tell the test hook which path was opened.
    fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        self.test_operation("open_for_read");
        let path = self.cache_folder.join(name);
        #[cfg(test)]
        if let Some(hooks) = &self.hooks
            && let Some(callback) = &hooks.on_open_read
        {
            callback(&path);
        }
        let file = File::open(&path)?;
        return Ok(Box::new(file));
    }

    /// Open an existing cache file read-write for appending,
    /// checking any injected fault.
    fn open_for_append(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        self.test_operation("open_for_append");
        let path = self.cache_folder.join(name);
        #[cfg(test)]
        if let Some(hooks) = &self.hooks
            && let Some(callback) = &hooks.before_append
        {
            callback(&path)?;
        }
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)?;
        return Ok(Box::new(file));
    }

    /// Write a numbered file under a temporary name,
    /// let the caller write,
    /// force and read it back,
    /// then rename it to its unused final name.
    fn create_new_file(
        &self,
        final_name: &OsStr,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
        self.test_operation("create_new_file");
        self.ensure_folder(&self.cache_folder)?;
        let final_path = self.cache_folder.join(final_name);
        #[cfg(test)]
        if let Some(hooks) = &self.hooks
            && let Some(callback) = &hooks.before_new_file
        {
            callback(&final_path)?;
        }
        if final_path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "the final cache file already exists",
            ));
        }
        // What:     Make one temporary name that the exact-name parser ignores and no other write shares.
        // Why:      Android and desktop never rename over a live file,
        //           and a failed attempt must not collide with its own leftover temporary file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const temp = join(cacheFolder, `.${finalName}.${process.pid}.${counter}.tmp`);
        // ```
/// What:
/// `TEMP_COUNTER` gives each temporary file a distinct suffix while desktop cache folder creates files.
        static TEMP_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let counter = TEMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let temp_name = format!(
            ".{}.{}.{}.tmp",
            final_name.to_string_lossy(),
            std::process::id(),
            counter
        );
        let temp_path = self.cache_folder.join(temp_name);
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        let written = match write(&mut file) {
            Ok(()) => std::fs::rename(&temp_path, &final_path),
            Err(error) => Err(error),
        };
        drop(file);
        if let Err(error) = written {
            let _ = std::fs::remove_file(&temp_path);
            return Err(error);
        }
        // What:     Force the folder to disk after renaming a facts file only when an older own facts file
        //           is deleted next, and after no other.
        // Why:      The older facts file is deleted next. A drive without a journal (FAT, exFAT) may keep
        //           that deletion and lose the rename, leaving only the temporary name, which no
        //           reader takes: hours of measuring lost. A first facts file deletes no older one and
        //           its levels are measured again after a power loss; the listening state is one position.
        //           A failure is logged and no more, because some file systems refuse to sync a folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isFacts(finalName) && olderOwnFactsExists(folder, finalName)) try { fsyncSync(openSync(folder)); } catch (error) { log(error); }
        // ```
        if let Some(parsed) = parse_file_name(final_name)
            && parsed.kind == FileKind::Facts
        {
            // A listing that fails keeps the force: the cost is one sync, the other way loses levels.
            let older_exists: bool = list_cache_folder(&self.cache_folder)
                .map(|entries| {
                    return entries.iter().any(|entry| {
                        let Some(other) = parse_file_name(entry.name.as_os_str()) else {
                            return false;
                        };
                        return other.kind == FileKind::Facts
                            && other.installation_number == parsed.installation_number
                            && other.file_number != parsed.file_number;
                    });
                })
                .unwrap_or(true);
            if older_exists && let Err(error) = sync_dir(&self.cache_folder) {
                tracing::warn!(?error, "could not force the cache folder to disk after a rewrite");
            }
        }
        return Ok(());
    }

    /// Delete one old numbered cache file.
    fn delete(&self, name: &OsStr) -> io::Result<()> {
        self.test_operation("delete");
        return std::fs::remove_file(self.cache_folder.join(name));
    }
}
