//! What:
//! The dynamic loader a compiled program names in its own file.
//! Why:
//! The kernel answers `No such file or directory` for a program whose loader is not there,
//! and the program's path exists in that state;
//! only the interpreter entry of the ELF file says which loader is the missing file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theLoaderTheProgramNames(program: string): string | undefined
//! ```

/// Imports the file handle this module reads a program's header and program headers through.
/// Why:
/// The loader path can stand far inside a program,
/// so a file read at offsets avoids reading a whole program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// Imports `Read` for reading bytes at the current position and `Seek` with `SeekFrom` for moving there.
/// Why:
/// One read at a fixed offset yields the header field or interpreter path this module asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.readSync(fd, buffer, offset, length, position)
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};

/// Imports the borrowed path type.
/// Why:
/// The program is lent for the moment its header is read,
/// and nothing here keeps it
/// (`PathBuf` is the sibling that owns a path).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a string.
/// ```
use std::path::Path;

/// Imports the owned path type.
/// Why:
/// The loader path is read out of the file and handed to a caller that builds a sentence after this module returns
/// (`Path` is the sibling that only borrows one).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// `const ELF_MAGIC: [u8; 4] = *b"\x7fELF";` is the four bytes every compiled program for this system begins with.
/// `[u8; 4]` is a fixed array of four bytes (the siblings are `&[u8; 4]` and `Vec<u8>`).
/// Why:
/// Those four bytes are what tells a compiled program from another file before its header is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ELF_MAGIC = Buffer.from([0x7f, 69, 76, 70]);
/// ```
const ELF_MAGIC: [u8; 4] = *b"\x7fELF";

/// What:
/// `const PT_INTERP: u32 = 3;` is the program-header type whose entry holds the dynamic loader's path.
/// `u32` is the width the type number is written in (siblings:
/// `u16`,
/// `u64`).
/// Why:
/// This is the one entry of a compiled program's program-header table whose payload is the loader path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PT_INTERP = 3;
/// ```
const PT_INTERP: u32 = 3;

/// What:
/// `const HEADER_BYTES: u64 = 64;` is how many bytes this module reads from a program's start first.
/// `u64` is the file-offset width (siblings:
/// `usize`,
/// `u32`).
/// Why:
/// The 32-bit header and the 64-bit header both fit in that many bytes,
/// so one read gives the class,
/// the byte order and the program-header table's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER_BYTES = 64;
/// ```
const HEADER_BYTES: u64 = 64;

/// What:
/// `const PROGRAM_HEADER_BYTES: u64 = 56;` is how many bytes of one program-header entry this module reads.
/// Why:
/// Every field this module needs lies in the first 40 bytes of either class's entry,
/// and the bound keeps a poisoned entry size from asking for a large buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_HEADER_BYTES = 56;
/// ```
const PROGRAM_HEADER_BYTES: u64 = 56;

/// What:
/// `const ENTRY_LIMIT: u64 = 1024;` is the most program-header entries this module walks.
/// Why:
/// A real program has a handful of entries,
/// and the bound stops a malformed file from making the loop run for as long as it likes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENTRY_LIMIT = 1024;
/// ```
const ENTRY_LIMIT: u64 = 1024;

/// What:
/// `const INTERPRETER_PATH_LIMIT: u64 = 4096;` is the longest loader path this module reads.
/// Why:
/// A path longer than the system's own limit cannot be one the kernel would use,
/// and the bound keeps a malformed length from asking for a huge buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INTERPRETER_PATH_LIMIT = 4096;
/// ```
const INTERPRETER_PATH_LIMIT: u64 = 4096;

