//! What:
//!     Reads the text of `/proc/self/mountinfo`,
//!     the kernel's list of mounts.
//!     A line is `id parent major:minor root point options [more] - type source super-options`.
//! Why:
//!     The kernel answers it from memory,
//!     so no volume is touched and nothing can hang,
//!     and it is bytes,
//!     so a name that is not Unicode survives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function volumesInTheMountTable(table: Buffer): MountedVolume[]
//! ```

/// The record this file builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type LinuxMount, type MountedVolume, type SystemDetails } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::{
    LinuxMount,
    MountedVolume,
    SystemDetails,
};
/// Bytes into operating-system text,
/// losing none on Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { osText } from './text_of_the_operating_system.ts';
/// ```
use crate::text_of_the_operating_system::os_text;
/// What:
///     `OsString` is owned operating-system text.
/// Why:
///     Sources and options may hold any byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A `Buffer`.
/// ```
use std::ffi::OsString;
/// What:
///     `io::Error` is the file error.
/// Why:
///     A line that cannot be read is reported like an unreadable file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     `PathBuf` is an owned path.
/// Why:
///     Mount points and roots are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::PathBuf;

/// The base of the three digits of an escape.
const OCTAL: u32 = 8;

/// What:
///     Undoes the escapes of one field:
///     the kernel writes a space,
///     a tab,
///     a line break or a backslash as `\` and three octal digits.
///     `&[u8]` borrows a run of bytes;
///     `Vec<u8>` owns a new one.
/// Why:
///     The escaped text is not the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unescaped(field: Buffer): Buffer
/// ```
fn unescaped(field: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::with_capacity(field.len());
    // `usize` is the whole-number type for positions; `u32` would need a cast at every use.
    let mut at: usize = 0;
    while at < field.len() {
        // `get(a..b)` is `slice(a, b)` that gives `None` past the end. `b'\\'` is the byte of a backslash.
        if field[at] == b'\\'
            && let Some(digits) = field.get(at + 1..at + 4)
            && let Some(byte) = octal_byte(digits)
        {
            bytes.push(byte);
            at += 4;
            continue;
        }
        bytes.push(field[at]);
        at += 1;
    }
    return bytes;
}

/// What:
///     The byte three octal digits name,
///     or `None` when they are not that.
/// Why:
///     A backslash followed by other text stands for itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[0-7]{3}$/.test(digits) ? parseInt(digits, 8) : undefined
/// ```
fn octal_byte(digits: &[u8]) -> Option<u8> {
    let mut value: u32 = 0;
    // `for &digit` takes each byte out of the borrowed run.
    for &digit in digits {
        // `char::from` reads the byte as a character; `to_digit` gives `None` outside 0 to 7,
        // and `?` then returns that `None`.
        value = value * OCTAL + char::from(digit).to_digit(OCTAL)?;
    }
    // `u8::try_from` refuses a number above 255; `.ok()` turns the refusal into `None`.
    return u8::try_from(value).ok();
}

/// What:
///     Whether a byte is the one that separates fields,
///     options or lines.
///     `&u8` borrows the byte,
///     as `split` hands it over.
/// Why:
///     `split` takes a function that says where to cut.
fn is_comma(byte: &u8) -> bool {
    return *byte == b',';
}

/// Whether a byte ends a field of a line.
fn is_space(byte: &u8) -> bool {
    return *byte == b' ';
}

/// Whether a byte separates the two halves of a device number.
fn is_colon(byte: &u8) -> bool {
    return *byte == b':';
}

/// Whether a byte ends a line.
fn is_line_break(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// One option as text of the operating system,
/// its escapes undone.
fn option_text(option: &[u8]) -> OsString {
    return os_text(unescaped(option));
}

/// The comma-separated options of one field.
fn options_of(field: &[u8]) -> Vec<OsString> {
    // `split` cuts where the function says; `map` and `collect` build a new list, like `Array.map`.
    return field.split(is_comma).map(option_text).collect();
}

/// A number field,
/// or nothing when it is not one.
/// `T: std::str::FromStr` means "any type that text can be parsed into".
fn number<T: std::str::FromStr>(field: &[u8]) -> Option<T> {
    // `from_utf8` checks the bytes are text; `parse` reads the number.
    return std::str::from_utf8(field).ok()?.parse::<T>().ok();
}

/// What:
///     One line as a record,
///     or `None` when the line has not the shape above.
/// Why:
///     The fields are separated by single spaces,
///     and spaces inside a field are escaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function volumeOfTheLine(line: Buffer): MountedVolume | undefined
/// ```
fn volume_of_the_line(line: &[u8]) -> Option<MountedVolume> {
    let mut fields = line.split(is_space);
    // Each `next()?` takes the next field and leaves with `None` when there is none.
    let mount_id: u64 = number(fields.next()?)?;
    let parent_id: u64 = number(fields.next()?)?;
    let device: &[u8] = fields.next()?;
    let root: &[u8] = fields.next()?;
    let mount_point: &[u8] = fields.next()?;
    let mount_options: Vec<OsString> = options_of(fields.next()?);
    // Skips the optional fields up to the lone `-`; `?` leaves when the line ends before it.
    while fields.next()? != b"-" {}
    let file_system: &[u8] = fields.next()?;
    let source: &[u8] = fields.next()?;
    let super_options: Vec<OsString> = options_of(fields.next()?);
    let mut halves = device.split(is_colon);
    // `contains` is `includes`; the list holds owned texts, so an owned one is looked for.
    let refused: OsString = OsString::from("ro");
    let read_only: bool = mount_options.contains(&refused) || super_options.contains(&refused);
    return Some(MountedVolume {
        mount_point: PathBuf::from(os_text(unescaped(mount_point))),
        source: os_text(unescaped(source)),
        file_system: Some(os_text(unescaped(file_system))),
        options: mount_options,
        read_only: Some(read_only),
        details: SystemDetails::Linux(LinuxMount {
            mount_id,
            parent_id,
            device_major: number(halves.next()?)?,
            device_minor: number(halves.next()?)?,
            root: PathBuf::from(os_text(unescaped(root))),
            super_options,
        }),
        silence: None,
    });
}

/// What:
///     Every mount of the table,
///     in the table's order.
///     A later line at the same mount point hides an earlier one.
/// Why:
///     A reader that has the text from elsewhere,
///     a test or another process's table,
///     gets the same records.
///
/// # Errors
///
/// When a line has not the shape of a mount line:
/// an answer without that mount would claim nothing is mounted there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function volumesInTheMountTable(table: Buffer): MountedVolume[] // throws
/// ```
pub fn volumes_in_the_mount_table(table: &[u8]) -> io::Result<Vec<MountedVolume>> {
    let mut volumes: Vec<MountedVolume> = Vec::new();
    for line in table.split(is_line_break) {
        // The text ends with a line break, which leaves one empty piece.
        if line.is_empty() {
            continue;
        }
        // `let ... else` takes the record out of `Some` and leaves the function when there is none.
        let Some(volume) = volume_of_the_line(line) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "not a line of a mount table: {:?}",
                    String::from_utf8_lossy(line)
                ),
            ));
        };
        volumes.push(volume);
    }
    // `Ok(...)` wraps the success value of a result.
    return Ok(volumes);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "linux_mount_table_tests.rs"]
mod tests;
