//! Real-folder implementation of the shared cache-folder trait.

/// Import the shared record file trait and folder traits.
use truepeak_core::appended_records::RecordFile;
use truepeak_core::music_folder_library::{
    CacheFileEntry,
    CacheFolder,
};
/// Import path and I/O types.
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::io;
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
    /// Test-only callbacks for open counting,
    /// injected failures and process stops.
    #[cfg(test)]
    pub(crate) hooks: Option<std::sync::Arc<super::DesktopTestHooks>>,
}

impl DesktopCacheFolder {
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
}

impl CacheFolder for DesktopCacheFolder {
    /// List the cache folder's files,
    /// answering empty when the folder is absent or is a file.
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        let metadata = match std::fs::metadata(&self.cache_folder) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        if !metadata.is_dir() {
            return Ok(Vec::new());
        }
        let mut out: Vec<CacheFileEntry> = Vec::new();
        for raw_entry in std::fs::read_dir(&self.cache_folder)? {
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

    /// Open one cache file read-only and tell the test hook which path was opened.
    fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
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
    /// force it,
    /// read it back,
    /// then rename it to its unused final name.
    fn create_new_file(
        &self,
        final_name: &OsStr,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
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
        let written = write(&mut file).and_then(|()| return std::fs::rename(&temp_path, &final_path));
        drop(file);
        if let Err(error) = written {
            let _ = std::fs::remove_file(&temp_path);
            return Err(error);
        }
        if let Ok(directory) = File::open(&self.cache_folder) {
            let _ = directory.sync_all();
        }
        return Ok(());
    }

    /// Delete one old numbered cache file.
    fn delete(&self, name: &OsStr) -> io::Result<()> {
        return std::fs::remove_file(self.cache_folder.join(name));
    }
}
