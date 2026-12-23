//! What:
//! Reads a small text file the way Starship's `read_file` does:
//! opened so a named pipe cannot block it,
//! required to be a regular file,
//! and limited to a size bound.
//! Why:
//! Starship reads rustup's `settings.toml`,
//! toolchain files and installed toolchain manual pages
//! through its bounded `read_file` (`src/utils/mod.rs:48-104`),
//! and a prompt must not hang on a named pipe or a huge file where it reads files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readSmallFile(path: string): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs::OpenOptions` opens a file with chosen flags,
/// and `fs::File` reads its bytes.
/// Why:
/// The reader opens the path once and reads from that same open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readFileSync, statSync } from 'node:fs';
/// ```
use std::fs::{
    File,
    OpenOptions,
};

/// Import the Unix open-options extension.
/// What:
/// `OpenOptionsExt` adds `custom_flags` to `OpenOptions` on Unix.
/// Why:
/// The opening must pass `O_NONBLOCK` so a named pipe does not wait for a writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// // O_NONBLOCK is available as constants.O_NONBLOCK.
/// ```
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

/// Import the read trait.
/// What:
/// `Read` adds `.read_to_string` and `.take` to a file.
/// Why:
/// The reader reads a bounded number of bytes as UTF-8 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.readFileSync reads a whole file as a string.
/// ```
use std::io::Read;

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The reader only borrows the path it opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the non-blocking open flag.
/// What:
/// `OFlags::NONBLOCK` is the Unix open flag that makes opening a named pipe return without a writer.
/// Why:
/// The file is a path another program controls,
/// and a named pipe there must not hang the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // constants.O_NONBLOCK
/// ```
#[cfg(unix)]
use rustix::fs::OFlags;

/// The largest file Starship's `read_file` reads.
/// It is Starship 1.28.0's own `MAX_FILE_SIZE` (`src/utils/mod.rs:45`).
const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;

/// What:
/// Reads one bounded text file without blocking on a named pipe.
/// Why:
/// Starship's settings,
/// toolchain files and manual pages all go through this check,
/// and a file the prompt controls must not hang it or exhaust memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSmallFile(path: string): string | undefined {
///   let fd;
///   try {
///     fd = openSync(path, constants.O_RDONLY | constants.O_NONBLOCK);
///     const metadata = fstatSync(fd);
///     if (!metadata.isFile() || metadata.size > MAX_FILE_SIZE) return undefined;
///   } catch { return undefined; }
///   try { return readFileSync(fd, 'utf8'); } catch { return undefined; }
/// }
/// ```
pub(crate) fn read_small_file(path: &Path) -> Option<String> {
    // What:
    // `OpenOptions::new().read(true)` makes a read-only open description,
    // and `.custom_flags(OFlags::NONBLOCK.bits() as i32)` adds `O_NONBLOCK`.
    // Why:
    // A named pipe at the path would otherwise wait for a writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = openSync(path, constants.O_RDONLY | constants.O_NONBLOCK);
    // ```
    let mut options: OpenOptions = OpenOptions::new();
    options.read(true);
    // What:
    // On Unix `.custom_flags(OFlags::NONBLOCK.bits() as i32)` adds `O_NONBLOCK` to the open;
    // Windows opens the file without that Unix flag.
    // Why:
    // A named pipe at the path would otherwise wait for a writer on Unix,
    // while Windows has no `O_NONBLOCK` flag on its open options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform !== 'win32') options.flags |= constants.O_NONBLOCK;
    // ```
    #[cfg(unix)]
    options.custom_flags(OFlags::NONBLOCK.bits() as i32);
    // What:
    // `.open(path)` returns the opened file or an error; `.ok()?` answers `None` on failure.
    // Why:
    // A missing or unreadable file is no text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = tryOpen(path);
    // if (file === undefined) return undefined;
    // ```
    let file: File = options.open(path).ok()?;
    // What:
    // `.metadata()` reads the open file's metadata, and `.ok()?` refuses on failure.
    // Why:
    // The check reads the type and size of the same open file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fstatSync(file);
    // ```
    let metadata = file.metadata().ok()?;
    // What:
    // `.is_file()` rejects folders and pipes; `metadata.len() > MAX_FILE_SIZE` rejects large files.
    // Why:
    // Starship's reader only accepts regular files no larger than its own bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isFile() || metadata.size > MAX_FILE_SIZE) return undefined;
    // ```
    if !metadata.is_file() || metadata.len() > MAX_FILE_SIZE {
        return None;
    }
    // What:
    // `String::new()` makes an empty growable text buffer.
    // Why:
    // `read_to_string` fills it with the file's UTF-8 bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // What:
    // `.take(MAX_FILE_SIZE + 1)` limits the bytes read to one past the bound.
    // `read_to_string(&mut text)` reads them and returns the byte count or an error;
    // `if read_byte_count as u64 > MAX_FILE_SIZE` rejects a file that grew past the bound.
    // Why:
    // A file that grows after its metadata was read still cannot be read without limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = readFileSync(file, 'utf8');
    // if (Buffer.byteLength(read) > MAX_FILE_SIZE) return undefined;
    // ```
    let mut limited_reader = file.take(MAX_FILE_SIZE + 1);
    let read_byte_count = limited_reader.read_to_string(&mut text).ok()?;
    if read_byte_count as u64 > MAX_FILE_SIZE {
        return None;
    }
    // What:
    // `Some(text)` wraps the read UTF-8 text as the answer.
    // Why:
    // The caller receives the whole file text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return Some(text);
}
