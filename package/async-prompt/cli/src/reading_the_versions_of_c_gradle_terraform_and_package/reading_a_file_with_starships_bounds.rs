//! What:
//! Reads a manifest or properties file with the precautions Starship 1.28.0's `utils::read_file` takes:
//! opening without blocking on a pipe,
//! accepting only a regular file,
//! refusing a file over 100 MiB,
//! and bounding the read to one byte past that limit.
//! Why:
//! A prompt reads files in a folder a person may share with other programs,
//! and a named pipe or a file that grows must not hold the prompt open without a result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readAFileWithStarshipsBounds(path: string): string;
//! ```

/// Import the file module.
/// What:
/// `fs` is the standard library's file module,
/// which holds `metadata` and `File`;
/// its siblings are the `std::fs` types imported on their own below.
/// Why:
/// The read and the executable check both ask the file system for metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs;
/// Import the file opening options.
/// What:
/// `OpenOptions` describes how to open a file,
/// such as the nonblocking flag;
/// its sibling `File::open` takes no flags.
/// Why:
/// Opening a named pipe must not wait,
/// so the read passes `O_NONBLOCK` through `OpenOptions`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;

/// Import the input/output error type and kind.
/// What:
/// `Error` is a failed input/output operation with its reason,
/// and `ErrorKind` classifies that reason.
/// Why:
/// A missing Terraform environment file is told apart from an unreadable one by `ErrorKind::NotFound`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: errors carry `code`.
/// ```
use std::io::{
    Error,
    ErrorKind,
    Read,
};

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Reading only looks at the path,
/// so a borrowed path is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the Unix file opening extension trait.
/// What:
/// `OpenOptionsExt` adds `custom_flags` to `OpenOptions`,
/// letting a Unix open pass flags the standard library does not name.
/// It lives under `std::os::unix` because Windows opens files with other options.
/// Why:
/// Starship opens with `O_NONBLOCK` so a named pipe cannot block the open itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// // `constants.O_NONBLOCK` is passed with the open flags.
/// ```
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

/// Import the non-blocking open flag.
/// What:
/// `rustix` is a thin library over the operating system's system calls.
/// `fs::OFlags::NONBLOCK` names the flag that makes opening a pipe return at once.
/// Why:
/// The numeric flag belongs to the operating system,
/// so the library that already ships the constant names it instead of a bare number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// // `constants.O_NONBLOCK`.
/// ```
#[cfg(unix)]
use rustix::fs::OFlags;

/// What:
/// The largest file Starship's `utils::read_file` will read,
/// 100 MiB,
/// from Starship v1.28.0 `src/utils/mod.rs:46`.
/// Why:
/// The same bound keeps a manifest that is unexpectedly large from delaying the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_FILE_SIZE = 100 * 1024 * 1024;
/// ```
const LARGEST_FILE_STARSHP_WILL_READ: u64 = 100 * 1024 * 1024;

/// What:
/// The permission bits that mark a Unix file executable,
/// the union of the owner,
///
/// group and other execute bits (`0o111`).
/// Why:
/// A candidate program is checked through this mask,
/// as Starship's program lookup does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE_MASK = 0o111;
/// ```
#[cfg(unix)]
const EXECUTABLE_MODE_MASK: u32 = 0o111;

