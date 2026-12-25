//! The files' parts of the paths,
//! kept in blocks of bytes.

/// Import the span a name lies at and the 32-bit narrowing.
/// What:
///     `Span` says where a run of bytes starts and how long it is,
///     and `narrow` turns a length into its 32 bits.
/// Why:
///     A name's place in its block is kept as one span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Span, narrow } from "./block_spans";
/// ```
use super::block_spans::{
    Span,
    narrow,
};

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
            let room: usize = if self.blocks.is_empty() { 0 } else { NAME_BLOCK };
            self.blocks.push(Vec::with_capacity(room));
        }
        let number: usize = self.blocks.len() - 1;
        // `&mut` lends the last block for writing.
        let block: &mut Vec<u8> = &mut self.blocks[number];
        let span: Span = Span { start: narrow(number * NAME_BLOCK + block.len()), length: narrow(name.len()) };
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