/// What:
/// `pub(super) fn the_loader_the_program_names(program: &Path) -> Option<PathBuf>` answers the interpreter entry of
/// the ELF file at `program`,
/// or nothing when the file is not one this reader understands or names no loader.
/// Why:
/// The sentence about a missing loader must name the loader the program itself was built to need,
/// never one guessed from the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLoaderTheProgramNames(program: string): string | undefined { /* read ELF header and PT_INTERP entry */ }
/// ```
pub(super) fn the_loader_the_program_names(program: &Path) -> Option<PathBuf> {
    // What:     `File::open(program)` opens the program for reading, and `?` leaves this call with nothing when it
    //           cannot be opened.
    // Why:      The loader is read from the file itself, so an unreadable file gives this reader nothing to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(program, 'r');
    // ```
    let mut file: File = File::open(program).ok()?;
    // What:     `read_at(&mut file, 0, HEADER_BYTES)` reads the start of the file, and `?` leaves when it cannot.
    // Why:      The class, byte order and program-header table offset all stand in that header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = readAt(file, 0, HEADER_BYTES);
    // ```
    let header: Vec<u8> = read_at(&mut file, 0, HEADER_BYTES)?;
    if !header.starts_with(&ELF_MAGIC) {
        return None;
    }
    if header.len() < 16 {
        return None;
    }
    // What:     `header[4]` is the class: 1 for 32-bit and 2 for 64-bit.
    // Why:      The class decides where the program-header table's fields stand and how wide they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide = header[4] === 2; if (header[4] !== 1 && header[4] !== 2) return undefined;
    // ```
    let wide: bool = match header[4] {
        1 => false,
        2 => true,
        _ => return None,
    };
    // What:     `header[5]` is the byte order: 1 for little-endian and 2 for big-endian.
    // Why:      The numbers in the file are read in that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bigEndian = header[5] === 2; if (header[5] !== 1 && header[5] !== 2) return undefined;
    // ```
    let big_endian: bool = match header[5] {
        1 => false,
        2 => true,
        _ => return None,
    };
    // What:     The tuple holds the offsets of the table's offset, entry-size, and count fields,
    //           the width of the table offset, and the shortest entry either class can have.
    // Why:      The 32-bit and 64-bit headers put those numbers in different places,
    //           and this is the one place that knows both layouts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [offsetField, sizeField, countField, offsetWidth, shortest] = wide ? [32, 54, 56, 8, 56] : [28, 42, 44, 4, 32];
    // ```
    let (offset_field, size_field, count_field, offset_width, shortest): (usize, usize, usize, usize, u64) =
        if wide { (32, 54, 56, 8, 56) } else { (28, 42, 44, 4, 32) };
    let offset: u64 = number(&header, offset_field, offset_width, big_endian)?;
    let entry_size: u64 = number(&header, size_field, 2, big_endian)?;
    let count: u64 = number(&header, count_field, 2, big_endian)?;
    if entry_size < shortest || count > ENTRY_LIMIT {
        return None;
    }
    // What:     This loop walks each program-header entry and stops at the one whose type is `PT_INTERP`.
    // Why:      The loader path is the payload of that one entry and nowhere else in the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < count; index++) { /* read entry and inspect PT_INTERP */ }
    // ```
    for index in 0..count {
        let start: u64 = offset.checked_add(index.checked_mul(entry_size)?)?;
        let entry: Vec<u8> = read_at(&mut file, start, entry_size.min(PROGRAM_HEADER_BYTES))?;
        if number(&entry, 0, 4, big_endian) != Some(u64::from(PT_INTERP)) {
            continue;
        }
        let (path_offset_field, path_size_field): (usize, usize) =
            if wide { (8, 32) } else { (4, 16) };
        let path_offset: u64 = number(&entry, path_offset_field, offset_width, big_endian)?;
        let path_size: u64 = number(&entry, path_size_field, offset_width, big_endian)?;
        if path_size == 0 || path_size > INTERPRETER_PATH_LIMIT {
            return None;
        }
        let bytes: Vec<u8> = read_at(&mut file, path_offset, path_size)?;
        let end: usize = bytes
            .iter()
            .position(|byte| return *byte == 0)
            .unwrap_or(bytes.len());
        let text: String = String::from_utf8_lossy(&bytes[..end]).to_string();
        if text.is_empty() {
            return None;
        }
        return Some(PathBuf::from(text));
    }
    return None;
}

/// What:
/// `fn read_at(file: &mut File, offset: u64, length: u64) -> Option<Vec<u8>>` reads at most `length` bytes from
/// `offset` and answers them,
/// or `None` when the file cannot be read at all.
/// Why:
/// A file shorter than asked for is normal here,
/// so a short read is an answer and not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAt(file: number, offset: bigint, length: bigint): Buffer | undefined { /* seek, then read up to length */ }
/// ```
fn read_at(
    file: &mut File,
    offset: u64,
    length: u64,
) -> Option<Vec<u8>> {
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buffer: Vec<u8> = vec![0; usize::try_from(length).ok()?];
    let mut filled: usize = 0;
    while filled < buffer.len() {
        let read: usize = file.read(&mut buffer[filled..]).ok()?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    buffer.truncate(filled);
    return Some(buffer);
}

/// What:
/// `fn number(bytes: &[u8], offset: usize, width: usize, big_endian: bool) -> Option<u64>` reads a whole number of
/// `width` bytes from `bytes` at `offset` as a `u64`,
/// or `None` when those bytes are not there.
/// Why:
/// Every field this module reads is a number at a fixed offset,
/// and a file cut short must answer "no" rather than panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function number(bytes: Buffer, offset: number, width: number, bigEndian: boolean): bigint | undefined { /* read integer */ }
/// ```
fn number(
    bytes: &[u8],
    offset: usize,
    width: usize,
    big_endian: bool,
) -> Option<u64> {
    let end: usize = offset.checked_add(width)?;
    let field: &[u8] = bytes.get(offset..end)?;
    let mut value: u64 = 0;
    if big_endian {
        for byte in field {
            value = (value << 8) | u64::from(*byte);
        }
    } else {
        for byte in field.iter().rev() {
            value = (value << 8) | u64::from(*byte);
        }
    }
    return Some(value);
}
