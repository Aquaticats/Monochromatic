//! The value chunks,
//! byte spans,
//! name blocks and their helpers.
//!
//! What:
//! `CHUNK` fixes how many values one chunk holds,
//! `Span` names a run of bytes,
//! and the helpers narrow a length,
//! read a span,
//! append bytes and pack names into fixed blocks.
//! Why:
//! the map keeps these storage pieces apart from its lookup methods so each file stays within the code-line budget.

/// How many values one chunk of the list holds.
/// The list grows by a chunk,
/// so filling it never holds the old and the new list of values at once.
pub(super) const CHUNK: usize = 4096;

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
    return u32::try_from(value)
        .expect("the paths of one list stay below 32 bits of places and name bytes");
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
    let span: Span = Span {
        start: narrow(block.len()),
        length: narrow(bytes.len()),
    };
    // Copies the bytes onto the end of the block.
    block.extend_from_slice(bytes);
    return span;
}

/// How many bytes one block of names holds,
/// a power of two so that a name's place splits into its block and its offset.
const NAME_BLOCK: usize = 1 << 16;

/// The files' parts of the paths,
/// in blocks of `NAME_BLOCK` bytes.
/// One growing block would copy all of itself each time it filled,
/// and keep up to half of itself empty.
/// A span's `start` holds the block's number times `NAME_BLOCK` plus the offset in it,
/// and no name lies in two blocks.
/// What:
///     `Vec<Vec<u8>>` is a list of byte lists.
/// Why:
///     Only the last one has room left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Names { blocks: Uint8Array[] }
/// ```
#[derive(Clone, Default)]
pub(super) struct Names {
    /// The blocks,
    /// filled in order.
    blocks: Vec<Vec<u8>>,
}

/// Adding and reading names.
impl Names {
    /// Adds a name and says where it lies.
    pub(super) fn added(
        &mut self,
        name: &[u8],
    ) -> Span {
        // What:     `match self.blocks.last()` takes the last block, or nothing when there is none.
        // Why:      A name that does not fit the last block starts the next one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tooLong = !last || last.length + name.length > NAME_BLOCK;
        // ```
        let too_long: bool = match self.blocks.last() {
            Some(block) => block.len() + name.len() > NAME_BLOCK,
            None => true,
        };
        if too_long {
            // The first block grows as it fills, so a short list takes little; the next ones are made whole.
            let room: usize = if self.blocks.is_empty() {
                0
            } else {
                NAME_BLOCK
            };
            self.blocks.push(Vec::with_capacity(room));
        }
        let number: usize = self.blocks.len() - 1;
        // `&mut` lends the last block for writing.
        let block: &mut Vec<u8> = &mut self.blocks[number];
        let span: Span = Span {
            start: narrow(number * NAME_BLOCK + block.len()),
            length: narrow(name.len()),
        };
        block.extend_from_slice(name);
        return span;
    }

    /// The bytes a span names.
    pub(super) fn bytes(
        &self,
        span: Span,
    ) -> &[u8] {
        // `/` and `%` take the block's number and the offset back apart.
        let start: usize = span.start as usize % NAME_BLOCK;
        return &self.blocks[span.start as usize / NAME_BLOCK][start..start + span.length as usize];
    }
}
