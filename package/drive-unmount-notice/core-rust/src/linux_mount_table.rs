//! Finds the mount point that holds a path,
//! from the text of `/proc/self/mountinfo`.
//! Reading that file opens nothing on any drive.

/// Import the views of text and paths as raw bytes.
/// What:
///     `OsStrExt` and `OsStringExt` add "read as bytes" and "build from bytes" to Linux text types.
/// Why:
///     A Linux path is any bytes,
/// not necessarily UTF-8 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStringExt;
/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed file path;
/// `PathBuf` owns one.
/// Why:
///     Prefix tests must respect folder boundaries,
/// which these types do and text does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The byte that `\\ooo` at the start of `rest` stands for,
/// if `rest` starts with such an escape.
fn escaped_byte(rest: &[u8]) -> Option<u8> {
    // What: `?` returns "nothing" at once. `from_utf8` reads bytes as text, `from_str_radix(.., 8)` as octal;
    // `ok()` drops the error detail.
    // Why: anything else is an ordinary byte.
    if rest.first() != Some(&b'\\') {
        return None;
    }
    let digits = std::str::from_utf8(rest.get(1..4)?).ok()?;
    return u8::from_str_radix(digits, 8).ok();
}

/// Whether the byte ends a line.
fn is_newline(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// Whether the byte separates two fields of a line.
fn is_space(byte: &u8) -> bool {
    return *byte == b' ';
}

/// Undo the `\040` escapes the kernel writes for space,
/// tab,
/// newline and backslash.
/// What:
///     `&[u8]` is a borrowed run of bytes (`u8` is one byte;
/// sibling `Vec<u8>` owns them).
/// Why:
///     A drive label with a space is mounted on a folder with a space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unescape(field: Uint8Array): Uint8Array
/// ```
fn unescape(field: &[u8]) -> Vec<u8> {
    // What: `Vec::with_capacity` is an empty growable array with room set aside.
    // Why: the result is never longer than the input.
    let mut plain = Vec::with_capacity(field.len());
    // What: `usize` is the unsigned integer used for positions (not `u32`).
    // Why: it indexes the bytes.
    let mut at: usize = 0;
    while at < field.len() {
        // What: `escaped_byte` gives the byte an escape at this place stands for, or nothing.
        // Why: only a backslash followed by three octal digits is an escape.
        let escaped = escaped_byte(&field[at..]);
        // What: `if let Some(byte)` runs the first block when there is a value.
        // Why: an escape stands for one byte and takes four.
        if let Some(byte) = escaped {
            plain.push(byte);
            at += 4;
        } else {
            plain.push(field[at]);
            at += 1;
        }
    }
    return plain;
}

/// The mount point of the filesystem that holds `path`,
/// which must be absolute and free of links.
/// What:
///     `table` is the whole text of `mountinfo` as bytes.
///     `Option<PathBuf>` is a path or nothing.
/// Why:
///     The longest mount point above the path is the drive that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointOf(table: Uint8Array, path: string): string | undefined
/// ```
pub(crate) fn mount_point_of(
    table: &[u8],
    path: &Path,
) -> Option<PathBuf> {
    // What: `Option<PathBuf>` starts as `None`, "nothing found yet".
    // Why: each line may improve it.
    let mut best: Option<PathBuf> = None;
    // What: `split` cuts the bytes at every newline (`b'\n'` is that one byte).
    // Why: one mount per line.
    for line in table.split(is_newline) {
        // What: `nth(4)` is the fifth piece, or nothing on a short line.
        // Why: the fifth field of `mountinfo` is the mount point.
        let Some(field) = line.split(is_space).nth(4) else {
            continue;
        };
        // What: `from_vec` turns the bytes into an owned OS text, `into()` into a path.
        // Why: `starts_with` on paths compares whole folder names.
        let mount_point: PathBuf = std::ffi::OsString::from_vec(unescape(field)).into();
        // What: `match` gives zero with nothing found yet, else the length of what was found.
        // Why: `>=` lets a later mount over the same folder win, as it does in the kernel.
        let longest = match &best {
            Some(found) => found.as_os_str().len(),
            None => 0,
        };
        if path.starts_with(&mount_point) && mount_point.as_os_str().len() >= longest {
            best = Some(mount_point);
        }
    }
    return best;
}
