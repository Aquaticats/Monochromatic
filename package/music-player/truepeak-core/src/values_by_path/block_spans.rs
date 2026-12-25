//! Where a run of bytes lies in one block of bytes,
//! and the reading and appending of it.

/// Where a run of bytes starts in a block and how long it is,
/// both as 32-bit numbers.
/// What:
///     `struct Span` holds `start`,
/// the first byte,
///     and `length`,
/// the count of bytes;
///     `u32` is a 32-bit unsigned number,
///     and its sibling `usize` is eight bytes here.
/// Why:
///     A span takes the same eight bytes in every list that keeps one,
///     and `narrow` checks the bounds once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Span = { start: number; length: number };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Span {
    /// First byte.
    pub(super) start: u32,
    /// Count of bytes.
    pub(super) length: u32,
}

/// Converts a place or length to the 32 bits it is stored in.
pub(super) fn narrow(value: usize) -> u32 {
    // What:     `u32::try_from` fails when the number does not fit, and `expect` stops the program with these words.
    // Why:      A list of four billion paths or four gigabytes of names does not fit any device this runs on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value > 0xffffffff) throw new Error(...); return value;
    // ```
    return u32::try_from(value).expect("the paths of one list stay below 32 bits of places and name bytes");
}

/// The bytes a span names in a block.
pub(super) fn bytes_of(
    block: &[u8],
    span: Span,
) -> &[u8] {
    // What:     `&block[a..b]` lends the bytes from `a` up to `b` without copying them.
    // Why:      A name is read where it lies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return block.subarray(start, start + length);
    // ```
    return &block[span.start as usize..span.start as usize + span.length as usize];
}

/// Adds bytes at the end of a block and says where they lie.
pub(super) fn added(
    block: &mut Vec<u8>,
    bytes: &[u8],
) -> Span {
    let span: Span = Span { start: narrow(block.len()), length: narrow(bytes.len()) };
    // Copies the bytes onto the end of the block.
    block.extend_from_slice(bytes);
    return span;
}
