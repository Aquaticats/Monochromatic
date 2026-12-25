//! The two small interfaces the shared cache logic reaches the outside through.
//!
//! What:
//! `CacheFolder` does the record-file operations the cache folder allows,
//! and `AppFolder` keeps the notes and writer number in the app's own folder.
//! Why:
//! desktop uses paths and a held OS lock,
//! Android uses folder grants and file descriptors,
//! so the shared logic names only operations both can perform.

/// Import the file trait the record format reads and writes through.
use crate::appended_records::RecordFile;
/// Import the I/O result type every operation returns.
use std::io;
/// Import the borrowed file-name type because Android names are plain strings.
use std::ffi::OsStr;
/// Import the entry shape a folder lists.
use super::types::CacheFileEntry;

/// What:
/// `pub trait CacheFolder` is the small set of operations one hidden cache folder offers.
/// Why:
/// the shared logic creates files,
/// appends records,
/// reads records and deletes old files without ever holding a path.
///
/// `Send + Sync` means a folder may be handed to and asked from two threads at once,
/// which opening does to read its two own files side by side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CacheFolder {
///   list(): CacheFileEntry[];
///   openForRead(name: string): RecordFile;
///   openForAppend(name: string): RecordFile;
///   createNewFile(finalName: string, forceFolder: boolean, write: (file: RecordFile) => void): void;
///   delete(name: string): void;
/// }
/// ```
pub trait CacheFolder: Send + Sync {
    /// What:
    /// `fn list(&self) -> io::Result<Vec<CacheFileEntry>>` lists the folder's names,
    /// sizes and times.
    /// Why:
    /// opening and taking over decide by these three facts before opening any file.
    fn list(&self) -> io::Result<Vec<CacheFileEntry>>;

    /// What:
    /// `fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>>` opens one file read-only.
    /// Why:
    /// the reader needs only an open handle for the moment of reading.
    fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>>;

    /// What:
    /// `fn open_for_append(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>>` opens an existing file for adding records.
    /// Why:
    /// the appended format writes at the end and forces the handle before closing it.
    fn open_for_append(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>>;

    /// What:
    /// `fn create_new_file(&self, final_name: &OsStr, force_folder: bool, write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>) -> io::Result<()>`
    /// writes a complete new file under a temporary name and gives it `final_name`,
    /// which nobody uses yet.
    /// Why:
    /// Android cannot replace a name in one step,
    /// so both apps write under a temporary ignored name,
    /// let `write` force a file to disk where it must be,
    /// then rename it to an unused numbered name.
    /// `force_folder` says that an older file is deleted next,
    /// so the new name must be on the disk before that:
    /// a drive without a journal (FAT,
    /// exFAT) may keep the deletion and lose the rename.
    fn create_new_file(
        &self,
        final_name: &OsStr,
        force_folder: bool,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()>;

    /// What:
    /// `fn delete(&self, name: &OsStr) -> io::Result<()>` removes one old file from the folder.
    /// Why:
    /// an older numbered file is deleted only after the new one was written and read back.
    fn delete(&self, name: &OsStr) -> io::Result<()>;
}

/// What:
/// `pub trait AppFolder` keeps the app's own notes and installation writer number.
/// Why:
/// notes such as the last write position and the last taken-over foreign file belong in the app's private folder,
/// not in the shared music folder,
/// and Android stores them as private files while desktop uses its config folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AppFolder {
///   readNote(key: string): Uint8Array | undefined;
///   writeNote(key: string, bytes: Uint8Array): void;
///   deleteNote(key: string): void;
///   writerNumber(): bigint;
///   takeNewWriterNumber(): bigint;
/// }
/// ```
pub trait AppFolder: Send {
    /// What:
    /// `fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>>` reads a note by key.
    /// Why:
    /// the shared logic keeps write positions and takeover marks here across launches.
    fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>>;

    /// What:
    /// `fn write_note(&self, key: &str, bytes: &[u8]) -> io::Result<()>` replaces one note whole.
    /// Why:
    /// a killed process sees either the old note or the new one,
    /// never half of one.
    fn write_note(&self, key: &str, bytes: &[u8]) -> io::Result<()>;

    /// What:
    /// `fn delete_note(&self, key: &str) -> io::Result<()>` removes one note.
    /// Why:
    /// a completed write clears its pending note.
    fn delete_note(&self, key: &str) -> io::Result<()>;

    /// What:
    /// `fn writer_number(&self) -> u64` returns the number this running copy currently holds.
    /// Why:
    /// every own cache file and every own note name carries that number.
    fn writer_number(&self) -> u64;

    /// What:
    /// `fn take_new_writer_number(&mut self) -> io::Result<u64>` takes a second number when an own file is not ours.
    /// Why:
    /// the old file then belongs to another device,
    /// and this copy writes new numbered files without mixing records.
    fn take_new_writer_number(&mut self) -> io::Result<u64>;
}
