//! What:
//!  A caller's index file read at a place,
//!  as `IndexBytes` asks for its bytes.
//! Why:
//!  The copy note opens both index files without reading either whole:
//!  each binary search asks for the header,
//!  the commit and the few place and path records it needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class FileIndexBytes implements IndexBytes { constructor(file: File, length: bigint) {} }
//! ```

/// What:
///  The crate's reader trait and the open and query calls over it.
/// Why:
///  A file reader implements the trait so the crate only demands exact ranges by position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openIndex, type FunctionCopy, type IndexBytes, type IndexedFile } from 'monochromatic-copied-functions';
/// ```
use monochromatic_copied_functions::{
    FunctionCopy,
    IndexBytes,
    IndexedFile,
    open_index,
};
/// What:
///  The file handle and its length as a 64-bit byte count.
///  `File` is the operating system's open file (its sibling `Vec<u8>` would hold every byte).
/// Why:
///  Reading by position needs a seekable handle,
///  and the index header checks its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileIndexBytes = { file: File; length: bigint };
/// ```
struct FileIndexBytes {
    /// The open index file.
    file: std::fs::File,
    /// The file's byte length at the moment it was opened.
    length: u64,
}
/// What:
///  The standard traits that read and seek an open file.
/// Why:
///  `read_exact` fills the exact range asked for,
///  and `seek` moves to its offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: file.read(buffer) and file.seek(offset).
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// What:
///  A borrowed filesystem path.
///  `Path` is the slice form (its sibling `PathBuf` owns one).
/// Why:
///  The index paths come from the caller as borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  The `IndexBytes` implementation over one open file.
/// Why:
///  Every crate read becomes one seek and one exact read,
///  never reading bytes the query did not ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements IndexBytes
/// ```
impl IndexBytes for FileIndexBytes {
    /// What:
    ///  Returns the file's length recorded when it was opened.
    /// Why:
    ///  The index header refuses a length that differs from the reader's answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// length(): bigint { return BigInt(this.length); }
    /// ```
    fn length(&self) -> u64 {
        return self.length;
    }

    /// What:
    ///  Seeks to `offset` and fills `destination` with exactly its length of bytes,
    ///  returning false when the seek or read fails.
    ///  `&mut self` lends the file so its cursor can move.
    /// Why:
    ///  The crate's readers ask for one small section at a time and treat a short read as damage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAt(offset, destination) { this.file.seek(Number(offset)); try { this.file.read(destination); return true; } catch { return false; } }
    /// ```
    fn read_at(
        &mut self,
        offset: u64,
        destination: &mut [u8],
    ) -> bool {
        if self.file.seek(SeekFrom::Start(offset)).is_err() {
            return false;
        }
        return self.file.read_exact(destination).is_ok();
    }
}

/// What:
///  The copies one index file names for `incoming`,
///  or nothing when the file is absent,
///  or the text of why the file could not be read.
///  `Result<Option<Vec<FunctionCopy>>, String>` is the query's answer or the unreadable reason.
/// Why:
///  A missing index is the ordinary state before the service keeps one,
///  while damaged,
///  unreadable or permission-refused bytes are written to the log and answer nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copies_in_index(path: Path, incoming: IndexedFile[]): { kind: 'missing' } | { kind: 'unreadable'; reason: string } | { kind: 'copies'; copies: FunctionCopy[] }
/// ```
pub(crate) fn copies_in_index(
    path: &Path,
    incoming: &[IndexedFile],
) -> Result<Option<Vec<FunctionCopy>>, String> {
    let metadata = match std::fs::metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let file = match std::fs::File::open(path) {
        Ok(opened) => opened,
        Err(error) => return Err(error.to_string()),
    };
    let reader = FileIndexBytes {
        file,
        length: metadata.len(),
    };
    let mut index = match open_index(reader) {
        Ok(opened) => opened,
        Err(error) => return Err(error.to_string()),
    };
    return match index.find_copies(incoming) {
        Ok(copies) => Ok(Some(copies)),
        Err(error) => Err(error.to_string()),
    };
}
