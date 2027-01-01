//! What:
//!  The size from which a blob is no longer a Git LFS pointer,
//!  and the reader of the three-line pointer `git-lfs` writes.
//! Why:
//!  Both the push scanner and a removal's content proof read a pointer,
//!  and both groups already use this folder,
//!  so one definition serves them without a loop between the two groups.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cutoff = 1024;
//! const pointer = plainPointer(blob); // { oid, size } | undefined
//! ```

// Whether one byte is the line feed that ends a line of a pointer.
// `&u8` borrows the byte,
// as `split` hands it over.
// The answer is the shared one: `is_line_feed_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

/// The blob size from which a blob is never read as a pointer.
pub const BLOB_SIZE_CUTOFF: usize = 1024;

/// The object name of an `sha256:<64 digits>` value.
pub(crate) fn parse_oid(value: &[u8]) -> Option<String> {
    let digits: &[u8] = value.strip_prefix(b"sha256:")?;
    if digits.len() != 64 {
        return None;
    }
    for byte in digits {
        if !matches!(byte, b'0'..=b'9' | b'a'..=b'f') {
            return None;
        }
    }
    return Some(String::from_utf8_lossy(digits).into_owned());
}

/// The words before the object name in a pointer as `git-lfs` writes one (`lfs/pointer.go`,
/// `Encoded`).
const PLAIN_HEAD: &[u8] = b"version https://git-lfs.github.com/spec/v1\noid ";

/// The word before the size on the last line of such a pointer.
const PLAIN_SIZE_HEAD: &[u8] = b"size ";

/// What:
///  What a pointer in the plain form names:
///  the content's SHA-256 as 64 hexadecimal digits,
///  and its length in bytes.
///  `String` owns its text (`&str` would only lend it from the blob);
///  `u64` is an unsigned 64-bit number,
///  which holds any file length (`u32` stops at 4 GiB).
/// Why:
///   A file on disk can be compared with both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlainPointer = { oid: string; size: bigint };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PlainPointer {
    /// The content's SHA-256,
    /// 64 lower-case hexadecimal digits.
    pub(crate) oid: String,
    /// The content's length.
    pub(crate) size: u64,
}

/// What:
///  The pointer a blob is when it is exactly the three lines `git-lfs` writes,
///  each ended by a line feed;
///  `None` for every other spelling,
///  extension lines included.
///  `&[u8]` lends the blob's bytes.
/// Why:
///   A caller that leaves a file unwritten because its pointer names it must not guess at what another spelling means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainPointer(blob: Uint8Array): PlainPointer | undefined;
/// ```
pub(crate) fn plain_pointer(blob: &[u8]) -> Option<PlainPointer> {
    // What: `strip_prefix` gives the bytes after the prefix, or `None`; `?` then leaves the function with `None`.
    // Why:  the first line and the start of the second are fixed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!text.startsWith(PLAIN_HEAD)) return undefined;
    // ```
    let rest: &[u8] = blob.strip_prefix(PLAIN_HEAD)?;
    // What: `position` finds the first byte the named function accepts, the line feed here;
    //       `&rest[..end]` lends the bytes before it.
    // Why:  the object name ends its line.
    let end: usize = rest.iter().position(is_line_feed_byte)?;
    let oid: String = parse_oid(&rest[..end])?;
    // What: `strip_suffix(b"\n")` requires the closing line feed and takes it off.
    // Why:  `git-lfs` ends the size line too.
    let digits: &[u8] = rest[end + 1..]
        .strip_prefix(PLAIN_SIZE_HEAD)?
        .strip_suffix(b"\n")?;
    // What: `first() == Some(&b'0')` asks whether the digits begin with a zero; `iter().all(..)` asks every byte.
    // Why:  `git-lfs` writes no leading zero and no sign, and a pointer of size zero is never written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!/^[1-9][0-9]*$/.test(digits)) return undefined;
    // ```
    if digits.first() == Some(&b'0') || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    // What: `std::str::from_utf8` views bytes as text; `.ok()?` turns a failure into `None`; `parse::<u64>` reads it.
    // Why:  an empty text or a number too large ends here as "not a plain pointer".
    let size: u64 = std::str::from_utf8(digits).ok()?.parse::<u64>().ok()?;
    // What: `Some(x)` is a present value; the fields are named after the variables.
    // Why:  both facts are known.
    return Some(PlainPointer {
        oid,
        size,
    });
}

/// The plain-pointer reader is controlled in the test module.
#[cfg(test)]
#[path = "large_file_pointer_tests.rs"]
mod tests;
