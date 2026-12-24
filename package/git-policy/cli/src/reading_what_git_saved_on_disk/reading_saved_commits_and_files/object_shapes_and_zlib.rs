//! What:
//!  The shapes of a Git object read in process,
//! object names as bytes and hexadecimal,
//! and the zlib step.
//! Why:
//!  Loose objects and pack entries are zlib streams;
//! every reader of this family shares one inflate call
//!  (a pure Rust decoder) and one definition of an object name,
//! so a size or format mismatch is refused in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RawObject = { kind: 'commit' | 'tree' | 'blob' | 'tag'; bytes: Uint8Array };
//! ```

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::finding_bytes_in_a_slice::first_index_of_byte;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::{
    DecompressorOxide,
    decompress,
    inflate_flags,
};

/// The largest object this family inflates;
/// anything bigger is left to Git.
///  Exempt from a citation under `LQM` (class:
/// reader fallback):
/// a file,
/// chain or count past this bound makes the reader decline and real Git answer,
/// so a Git start is added and no result changes.
/// Classed once in `doc/planning/cli-git-shipped-limits-audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
///  open to the owner's veto.
pub const OBJECT_SIZE_LIMIT: usize = 256 << 20;

/// The four kinds of Git object.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectKind {
    /// A commit.
    Commit,
    /// A tree.
    Tree,
    /// A blob.
    Blob,
    /// An annotated tag.
    Tag,
}

impl ObjectKind {
    /// The word Git writes in an object header and `cat-file -t` prints.
    pub fn word(self) -> &'static str {
        return match self {
            ObjectKind::Commit => "commit",
            ObjectKind::Tree => "tree",
            ObjectKind::Blob => "blob",
            ObjectKind::Tag => "tag",
        };
    }

    /// The kind a loose-object header word names.
    pub fn from_word(word: &[u8]) -> Option<ObjectKind> {
        return match word {
            b"commit" => Some(ObjectKind::Commit),
            b"tree" => Some(ObjectKind::Tree),
            b"blob" => Some(ObjectKind::Blob),
            b"tag" => Some(ObjectKind::Tag),
            _ => None,
        };
    }
}

/// One object with its kind and its content,
/// without the header.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawObject {
    /// What the object is.
    pub kind: ObjectKind,
    /// The content bytes.
    pub bytes: Vec<u8>,
}

/// The length in bytes of an object name.
pub fn name_length(format: ObjectFormat) -> usize {
    return format.hex_length() / 2;
}

/// The lower-case hexadecimal spelling of an object name.
pub fn to_hex(name: &[u8]) -> String {
    return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(name);
}

/// The raw object name a hexadecimal spelling of the right length stands for.
pub fn from_hex(
    text: &[u8],
    format: ObjectFormat,
) -> Option<Vec<u8>> {
    if text.len() != format.hex_length() {
        return None;
    }
    let mut name: Vec<u8> = Vec::with_capacity(text.len() / 2);
    for pair in text.chunks(2) {
        name.push(hex_digit_value(pair[0])? << 4 | hex_digit_value(pair[1])?);
    }
    return Some(name);
}

/// Whether `byte` is an ASCII decimal digit.
fn is_digit_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// The value of one lower-case hexadecimal digit,
/// or nothing for any other byte.
fn hex_digit_value(byte: u8) -> Option<u8> {
    return match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    };
}

/// The most compressed bytes of one stream the inflater looks at;
/// a longer stream is left to Git.
///  A block that produces nothing still costs a table rebuild in the decoder (upstream issue 198 of the decoder crate),
///  so the cost of a hostile stream grows with its length,
/// not with its output;
/// real commits,
/// trees and small blobs are far below the bound,
/// and Git inflates the rest.
pub const INFLATE_INPUT_LIMIT: usize = 512 << 10;

/// The smallest output buffer the inflater starts with,
/// so an empty input still grows.
const FIRST_OUTPUT_BYTES: usize = 64;

/// How many compressed bytes [`inflate_start`] asks its source for at a time:
/// room for the zlib header,
/// the code tables of a first block and the few bytes wanted of it.
const START_CHUNK_BYTES: usize = 512;

