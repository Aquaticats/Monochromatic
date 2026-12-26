//! Android implementations of the shared cache-folder and app-folder traits over low-level folder operations.
// The next task connects these implementations to the library service; until then tests and JNI are the only callers.
//! What:
//! `FolderOps` is the small provider interface the JNI bridge or a test stand-in implements.
//! `AndroidCacheFolder` and `AndroidAppFolder` implement the shared traits on top of it.
//! Why:
//! the folder protocol (temporary name,
//! forced sync,
//! rename,
//! cleanup) stays testable on the host
//! while Kotlin owns only provider calls and detached descriptors.

/// Import the borrowed and owned file-name types.
use std::ffi::OsStr;
/// Import the single-read/write result type.
use std::io;
/// Import the shared short-lived value type the traits exchange with the core.
use std::sync::Arc;
/// Import the atomic counter that separates temporary names in this process.
use std::sync::atomic::AtomicU64;
/// Import the relaxed ordering the temporary counter needs.
use std::sync::atomic::Ordering;
/// Import the shared record-file trait.
use truepeak_core::appended_records::RecordFile;
/// Import the shared app-folder trait.
use truepeak_core::music_folder_library::AppFolder;
/// Import the shared cache-folder trait and its entry shape.
use truepeak_core::music_folder_library::{
    CacheFileEntry,
    CacheFolder,
};

/// What:
///     `#[path = "music_folder_provider_errors.rs"] mod music_folder_provider_errors;`
///     declares the sibling module that holds the Kotlin error codes and their I/O error shape.
/// Why:
///     The provider error layer lives in its own file so this file stays within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as musicFolderProviderErrors from "./music_folder_provider_errors";
/// ```
#[path = "music_folder_provider_errors.rs"]
mod music_folder_provider_errors;
/// What:
///     `#[cfg(test)] pub(crate) use self::music_folder_provider_errors::error_from_code;`
///     makes the test helper reachable at its old path during tests.
/// Why:
///     The cache-folder tests call it by that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { errorFromCode } from "./music_folder_provider_errors"; // test only
/// ```
#[cfg(test)]
pub(crate) use self::music_folder_provider_errors::error_from_code;
/// What:
///     `pub(crate) use self::music_folder_provider_errors::{...};` brings the carried exception type,
///     the failure value and the conversion back into this module.
/// Why:
///     Other modules still name them through `music_folder_cache_folders`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CaughtException, ProviderFailure, error_with_exception } from "./music_folder_provider_errors";
/// ```
pub(crate) use self::music_folder_provider_errors::{
    CaughtException,
    ProviderFailure,
    error_with_exception,
};
/// What:
///     `pub(crate) use self::music_folder_provider_errors::{...};` brings the Kotlin error codes back for tests.
/// Why:
///     The cache-folder tests name them through `music_folder_cache_folders`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ERROR_ALREADY_EXISTS, ERROR_CREATE_UNSUPPORTED, ERROR_FULL_CARD, ERROR_INVALID_KEY, ERROR_MISSING_FILE, ERROR_MISSING_FOLDER, ERROR_REFUSED_WRITE, ERROR_RENAMED_FILE } from "./music_folder_provider_errors";
/// ```
#[cfg(test)]
pub(crate) use self::music_folder_provider_errors::{
    ERROR_ALREADY_EXISTS,
    ERROR_CREATE_UNSUPPORTED,
    ERROR_FULL_CARD,
    ERROR_INVALID_KEY,
    ERROR_MISSING_FILE,
    ERROR_MISSING_FOLDER,
    ERROR_REFUSED_WRITE,
    ERROR_RENAMED_FILE,
};

/// Low-level operations a platform or test stand-in gives the two folder trait implementations.
pub(crate) trait FolderOps: Send + Sync {
    /// List the cache folder's files;
    /// an absent cache folder answers empty.
    fn list(&self) -> io::Result<Vec<CacheFileEntry>>;
    /// Open a fresh read handle for one cache file;
    /// dropping the handle closes it.
    fn open_read_handle(
        &self,
        name: &str,
    ) -> io::Result<Box<dyn RecordFile>>;
    /// Open a fresh read-write handle for one cache file;
    /// dropping the handle closes it.
    fn open_append_handle(
        &self,
        name: &str,
    ) -> io::Result<Box<dyn RecordFile>>;
    /// Create one new file and hand back its open handle;
    /// dropping the handle closes it.
    fn create_file_handle(
        &self,
        name: &str,
    ) -> io::Result<Box<dyn RecordFile>>;
    /// Give one file its final unused name,
    /// refusing a changed name or existing target.
    fn rename(
        &self,
        from: &str,
        to: &str,
    ) -> io::Result<()>;
    /// Delete one cache file.
    fn delete(
        &self,
        name: &str,
    ) -> io::Result<()>;
    /// Read one app-folder note.
    fn read_note(
        &self,
        key: &str,
    ) -> io::Result<Option<Vec<u8>>>;
    /// Replace one app-folder note whole.
    fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()>;
    /// Delete one app-folder note.
    fn delete_note(
        &self,
        key: &str,
    ) -> io::Result<()>;
    /// Return the writer number this installation holds now.
    fn writer_number(&self) -> io::Result<u64>;
    /// Make and persist a new writer number.
    fn take_new_writer_number(&self) -> io::Result<u64>;
}

