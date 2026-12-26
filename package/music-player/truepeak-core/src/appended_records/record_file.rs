//! The small file surface the appended-record format reads and writes through.
//!
//! What:
//! `RecordFile` is the handful of positioned file operations the format needs,
//! implemented by a real `std::fs::File` and by an in-memory file in tests.
//! Why:
//! one format then works on desktop paths and on Android file descriptors
//! and is tested without real files,
//! while the writer still forces every new file to disk and reads it back.

/// Imports the I/O result and error types that every operation returns.
use std::io;

/// What:
/// `pub trait RecordFile` is a file that supports positioned reads and writes,
/// its length,
/// truncation and a forced sync.
/// Why:
/// the format never needs a path or a cursor,
/// so this trait is the whole file surface the format depends on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RecordFile {
///   len(): bigint;
///   readExactAt(buf: Uint8Array, offset: bigint): void;
///   writeAllAt(bytes: Uint8Array, offset: bigint): void;
///   setLen(length: bigint): void;
///   syncAll(): void;
/// }
/// ```
pub trait RecordFile {
    /// What:
    /// `fn len(&self) -> io::Result<u64>` reads the file's current byte length.
    /// Why:
    /// bounds checks and append offsets start from the exact length.
    fn len(&self) -> io::Result<u64>;

    /// What:
    /// `fn is_empty(&self) -> io::Result<bool>` says whether the file has no bytes.
    /// Why:
    /// it is the companion test clippy expects beside `len`.
    fn is_empty(&self) -> io::Result<bool> {
        return Ok(self.len()? == 0);
    }

    /// What:
    /// `fn read_exact_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<()>` fills `buffer` from `offset`.
    /// Why:
    /// the reader scans with positioned reads and never moves a shared cursor.
    fn read_exact_at(
        &self,
        buffer: &mut [u8],
        offset: u64,
    ) -> io::Result<()>;

    /// What:
    /// `fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()>` writes every byte at `offset`.
    /// Why:
    /// appends and new files share one positioned write without depending on a cursor.
    fn write_all_at(
        &self,
        bytes: &[u8],
        offset: u64,
    ) -> io::Result<()>;

    /// What:
    /// `fn set_len(&self, length: u64) -> io::Result<()>` truncates or extends the file to `length` bytes.
    /// Why:
    /// a new file is emptied before its header and records are written.
    fn set_len(
        &self,
        length: u64,
    ) -> io::Result<()>;

    /// What:
    /// `fn sync_all(&self) -> io::Result<()>` forces the file's bytes to the storage device.
    /// Why:
    /// a write counts only after this returns success;
    /// on a full card this is where the failure appears.
    fn sync_all(&self) -> io::Result<()>;
}

/// What:
/// `impl RecordFile for std::fs::File` connects a real operating-system file to the format.
/// Why:
/// both apps hand the format an open descriptor;
/// desktop paths and Android descriptors both become a `File`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's FileHandle implements RecordFile directly.
/// ```
impl RecordFile for std::fs::File {
    /// What:
    /// `fn len` reads the metadata length of the open file.
    /// Why:
    /// the format's bounds checks use the descriptor's own length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return (await file.stat()).size;
    /// ```
    fn len(&self) -> io::Result<u64> {
        return Ok(self.metadata()?.len());
    }

    /// What:
    /// `fn read_exact_at` delegates to the shared cross-platform positioned read.
    /// Why:
    /// Unix and Windows use their own system call behind that helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readExactAt(file, buffer, offset);
    /// ```
    fn read_exact_at(
        &self,
        buffer: &mut [u8],
        offset: u64,
    ) -> io::Result<()> {
        return crate::cache_store::read_exact_at(self, buffer, offset);
    }

    /// What:
    /// `fn write_all_at` delegates to the module's positioned write helper.
    /// Why:
    /// a short positioned write is retried until every byte lands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await writeAllAt(file, bytes, offset);
    /// ```
    fn write_all_at(
        &self,
        bytes: &[u8],
        offset: u64,
    ) -> io::Result<()> {
        return super::file_io::write_all_at(self, bytes, offset);
    }

    /// What:
    /// `fn set_len` truncates or extends the real file.
    /// Why:
    /// writing a file anew empties any previous bytes first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await file.truncate(length);
    /// ```
    fn set_len(
        &self,
        length: u64,
    ) -> io::Result<()> {
        return self.set_len(length);
    }

    /// What:
    /// `fn sync_all` asks the operating system to flush the file to disk.
    /// Why:
    /// success is the evidence that a write counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await file.sync();
    /// ```
    fn sync_all(&self) -> io::Result<()> {
        return std::fs::File::sync_all(self);
    }
}
