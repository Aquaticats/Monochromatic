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

/// The "value of any type" trait the carried exception hides behind.
use std::any::Any;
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

/// Error code from Kotlin for a missing opened or cache folder.
pub(crate) const ERROR_MISSING_FOLDER: i32 = 1;
/// Error code from Kotlin for a missing cache file.
pub(crate) const ERROR_MISSING_FILE: i32 = 2;
/// Error code from Kotlin for a provider that offers no file creation.
pub(crate) const ERROR_CREATE_UNSUPPORTED: i32 = 3;
/// Error code from Kotlin for a write the provider refused.
pub(crate) const ERROR_REFUSED_WRITE: i32 = 4;
/// Error code from Kotlin for a full card or exceeded quota.
pub(crate) const ERROR_FULL_CARD: i32 = 5;
/// Error code from Kotlin for a provider that renamed a file.
pub(crate) const ERROR_RENAMED_FILE: i32 = 6;
/// Error code from Kotlin for a rename target that already exists.
pub(crate) const ERROR_ALREADY_EXISTS: i32 = 7;
/// Error code from Kotlin for an unsafe note key.
pub(crate) const ERROR_INVALID_KEY: i32 = 8;

/// The exception object Kotlin caught.
/// `dyn Any` hides its type,
/// so the host tests need no Java to carry one;
/// on Android it is a global reference to a `Throwable`.
pub(crate) type CaughtException = Arc<dyn Any + Send + Sync>;

/// What travels inside an I/O error that came from a Kotlin call,
/// through the shared library and out to the answer.
pub(crate) struct ProviderFailure {
    /// The result code Kotlin returned.
    pub(crate) code: i32,
    /// The exception Kotlin caught,
    /// when the call failed by one.
    pub(crate) exception: Option<CaughtException>,
    /// What happened,
    /// in words.
    message: &'static str,
}

/// An error must be printable;
/// this writes the code and words,
/// never the exception's text,
/// which may hold folder names.
impl std::fmt::Debug for ProviderFailure {
    /// Print for logs.
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(out, "{} (code {})", self.message, self.code);
    }
}

/// The message form of the same.
impl std::fmt::Display for ProviderFailure {
    /// Print for messages.
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return out.write_str(self.message);
    }
}

/// Mark the type as an error so an I/O error can hold it.
impl std::error::Error for ProviderFailure {}

/// Turn one Kotlin error code into an I/O error with a distinct kind a later notice can inspect.
#[cfg(test)]
pub(crate) fn error_from_code(code: i32) -> io::Error {
    return error_with_exception(code, None);
}

/// The same,
/// keeping the exception Kotlin caught.
pub(crate) fn error_with_exception(
    code: i32,
    exception: Option<CaughtException>,
) -> io::Error {
    let (kind, message): (io::ErrorKind, &'static str) = match code {
        ERROR_MISSING_FOLDER | ERROR_MISSING_FILE => (
            io::ErrorKind::NotFound,
            "the music folder or cache file is gone",
        ),
        ERROR_CREATE_UNSUPPORTED => (
            io::ErrorKind::Unsupported,
            "the folder provider offers no file creation",
        ),
        ERROR_REFUSED_WRITE => (
            io::ErrorKind::PermissionDenied,
            "the folder refused the write",
        ),
        ERROR_FULL_CARD => (io::ErrorKind::StorageFull, "the storage card is full"),
        ERROR_RENAMED_FILE => (
            io::ErrorKind::Other,
            "the provider gave the file another name than asked",
        ),
        ERROR_ALREADY_EXISTS => (
            io::ErrorKind::AlreadyExists,
            "the file name is already used",
        ),
        ERROR_INVALID_KEY => (io::ErrorKind::InvalidInput, "the note key is not valid"),
        _ => (io::ErrorKind::Other, "the music folder operation failed"),
    };
    return io::Error::new(
        kind,
        ProviderFailure {
            code,
            exception,
            message,
        },
    );
}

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

/// One access mode an `AndroidRecordFile` reopens its descriptor for.
#[derive(Clone, Copy)]
enum RecordAccess {
    /// Read-only access.
    Read,
    /// Read-write access for appending records.
    Append,
}

/// A record file that opens a descriptor for one positioned read or write and closes it before returning.
pub(crate) struct AndroidRecordFile {
    /// Low-level folder operations that open the descriptor.
    ops: Arc<dyn FolderOps>,
    /// Exact file name inside the cache folder.
    name: String,
    /// Whether each operation opens read-only or read-write.
    access: RecordAccess,
}

/// Methods of this implementation.
impl AndroidRecordFile {
    /// Open one fresh short-lived handle for this record file's access mode.
    fn handle(&self) -> io::Result<Box<dyn RecordFile>> {
        return match self.access {
            RecordAccess::Read => self.ops.open_read_handle(&self.name),
            RecordAccess::Append => self.ops.open_append_handle(&self.name),
        };
    }
}

/// Methods of this implementation.
impl RecordFile for AndroidRecordFile {
    /// Read the file length through one short-lived descriptor.
    fn len(&self) -> io::Result<u64> {
        let handle: Box<dyn RecordFile> = self.handle()?;
        return handle.len();
    }

    /// Fill the buffer through one short-lived descriptor and close it afterward.
    fn read_exact_at(
        &self,
        buffer: &mut [u8],
        offset: u64,
    ) -> io::Result<()> {
        let handle: Box<dyn RecordFile> = self.handle()?;
        return handle.read_exact_at(buffer, offset);
    }

    /// Write bytes through one short-lived descriptor and close it afterward.
    fn write_all_at(
        &self,
        bytes: &[u8],
        offset: u64,
    ) -> io::Result<()> {
        let handle: Box<dyn RecordFile> = self.handle()?;
        return handle.write_all_at(bytes, offset);
    }

    /// Resize the file through one short-lived descriptor.
    fn set_len(
        &self,
        length: u64,
    ) -> io::Result<()> {
        let handle: Box<dyn RecordFile> = self.handle()?;
        return handle.set_len(length);
    }

    /// Force the file to storage through one short-lived descriptor.
    /// The shared logic asks this for facts files alone:
    /// on a full card every write succeeds and only this fails,
    /// and a file written anew is followed by the deletion of the older one.
    fn sync_all(&self) -> io::Result<()> {
        let handle: Box<dyn RecordFile> = self.handle()?;
        return handle.sync_all();
    }
}

/// Cache folder implementation whose descriptors live only for one call.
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

    /// Verify the file exists now,
    /// then return a handle that reopens per read.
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
        // What: Open and immediately drop one descriptor so a missing file fails here as the trait expects.
        // Why: The returned record file keeps no descriptor open while the card could be pulled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // openHandle(name).close();
        // ```
        let probe: Box<dyn RecordFile> = self.ops.open_read_handle(text)?;
        drop(probe);
        return Ok(Box::new(AndroidRecordFile {
            ops: Arc::clone(&self.ops),
            name: text.to_owned(),
            access: RecordAccess::Read,
        }));
    }

    /// Verify the file exists now,
    /// then return a handle that reopens per write.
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
        let probe: Box<dyn RecordFile> = self.ops.open_append_handle(text)?;
        drop(probe);
        return Ok(Box::new(AndroidRecordFile {
            ops: Arc::clone(&self.ops),
            name: text.to_owned(),
            access: RecordAccess::Append,
        }));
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