/// Cache folder implementation that hands the opened provider handle to the caller.
pub(crate) struct AndroidCacheFolder {
    /// Provider operations or test stand-in.
    ops: Arc<dyn FolderOps>,
    /// Counter separating temporary names inside this process.
    temp_counter: AtomicU64,
}

/// Methods of this implementation.
impl AndroidCacheFolder {
    /// Build a cache folder over the given provider operations.
    pub(crate) fn new(ops: Arc<dyn FolderOps>) -> AndroidCacheFolder {
        return AndroidCacheFolder {
            ops,
            temp_counter: AtomicU64::new(1),
        };
    }
}

/// Methods of this implementation.
impl CacheFolder for AndroidCacheFolder {
    /// List names,
    /// sizes and times through the provider.
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        return self.ops.list();
    }

    /// Open one handle for reading and hand it to the caller,
    /// who drops it when the read ends.
    fn open_for_read(
        &self,
        name: &OsStr,
    ) -> io::Result<Box<dyn RecordFile>> {
        let Some(text) = name.to_str() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the cache file name is not UTF-8",
            ));
        };
        // What: Hand the provider's opened read handle straight to the caller.
        // Why: One open per read asks the provider once and closes it once when the handle drops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.ops.openReadHandle(text);
        // ```
        return self.ops.open_read_handle(text);
    }

    /// Open one handle for appending and hand it to the caller,
    /// who drops it when the write ends.
    fn open_for_append(
        &self,
        name: &OsStr,
    ) -> io::Result<Box<dyn RecordFile>> {
        let Some(text) = name.to_str() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the cache file name is not UTF-8",
            ));
        };
        // What: Hand the provider's opened append handle straight to the caller.
        // Why: One open per write lets the append, sync and tail read share it and closes it once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.ops.openAppendHandle(text);
        // ```
        return self.ops.open_append_handle(text);
    }

    /// Write under a temporary name,
    /// force it,
    /// close it,
    /// then rename it to its unused final name.
    fn create_new_file(
        &self,
        final_name: &OsStr,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
        let Some(final_text) = final_name.to_str() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the cache file name is not UTF-8",
            ));
        };
        let counter: u64 = self.temp_counter.fetch_add(1, Ordering::Relaxed);
        let temp_name: String = format!(".{}.{}.{}.tmp", final_text, std::process::id(), counter);
        let mut handle: Box<dyn RecordFile> = self.ops.create_file_handle(&temp_name)?;
        let written: io::Result<()> = write(handle.as_mut());
        // What: Drop the open handle before any rename or delete so its descriptor closes on every path.
        // Why: Android kills the app when its card is pulled while a descriptor stays open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handle.close();
        // ```
        drop(handle);
        if let Err(error) = written {
            let _ = self.ops.delete(&temp_name);
            return Err(error);
        }
        if let Err(error) = self.ops.rename(&temp_name, final_text) {
            let _ = self.ops.delete(&temp_name);
            return Err(error);
        }
        return Ok(());
    }

    /// Delete one old numbered cache file.
    fn delete(
        &self,
        name: &OsStr,
    ) -> io::Result<()> {
        let Some(text) = name.to_str() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the cache file name is not UTF-8",
            ));
        };
        return self.ops.delete(text);
    }
}

/// App folder implementation that keeps the cached writer number beside the provider operations.
pub(crate) struct AndroidAppFolder {
    /// Provider operations or test stand-in.
    ops: Arc<dyn FolderOps>,
    /// Writer number this running copy currently holds.
    writer_number: u64,
}

/// Methods of this implementation.
impl AndroidAppFolder {
    /// Build an app folder with the writer number opened at construction.
    pub(crate) fn new(
        ops: Arc<dyn FolderOps>,
        writer_number: u64,
    ) -> AndroidAppFolder {
        return AndroidAppFolder {
            ops,
            writer_number,
        };
    }
}

/// Methods of this implementation.
impl AppFolder for AndroidAppFolder {
    /// Read one note from the app's own folder.
    fn read_note(
        &self,
        key: &str,
    ) -> io::Result<Option<Vec<u8>>> {
        return self.ops.read_note(key);
    }

    /// Replace one note whole in the app's own folder.
    fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        return self.ops.write_note(key, bytes);
    }

    /// Delete one note from the app's own folder.
    fn delete_note(
        &self,
        key: &str,
    ) -> io::Result<()> {
        return self.ops.delete_note(key);
    }

    /// Return the number this running copy holds in memory.
    fn writer_number(&self) -> u64 {
        return self.writer_number;
    }

    /// Persist a new number and keep it for later file names.
    fn take_new_writer_number(&mut self) -> io::Result<u64> {
        let number: u64 = self.ops.take_new_writer_number()?;
        self.writer_number = number;
        return Ok(number);
    }
}
