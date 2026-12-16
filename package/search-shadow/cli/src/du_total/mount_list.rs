//! What:
//! Reads the process's own mount list from `/proc/self/mountinfo`
//! and decodes the octal escapes the kernel writes in a mount point path.
//! Why:
//! It finds every file-system root below an operand without walking a folder,
//! and asks the system rather than naming any path or file-system type of a workstation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mount-list.ts
//! export function readsMountPoints(): string[] { ... }
//! ```

/// Imports `OsStringExt`,
/// the trait that builds an owned operating-system text from raw bytes,
/// so a mount point whose label is not valid UTF-8 is kept exactly.
use std::os::unix::ffi::OsStringExt;

/// Imports the file-system module for reading the mount list.
use std::fs;

/// Imports `io` for the error type the system reader answers with.
use std::io;

/// Imports the owned path type for a decoded mount point.
use std::path::PathBuf;

/// What:
/// `pub(crate) fn decode_mount_path(field: &str) -> PathBuf` decodes the octal escapes the kernel writes in a mount point
/// (`\040` for a space, `\011` for a tab, `\012` for a newline and `\134` for a backslash).
/// Why:
/// A folder whose name holds a space or another of those bytes is one mount point,
/// and comparing the escaped text to a real path would never match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeMountPath(field: string): string {
///   const bytes: number[] = [];
///   for (let i = 0; i < field.length; i++) {
///     if (field[i] === '\\' && /[0-7]{3}/.test(field.slice(i + 1, i + 4))) { bytes.push(parseInt(field.slice(i + 1, i + 4), 8)); i += 3; }
///     else bytes.push(field.charCodeAt(i));
///   }
///   return Buffer.from(bytes).toString();
/// }
/// ```
pub(crate) fn decode_mount_path(field: &str) -> PathBuf {
    // What:     `bytes` collects the decoded raw bytes; the field is kernel text, so each unescaped character is one
    //           byte of the path it names.
    // Why:      Building bytes and then an `OsString` keeps a path whose byte is not valid text intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    let field_bytes: &[u8] = field.as_bytes();
    let mut index: usize = 0;
    while index < field_bytes.len() {
        if field_bytes[index] == b'\\'
            && index + 3 < field_bytes.len()
            && field_bytes[index + 1].is_ascii_digit()
            && field_bytes[index + 1] < b'8'
            && field_bytes[index + 2] >= b'0'
            && field_bytes[index + 2] < b'8'
            && field_bytes[index + 3] >= b'0'
            && field_bytes[index + 3] < b'8'
        {
            // What:     Three octal digits after a backslash name one byte.
            // Why:      This is the kernel's own escape in `/proc/self/mountinfo`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const value = (d1 - 48) * 64 + (d2 - 48) * 8 + (d3 - 48);
            // ```
            let value: u8 = (field_bytes[index + 1] - b'0') * 64
                + (field_bytes[index + 2] - b'0') * 8
                + (field_bytes[index + 3] - b'0');
            bytes.push(value);
            index += 4;
            continue;
        }
        bytes.push(field_bytes[index]);
        index += 1;
    }
    return PathBuf::from(std::ffi::OsString::from_vec(bytes));
}

/// What:
/// `pub(crate) fn reads_mount_points() -> io::Result<Vec<PathBuf>>` reads the mount points that are the root of a
/// file system of their own from this process's mount namespace in `/proc/self/mountinfo`.
/// Why:
/// It finds every file-system root below an operand in one read without walking any folder,
/// so discovering the root of `~/.cargo/build` never descends into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readsMountPoints(): string[] {
///   return readFileSync('/proc/self/mountinfo', 'utf8').split('\n').map((line) => decodeMountPath(line.split(' ')[4])).filter(Boolean);
/// }
/// ```
pub(crate) fn reads_mount_points() -> io::Result<Vec<PathBuf>> {
    // What:     Read the kernel's mount list as text.
    // Why:      Each line ends in a newline and has the mount point as its fifth space-separated field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.readFileSync('/proc/self/mountinfo', 'utf8');
    // ```
    let text: String = fs::read_to_string("/proc/self/mountinfo")?;
    let mut mount_points: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        // What:     Split on single spaces, because the kernel escapes every space inside a path as `\040`.
        // Why:      Taking the fifth field then cannot be shifted by a folder name with a space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = line.split(' ');
        // if (fields.length < 5) continue;
        // ```
        let fields: Vec<&str> = line.split(' ').collect();
        if fields.len() < 5 {
            continue;
        }
        if fields[3] != "/" {
            // What:     A mount whose root is not `/` is a subdirectory of a file system (a bind mount), not the
            //           root of a file system of its own.
            // Why:      Counting the whole file system's used bytes at such a mount would double count it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (fields[3] !== '/') continue;
            // ```
            continue;
        }
        mount_points.push(decode_mount_path(fields[4]));
    }
    return Ok(mount_points);
}