/// What:
/// Reads one file as a whole text with Starship's file precautions.
/// `Result<String, Error>` is either the owned text or the reason it could not be read;
/// its siblings are `Option<String>`,
/// which loses the reason,
/// and a plain `String`,
/// which cannot say "could not be read".
/// Why:
/// Terraform's workspace tells a missing environment file apart from any other read failure by the error kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAFileWithStarshipsBounds(path: string): string
/// ```
pub fn read_a_file_with_starships_bounds(path: &Path) -> Result<String, Error> {
    // What:
    // `OpenOptions::new()` builds a blank description of an open;
    // `.read(true)` asks to read the file.
    // Why:
    // We open the file ourselves so an open cannot block on a pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { flags: constants.O_RDONLY };
    // ```
    let mut open_options = OpenOptions::new();
    open_options.read(true);
    // What:
    // The `#[cfg(unix)]` block adds the non-blocking open flag on Unix systems.
    // Why:
    // Without `O_NONBLOCK`, opening a named pipe for reading waits for a writer forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // options.flags |= constants.O_NONBLOCK;
    // ```
    #[cfg(unix)]
    {
        // What:
        // `.bits()` reads `OFlags::NONBLOCK` as an unsigned integer,
        // and `as i32` gives the signed integer `custom_flags` expects.
        // Why:
        // The flag's numeric value is the operating system's own constant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // options.flags |= constants.O_NONBLOCK;
        // ```
        open_options.custom_flags(OFlags::NONBLOCK.bits() as i32);
    }
    // What:
    // `.open(path)` returns `Result<File, Error>`,
    // and `?` returns the error to the caller when opening fails.
    // Why:
    // A missing or unreadable file is an ordinary result here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(path, options.flags);
    // ```
    let file = open_options.open(path)?;
    // What:
    // `.metadata()` asks the file system for the opened file's type and length.
    // Why:
    // Starship refuses a folder, pipe or device and any file past its size bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fstatSync(file);
    // ```
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        // What:
        // `Error::new` and `ErrorKind::InvalidData` build the same failure Starship returns for a non-file.
        // Why:
        // The caller sees a read that failed,
        // never the text of a folder or pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${path} is not a file`);
        // ```
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("{path:?} is not a file"),
        ));
    }
    if metadata.len() > LARGEST_FILE_STARSHP_WILL_READ {
        // What:
        // `ErrorKind::InvalidData` carries the same "too large" refusal as Starship's reader.
        // Why:
        // A huge manifest is refused before any byte is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${path} is too large`);
        // ```
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("{path:?} is too large"),
        ));
    }
    // What:
    // `String::new()` creates an empty growable text buffer.
    // Its sibling `&str` cannot grow as bytes arrive.
    // Why:
    // `read_to_string` fills it with the file's UTF-8 text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text = String::new();
    // What:
    // `.take(limit)` borrows the file through a reader that yields at most `limit` bytes,
    // and `.read_to_string(&mut text)` reads all of that into the buffer.
    // Why:
    // Reading one byte past the bound detects a file that grew after the length check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(file).subarray(0, MAX_FILE_SIZE + 1);
    // ```
    let read_result = file
        .take(LARGEST_FILE_STARSHP_WILL_READ + 1)
        .read_to_string(&mut text);
    // What:
    // `match` on the read result handles success and failure.
    // Why:
    // Only a read that stayed within the bound and was valid UTF-8 returns text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length > MAX_FILE_SIZE) throw new Error(`${path} is too large`);
    // ```
    return match read_result {
        // What:
        // `Ok(read_bytes)` gives the count read;
        // the guard treats a count past the bound as too large.
        // Why:
        // A file that grew while being read cannot slip past the bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (readBytes > MAX_FILE_SIZE) return error;
        // ```
        Ok(read_bytes) if read_bytes as u64 > LARGEST_FILE_STARSHP_WILL_READ => Err(Error::new(
            ErrorKind::InvalidData,
            format!("{path:?} is too large"),
        )),
        // What:
        // `Ok(_)` with a count within the bound returns the owned text.
        // Why:
        // The file's contents are the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        Ok(_) => Ok(text),
        // What:
        // `Err(error)` returns the read's own failure,
        // which may be invalid UTF-8, a permission problem or an input/output error.
        // Why:
        // The caller's read failed for that reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        Err(error) => Err(error),
    };
}

/// What:
/// Reads a whole text from a file,
/// returning the standard library's error for any failure.
/// Why:
/// This thin wrapper gives callers that do not need the error kind a shorter name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFile(path: string): string | undefined;
/// ```
pub fn read_a_file(path: &Path) -> Option<String> {
    // What:
    // `.ok()` turns the `Result` into `Option`, dropping the error;
    // the `?` is not needed because this is the tail expression turned into a return.
    // Why:
    // A missing or unreadable file contributes no value to most callers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return readFileSync(path, 'utf8'); } catch { return undefined; }
    // ```
    return read_a_file_with_starships_bounds(path).ok();
}

/// What:
/// Says whether a path is a file someone may execute on Unix.
/// Why:
/// A candidate program on `PATH` must be a regular file with an execute bit,
/// as Starship's `which` lookup requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean;
/// ```
#[cfg(unix)]
pub fn is_executable_file(path: &Path) -> bool {
    // What:
    // `fs::metadata(path)` follows links and returns `Result<Metadata, Error>`;
    // the `match` keeps metadata or returns `false` for a missing path.
    // Why:
    // A `PATH` entry that does not exist is not a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata;
    // try { metadata = statSync(path); } catch { return false; }
    // ```
    let metadata: fs::Metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(_error) => return false,
    };
    if !metadata.is_file() {
        return false;
    }
    /// What:
    /// Imports the permission extension trait,
    /// which adds `.mode()` to a file's permissions.
    /// Why:
    /// Only the Unix branch needs the mode bits to ask whether a `PATH` entry is executable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: statSync(path).mode holds the permission bits.
    /// ```
    use std::os::unix::fs::PermissionsExt;
    // What:
    // `.permissions().mode()` reads the full mode as `u32`;
    // `mode & EXECUTABLE_MODE_MASK != 0` asks whether any execute bit is set.
    // Why:
    // A program on `PATH` must be executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (metadata.mode & 0o111) !== 0;
    // ```
    let mode: u32 = metadata.permissions().mode();
    return mode & EXECUTABLE_MODE_MASK != 0;
}

/// What:
/// Says whether a path is a regular file on a system without Unix execute bits.
/// Why:
/// The Windows build still compiles this check,
/// where a file's extension decides whether it is a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean;
/// ```
#[cfg(not(unix))]
pub fn is_executable_file(path: &Path) -> bool {
    // What:
    // `.is_file()` asks whether the path is a regular file.
    // Why:
    // Windows has no execute bit to check from the standard library here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return statSync(path).isFile();
    // ```
    return path.is_file();
}
