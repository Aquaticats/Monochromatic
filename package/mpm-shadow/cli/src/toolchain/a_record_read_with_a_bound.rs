//! What:
//! The bytes of one record file,
//! read whole only while the file is no larger than the bound its caller names,
//! and an answer that says so when it is larger.
//! Why:
//! Every record this crate reads again (`toolchain.lock.json`,
//! the launch record beside a launcher,
//! the record of postinstall links,
//! and the note a locked run leaves for the run that waits for it)
//! stands in a folder a person and another program can write,
//! and a read that followed a file growing as it is read would never end:
//! the wait a command spends there would be decided by another writer,
//! and a `install` that meets a growing record would hang instead of naming it.
//! So a read asks for one byte more than the bound,
//! and a file that answers it is refused with a sentence naming the bound instead of being read to its end.
//! A file the platform would block on (a named pipe,
//! a device) is refused before it is opened:
//! this module reads records,
//! and a record is an ordinary file.
//!
//! What a caller does with a refusal is its own decision:
//! the retirement of a launcher reads a record it cannot trust and retires nothing,
//! where the launcher a person starts prints the record it could not read and runs nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-record-read-with-a-bound.ts
//! export function theBytes(path: string, mostBytes: number): Uint8Array | undefined;  // throws when larger
//! export function theText(path: string, mostBytes: number): string | undefined;        // throws when larger
//! ```

/// Imports `File` and the metadata call that says what stands at a path.
use std::fs;
/// Imports `Read`,
/// the trait whose `take` is what bounds the read.
use std::io::Read;
/// Imports what this module uses from `std::path`.
use std::path::Path;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The bytes of the ordinary file at `path`,
/// or `None` when nothing stands there.
/// Why:
/// `None` is the answer a caller needs for the record an earlier run never wrote,
/// which is not a failure;
/// anything else the file system answers is a refusal that names the path and the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theBytes(path: string, mostBytes: number): Uint8Array | undefined
/// ```
pub(crate) fn the_bytes(
    path: &Path,
    most_bytes: u64,
) -> Result<Option<Vec<u8>>, String> {
    let metadata: fs::Metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(path)
            ));
        }
    };
    if !metadata.file_type().is_file() {
        return Err(format!(
            "{} is not an ordinary file, so this tool does not read it",
            shown_in_a_sentence(path)
        ));
    }
    let file: fs::File = match fs::File::open(path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot open {}: {error}",
                shown_in_a_sentence(path)
            ));
        }
    };
    // What: one byte more than the bound, so a file that reaches it answers whether it was larger.
    // Why: a read bounded at the bound alone cannot tell a file of exactly that size from a longer one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readAtMost(file, mostBytes + 1);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    let read: usize = match file
        .take(most_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
    {
        Ok(count) => count,
        Err(error) => {
            return Err(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(path)
            ));
        }
    };
    if read as u64 > most_bytes {
        return Err(format!(
            "{} is larger than the {most_bytes} bytes this tool reads of it, so it is not read",
            shown_in_a_sentence(path)
        ));
    }
    return Ok(Some(bytes));
}

/// What:
/// The text of the ordinary file at `path`,
/// or `None` when nothing stands there,
/// with a file that is not text refused by the sentence naming it.
/// Why:
/// The three records this crate reads are JSON text,
/// and a file whose bytes are not text is a file no reader below can decide anything from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theText(path: string, mostBytes: number): string | undefined
/// ```
pub(crate) fn the_text(
    path: &Path,
    most_bytes: u64,
) -> Result<Option<String>, String> {
    let bytes: Option<Vec<u8>> = the_bytes(path, most_bytes)?;
    return match bytes {
        Some(content) => match String::from_utf8(content) {
            Ok(text) => Ok(Some(text)),
            Err(_) => Err(format!(
                "{} does not hold text, so this tool does not read it",
                shown_in_a_sentence(path)
            )),
        },
        None => Ok(None),
    };
}
