//! What:
//!  A caller's index file read at a place,
//!  as `IndexBytes` asks for its bytes.
//! Why:
//!  The copy note opens the repository's index file without reading it whole:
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
///  The plain-file opener that refuses a pipe,
///  a device,
///  a directory or a symbolic link without waiting.
/// Why:
///  An index another process can replace or point elsewhere must not hold the commit open,
///  and its type is taken from the open handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openPlainFile } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file;
/// What:
///  The largest file the program accepts.
/// Why:
///  A damaged or planted index larger than any file the program reads is refused before its bytes are read,
///  so it cannot make a commit wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_FIXED_BYTES } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::the_largest_fixed_file_the_wrapper_accepts::max_fixed_bytes::MAX_FIXED_BYTES;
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
///  The index path comes from the caller as a borrowed path.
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
///  The copies the one index file names for `incoming`,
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
    // What: `match` picks the opened plain file, or handles the operating system's refusal.
    // Why:  A missing file is the quiet state; every other refusal is a reason the caller logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let file; try { file = openPlainFile(path); } catch (error) { if (error.code === 'ENOENT') return { kind: 'missing' }; return { kind: 'unreadable', reason: String(error) }; }
    // ```
    let file = match open_plain_file(path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    // What: `match` reads the opened handle's own length, or returns why it could not be read.
    // Why:  The header checks this length against the file's actual byte count before any record is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata; try { metadata = file.statSync(); } catch (error) { return { kind: 'unreadable', reason: String(error) }; }
    // ```
    let metadata = match file.metadata() {
        Ok(found) => found,
        Err(error) => return Err(error.to_string()),
    };
    // What: `if` refuses a file past the program's fixed byte bound before opening its reader.
    // Why:  A planted or damaged index larger than any record the program reads cannot make the commit wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (metadata.size > MAX_FIXED_BYTES) return { kind: 'unreadable', reason: `the file is ${metadata.size} bytes, over the ${MAX_FIXED_BYTES} bytes bound` };
    // ```
    if metadata.len() > MAX_FIXED_BYTES as u64 {
        return Err(format!(
            "the file is {} bytes, over the {MAX_FIXED_BYTES} bytes bound",
            metadata.len()
        ));
    }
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