#[cfg(test)]
thread_local! {
    /// What:
    ///  The bytes of object data the readers of this folder took from disk on this thread.
    ///  `thread_local!` gives each thread a variable of its own,
    ///  and `Cell` lets a plain number be changed through a shared reference.
    /// Why:
    ///   A control proves by this number that a large file is not read whole,
    ///  which a time could not prove.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let bytesRead = 0;
    /// ```
    static BYTES_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Add `count` bytes to what the controls see as read;
/// nothing outside a test build.
#[cfg(test)]
pub(crate) fn note_bytes_read(count: usize) {
    BYTES_READ.set(BYTES_READ.get() + count as u64);
}

/// The release form:
/// nothing is counted.
#[cfg(not(test))]
pub(crate) fn note_bytes_read(_count: usize) {}

/// The bytes read on this thread so far,
/// for the controls of this crate.
#[cfg(test)]
pub(crate) fn bytes_read() -> u64 {
    return BYTES_READ.get();
}

/// What:
///  Inflate only the beginning of the zlib stream that `source` gives:
///  fill `output`,
///  or stop where the stream ends first,
///  and answer how many bytes of `output` were filled.
///  `&mut dyn std::io::Read` is anything bytes can be read from (a file,
///  or a place in a pack),
///  lent for the call;
///  `&mut [u8]` is a fixed buffer lent to be filled,
///  where `Vec<u8>` would be a growing one.
/// Why:
///   An object's header,
///  and the two sizes a delta begins with,
///  answer how long the object is without its content being read or inflated.
///  The buffer is fixed so that nothing grows with the object.
///  A source that ends before the stream does,
///  or bytes that are no zlib stream,
///  answer `None`.
///  Damage behind the filled part is not looked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inflateStart(source: Readable, output: Uint8Array): number | undefined;
/// ```
pub(crate) fn inflate_start(
    source: &mut dyn std::io::Read,
    output: &mut [u8],
) -> Option<usize> {
    // What:     `TINFL_FLAG_HAS_MORE_INPUT` tells the decoder that running out of input is a pause, not an error.
    // Why:      The input arrives a chunk at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = createInflate();
    // ```
    let flags: u32 = inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
        | inflate_flags::TINFL_FLAG_HAS_MORE_INPUT
        | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
    let mut state: Box<DecompressorOxide> = Box::<DecompressorOxide>::default();
    // A fixed array of bytes on the stack: `[0; N]` is N zeros.
    let mut chunk: [u8; START_CHUNK_BYTES] = [0; START_CHUNK_BYTES];
    let mut produced: usize = 0;
    let mut taken: usize = 0;
    // The same ceiling on compressed input as a whole inflate has.
    while taken < INFLATE_INPUT_LIMIT {
        // `.ok()?` turns a failed read into an early `None`.
        let read: usize = source.read(&mut chunk).ok()?;
        // The source is used up and the stream is not: it was cut off.
        if read == 0 {
            return None;
        }
        taken += read;
        note_bytes_read(read);
        // The decoder writes on at `produced` and says why it stopped.
        let (status, _consumed, written) =
            decompress(&mut state, &chunk[..read], output, produced, flags);
        produced += written;
        match status {
            // The stream ended, or the buffer is full: either way the beginning is in `output`.
            TINFLStatus::Done | TINFLStatus::HasMoreOutput => return Some(produced),
            // The chunk is used up; take the next one.
            TINFLStatus::NeedsMoreInput => {}
            _ => return None,
        }
    }
    return None;
}

/// What:
///  The kind and the length a loose object's header `<kind> <size>` states,
///  without the NUL that ends it.
/// Why:
///   The whole read and the read that stops at the header must accept the same headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looseHeader(header: Uint8Array): [ObjectKind, number] | undefined;
/// ```
pub(crate) fn loose_header(header: &[u8]) -> Option<(ObjectKind, usize)> {
    let space: usize = first_index_of_byte(header, b' ')?;
    let kind: ObjectKind = ObjectKind::from_word(&header[..space])?;
    let size_text: &str = std::str::from_utf8(&header[space + 1..]).ok()?;
    if size_text.is_empty()
        || (size_text.len() > 1 && size_text.starts_with('0'))
        || !size_text.bytes().all(is_digit_byte)
    {
        return None;
    }
    // `parse::<usize>()` reads the digits as a whole number; too many for one is `None`.
    let size: usize = size_text.parse::<usize>().ok()?;
    // Both values together, as a pair.
    return Some((kind, size));
}

/// What:
///  Inflate the zlib stream at the start of `input` into at most `limit` bytes,
/// and report how many input bytes the stream used,
/// its checksum included.
/// Why:
///   Git refuses a loose object with bytes after its stream (`garbage at end of loose object`),
/// so the loose reader needs the length,
/// which the decoder's convenience functions do not return;
/// a pack window runs past its stream on purpose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { output, consumed } = inflateZlib(input, limit); // undefined: bad, short or longer than the limit
/// ```
pub fn inflate_zlib(
    whole_input: &[u8],
    limit: usize,
) -> Option<(Vec<u8>, usize)> {
    let input: &[u8] = &whole_input[..whole_input.len().min(INFLATE_INPUT_LIMIT)];
    let flags: u32 = inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
        | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
    let mut output: Vec<u8> = vec![0; input.len().saturating_mul(2).min(limit)];
    let mut state: Box<DecompressorOxide> = Box::<DecompressorOxide>::default();
    let mut produced: usize = 0;
    let mut used: usize = 0;
    loop {
        let (status, consumed, written) =
            decompress(&mut state, input.get(used..)?, &mut output, produced, flags);
        used = used.checked_add(consumed)?;
        produced = produced.checked_add(written)?;
        match status {
            TINFLStatus::Done => {
                output.truncate(produced);
                return Some((output, used));
            }
            TINFLStatus::HasMoreOutput => {
                if output.len() >= limit {
                    return None;
                }
                let grown: usize = output
                    .len()
                    .saturating_mul(2)
                    .max(FIRST_OUTPUT_BYTES)
                    .min(limit);
                output.resize(grown, 0);
            }
            _ => return None,
        }
    }
}

/// What:
///  Read a loose object file's bytes:
/// the zlib stream of `<kind> <size>\0<content>`;
/// the kind and content come back only when the header's size equals the content length.
/// Why:
///   A loose file that disagrees with its own header is corrupt,
/// and Git words that failure itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const object = parseLoose(await readFile(path)); // undefined: ask Git
/// ```
pub fn parse_loose(file_bytes: &[u8]) -> Option<RawObject> {
    let (whole, consumed): (Vec<u8>, usize) = inflate_zlib(file_bytes, OBJECT_SIZE_LIMIT + 32)?;
    // Bytes after the stream are Git's `garbage at end of loose object`.
    if consumed != file_bytes.len() {
        return None;
    }
    let nul: usize = first_index_of_byte(&whole, 0)?;
    // The pair comes apart into its two names.
    let (kind, size): (ObjectKind, usize) = loose_header(&whole[..nul])?;
    let content: &[u8] = &whole[nul + 1..];
    if content.len() != size {
        return None;
    }
    return Some(RawObject {
        kind,
        bytes: content.to_vec(),
    });
}

/// What:
///  Inflate a zlib stream whose result must be exactly `expected` bytes;
/// trailing input is ignored.
/// Why:
///   Pack entries do not record their compressed length,
/// so the caller hands a window that may run past the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = inflateZlib(window, expected); // undefined when the stream is bad, short or too long
/// ```
pub fn inflate_exact(
    window: &[u8],
    expected: usize,
) -> Option<Vec<u8>> {
    if expected > OBJECT_SIZE_LIMIT {
        return None;
    }
    let (inflated, _): (Vec<u8>, usize) = inflate_zlib(window, expected)?;
    if inflated.len() != expected {
        return None;
    }
    return Some(inflated);
}

#[cfg(test)]
#[path = "object_shapes_and_zlib_tests.rs"]
mod tests;
