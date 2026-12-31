//! What:
//!     Bound reads by their enclosing ISO box.
//!     An MP4 box starts with a 32-bit big-endian size and a four-byte type,
//!     optionally followed by a 64-bit extended size when the first word is 1,
//!     or running to the end of the parent when the first word is 0.
//!     Skip media bytes by absolute offset.
//! Why:
//!     ISO/IEC 14496-12 section 4.2 permits 32-bit,
//!     extended and open-ended boxes.
//!     Every child reader checks its extent before allocating or reading so a bad size
//!     cannot escape its parent box.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function field<N extends number>(bytes: Uint8Array, at: number): Uint8Array;
//! export function word(bytes: Uint8Array, at: number): number;
//! export function next(bytes: Uint8Array): { kind: Uint8Array; body: Uint8Array } | undefined;
//! export function child(bytes: Uint8Array, id: string): Uint8Array | undefined;
//! ```

/// What:
///     `super` names the parent `mp4` module.
///     It supplies `invalid`,
///     which builds an `InvalidData` error for a malformed box,
///     and `unsupported`,
///     which builds an `Unsupported` error for a valid feature this reader declines.
/// Why:
///     A truncated box is corrupt input,
///     while an unrecognized metadata header belongs to a feature another reader may handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { invalid, unsupported } from './mp4.ts';
/// ```
use super::{
    invalid,
    unsupported,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Result`,
///     which is either an `Ok` value or an `io::Error`.
///     Its sibling `Option` has `Some` and `None` without an error message.
/// Why:
///     Every helper here reports a malformed or unsupported box through `io::Error` so callers can use `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a helper throws an Error.
/// function field(bytes: Uint8Array, at: number, width: number): Uint8Array { /* throws */ }
/// ```
use std::io;

/// What:
///     `field<const N: usize>` reads `N` bytes at byte offset `at` from an already bounded box body.
///     `const N: usize` is a compile-time array length,
///     so the returned `[u8; N]` holds exactly one field's bytes inline without allocating.
///     Its siblings are `Vec<u8>`,
///     an owned growable list,
///     and `&[u8]`,
///     a borrowed slice.
///     `usize` is the machine's unsigned memory-sized integer;
///     its siblings `u32`,
///     `u64` and `isize` are fixed-width or signed,
///     and `usize` matches slice indexes.
/// Why:
///     MP4 fields have fixed widths such as 2,
///     4 or 8 bytes,
///     and a compile-time array makes every caller read the full field or fail.
///     `Vec<u8>` would allocate on every field,
///     while `&[u8]` could borrow bytes that the caller then drops.
///     It returns `InvalidData` when fewer than `N` bytes remain at `at`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(bytes: Uint8Array, at: number, width: number): Uint8Array {
///   if (at + width > bytes.length) throw Object.assign(new Error('short MP4 field'), { kind: 'InvalidData' });
///   return bytes.subarray(at, at + width);
/// }
/// ```
pub fn field<const N: usize>(
    bytes: &[u8],
    at: usize,
) -> io::Result<[u8; N]> {
    // `get(at..)` returns the borrowed tail from `at`, or `None` when `at` is past the end.
    let Some(rest) = bytes.get(at..) else {
        return Err(invalid("short MP4 field"));
    };
    // `first_chunk::<N>()` splits the first `N` bytes as an array reference, or `None` if too few.
    let Some(value) = rest.first_chunk::<N>() else {
        return Err(invalid("short MP4 field"));
    };
    // `*value` copies the fixed array out of the borrowed reference.
    return Ok(*value);
}

/// A big-endian 32-bit word from a bounded MP4 box.
/// `u32` is an unsigned 32-bit integer whose siblings `u64`,
/// `i32` and `usize` are wider,
/// signed or
/// platform-sized;
/// the wire field is exactly 32 bits unsigned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function word(bytes: Uint8Array, at: number): number {
///   return new DataView(bytes.buffer, bytes.byteOffset).getUint32(at, false);
/// }
/// ```
pub fn word(
    bytes: &[u8],
    at: usize,
) -> io::Result<u32> {
    // `from_be_bytes` interprets the four bytes as a big-endian unsigned integer.
    return Ok(u32::from_be_bytes(field(bytes, at)?));
}

/// What:
///     `HEADER` is the byte width of an ordinary box header:
///     one 32-bit size word plus a four-byte box type.
///     `usize` matches the byte counts used in slice slicing;
///     `u32` would need adding to `usize` indexes and `u8` cannot hold the value.
/// Why:
///     Box bodies start this many bytes after the box start,
///     so both the size-0 and ordinary-size branches add it to the body offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER = 8;
/// ```
const HEADER: usize = size_of::<[u32; 2]>();

/// What:
///     `next` reads one box header from the front of `bytes` and returns its four-byte type and body.
///     `bytes: &mut &'a [u8]` is a mutable borrow of a sliced view:
///     the outer `&mut` lets the function advance the caller's cursor,
///     while `'a` says the returned body borrows the same original bytes.
///     A missing child returns `Ok(None)`,
///     which is distinct from one with a truncated header or body that returns `Err`.
/// Why:
///     Walking sibling boxes requires the cursor to move past each box only after its extent is valid.
///     The returned body slice cannot outlive the input buffer because of the shared lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function next(cursor: { bytes: Uint8Array }): { kind: Uint8Array; body: Uint8Array } | undefined {
///   if (cursor.bytes.length === 0) return undefined;
///   // read size and kind, validate size against cursor.bytes.length, advance cursor
/// }
/// ```
pub fn next<'a>(bytes: &mut &'a [u8]) -> io::Result<Option<([u8; 4], &'a [u8])>> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let kind = field(bytes, size_of::<u32>())?;
    let (header, size) = match word(bytes, 0)? {
        // A zero size means the box runs to the end of the enclosing range.
        0 => (HEADER, bytes.len()),
        1 => {
            // An extended size follows the type as a big-endian 64-bit byte count.
            let extended = u64::from_be_bytes(field(bytes, HEADER)?);
            // Narrow to `usize` for slice arithmetic; reject sizes this machine cannot index.
            let Ok(size) = usize::try_from(extended) else {
                return Err(invalid("extended MP4 size overflow"));
            };
            (HEADER + size_of::<u64>(), size)
        }
        // Any other size is the box's total byte length in 32 bits.
        n => (HEADER, n as usize),
    };
    // `get(header..size)` verifies the body lies inside the caller's slice and not before the header.
    let Some(body) = bytes.get(header..size) else {
        return Err(invalid("MP4 box exceeds its parent"));
    };
    // Advance the caller's view past this whole box, writing through the outer mutable borrow.
    *bytes = &bytes[size..];
    return Ok(Some((kind, body)));
}

/// What:
///     `child` finds the one direct child box whose type equals `id`.
///     It returns `None` when no child has that type and `Err` when two children repeat it.
///     `id: &[u8; 4]` borrows the four-byte type without copying,
///     unlike `[u8; 4]` which would copy the bytes by value.
/// Why:
///     A table such as `stts` or `moov` must have one definition,
///     so treating a duplicate as the first one would silently ignore conflicting data.
///     `bytes: &'a [u8]` borrows the parent body and the result borrows from the same buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function child(bytes: Uint8Array, id: string): Uint8Array | undefined {
///   let found: Uint8Array | undefined;
///   for (const box of boxes(bytes)) {
///     if (box.kind === id) {
///       if (found !== undefined) throw invalid('repeated MP4 table');
///       found = box.body;
///     }
///   }
///   return found;
/// }
/// ```
pub fn child<'a>(
    mut bytes: &'a [u8],
    id: &[u8; 4],
) -> io::Result<Option<&'a [u8]>> {
    let mut found = None;
    while let Some((kind, body)) = next(&mut bytes)? {
        // `found.replace(body)` stores the body and returns the previous one, if any.
        if &kind == id && found.replace(body).is_some() {
            return Err(invalid("repeated MP4 table"));
        }
    }
    // `found` is `None` when no child matched and `Some(body)` for the one match.
    return Ok(found);
}

/// What:
///     `required` is `child` for a table that must exist,
///     turning a missing table into `InvalidData`.
///     Its siblings are `child`,
///     which returns `None` when the table is absent,
///     and a direct `field` read that has no child search.
/// Why:
///     Playback needs `stbl`,
///     `stsd` and `mdat` to address any packet,
///     so their absence is malformed rather than a feature to fall back from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function required(bytes: Uint8Array, id: string): Uint8Array {
///   const found = child(bytes, id);
///   if (found === undefined) throw invalid('missing MP4 table');
///   return found;
/// }
/// ```
pub(super) fn required<'a>(
    bytes: &'a [u8],
    id: &[u8; 4],
) -> io::Result<&'a [u8]> {
    let Some(found) = child(bytes, id)? else {
        return Err(invalid("missing MP4 table"));
    };
    return Ok(found);
}

/// What:
///     `gapless` reads the iTunes `iTunSMPB` gapless tag from a `moov` body.
///     iTunes stores the name and data as siblings of a freeform `----` metadata item
///     under `udta` → `meta` → `ilst`.
///     It returns `None` when the tag or its containers are absent.
/// Why:
///     The playback edit reader checks this tag against the whole track before using it,
///     so only the text value needs to leave this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gapless(movie: Uint8Array): string | undefined {
///   const user = child(movie, 'udta'); if (user === undefined) return undefined;
///   const meta = child(user, 'meta'); if (meta === undefined) return undefined;
///   if (!startsWithZeroWord(meta)) throw unsupported('unrecognized MP4 metadata header');
///   const tags = child(meta.subarray(4), 'ilst'); if (tags === undefined) return undefined;
///   // find ---- item named iTunSMPB and decode its data value as UTF-8
/// }
/// ```
pub(super) fn gapless(movie: &[u8]) -> io::Result<Option<&str>> {
    let Some(user) = child(movie, b"udta")? else {
        // `Ok(None)` means this movie has no user-data box at all.
        return Ok(None);
    };
    let Some(meta) = child(user, b"meta")? else {
        return Ok(None);
    };
    // The FullBox word precedes the children of a version-zero meta atom.
    // `strip_prefix` borrows the suffix only when the four leading bytes are zero.
    let Some(children) = meta.strip_prefix(&[0; 4]) else {
        return Err(unsupported("unrecognized MP4 metadata header"));
    };
    let Some(mut tags) = child(children, b"ilst")? else {
        return Ok(None);
    };
    while let Some((kind, body)) = next(&mut tags)? {
        if &kind != b"----" {
            continue;
        }
        // A freeform item holds `name` and `data` boxes; the name is a FullBox whose text starts at 4.
        if let Some(name) = child(body, b"name")?
            && name.get(4..) == Some(b"iTunSMPB")
        {
            let data = required(body, b"data")?;
            // Type and locale precede the UTF-8 tag value.
            let Some(value) = data.get(8..) else {
                return Ok(None);
            };
            // `from_utf8` returns `None` for non-UTF-8 bytes, which drop the tag instead of failing playback.
            return Ok(std::str::from_utf8(value).ok());
        }
    }
    return Ok(None);
}
