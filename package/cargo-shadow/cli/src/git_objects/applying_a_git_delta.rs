//! What:
//! What a Git delta means:
//! the base size it states,
//! the result size it states,
//! the bytes it copies out of its base,
//! and the bytes it inserts.
//! Why:
//! A delta is one format with no system call in it,
//! and it is refused whole when any number disagrees,
//! because a corrupt delta must never read past a buffer.
//! It stands apart from the pack entry that finds its bytes
//! (`one_offset_delta_commit.rs`),
//! so a reader meets the format once,
//! in one function with nothing else in it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function applyDelta(base: Uint8Array, delta: Uint8Array, limit: number): Uint8Array | undefined;
//! ```

/// What:
/// `const COPY_WHOLE_WINDOW: usize = 0x10000;` is the length a copy instruction means when it states none.
/// Why:
/// Git's pack format says a copy instruction with a length of zero copies 0x10000 bytes,
/// and the reader must use that number instead of treating the zero as "copy nothing".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COPY_WHOLE_WINDOW = 0x10000;
/// ```
const COPY_WHOLE_WINDOW: usize = 0x10000;

/// What:
/// `fn delta_size(delta: &[u8], cursor: &mut usize) -> Option<usize>` reads one size a delta states:
/// seven bits per byte,
/// the low seven bits first,
/// and the high bit of each byte says another byte follows.
/// `&mut usize` is a borrowed counter the callee advances,
/// so the reader knows where the next field starts.
/// Why:
/// The first size the delta states is its base's length and the second its result's length,
/// and both are read before a byte of the delta is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deltaSize(delta: Uint8Array, cursor: { at: number }): number | undefined {
///   let size = 0;
///   let shift = 0;
///   for (;;) {
///     const byte = delta[cursor.at];
///     if (byte === undefined) return undefined;
///     cursor.at += 1;
///     size |= (byte & 0x7f) * 2 ** shift;
///     if ((byte & 0x80) === 0) return size;
///     shift += 7;
///     if (shift > 56) return undefined;
///   }
/// }
/// ```
fn delta_size(
    delta: &[u8],
    cursor: &mut usize,
) -> Option<usize> {
    // What: `let mut size: usize = 0;` is the number being built (siblings: `u32` and `u64`; `usize` is what a length or an index is here).
    // Why: The value is read in seven-bit pieces and shifted into place below.
    let mut size: usize = 0;
    // What: `let mut shift: u32 = 0;` is how far the next seven bits are moved.
    // Why: Each byte carries the next-higher seven bits of the number.
    let mut shift: u32 = 0;
    loop {
        // What: `*delta.get(*cursor)?` reads the byte at the counter and advances nothing; `*` reads through the borrowed counter, and `?` gives up on the whole delta when the byte is not there.
        // Why: A delta that ends in the middle of a size is refused rather than read past.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = delta[cursor.at];
        // if (byte === undefined) return undefined;
        // ```
        let byte: u8 = *delta.get(*cursor)?;
        // What: `*cursor += 1;` advances the counter past the byte just read.
        // Why: The next field of the delta starts after this byte.
        *cursor += 1;
        // What: `usize::from(byte & 0x7f).checked_shl(shift)?` takes the low seven bits and moves them up by `shift`, giving up when that would leave the number's width.
        // Why: A size wider than the machine's length is not a size this reader uses.
        size |= usize::from(byte & 0x7f).checked_shl(shift)?;
        if byte & 0x80 == 0 {
            // What: `Some(size)` constructs the present variant of `Option`, the value-or-nothing type.
            // Why: The high bit clear means this byte was the number's last.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return size;
            // ```
            return Some(size);
        }
        shift += 7;
        if shift > 56 {
            // What: `None` is the absent variant of `Option` (siblings: `Some(value)`, and `Result<T, E>`, which carries a failure).
            // Why: More than nine seven-bit groups is no length Git writes, so the delta is refused.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
    }
}

/// What:
/// `pub(crate) fn apply_delta(base: &[u8], delta: &[u8], result_limit: usize) -> Option<Vec<u8>>` rebuilds the object a delta describes:
/// the base's bytes it copies,
/// the bytes it inserts,
/// and nothing else.
/// Why:
/// The reader hands Git nothing for an entry it can rebuild exactly,
/// and every number the delta states is checked,
/// so a corrupt delta cannot make the reader read past a buffer or build more than `result_limit` bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyDelta(base: Uint8Array, delta: Uint8Array, limit: number): Uint8Array | undefined {
///   const reader = { at: 0 };
///   if (deltaSize(delta, reader) !== base.length) return undefined;
///   const resultSize = deltaSize(delta, reader);
///   if (resultSize === undefined || resultSize > limit) return undefined;
///   const result: number[] = [];
///   while (reader.at < delta.length) { /* copy, insert, or refuse */ }
///   return result.length === resultSize ? Uint8Array.from(result) : undefined;
/// }
/// ```
pub(crate) fn apply_delta(
    base: &[u8],
    delta: &[u8],
    result_limit: usize,
) -> Option<Vec<u8>> {
    // What: `let mut cursor: usize = 0;` is how far into the delta the reader is.
    // Why: The sizes and the instructions are read one after another from this position.
    let mut cursor: usize = 0;
    // What: `delta_size(delta, &mut cursor)?` reads the first stated size; `&mut cursor` lends the counter so the callee may advance it.
    // Why: A delta over another base than the one the pack gave is not this delta.
    if delta_size(delta, &mut cursor)? != base.len() {
        // What: `None` with a plain `return` refuses the whole delta.
        // Why: The bytes on disk disagree with the base the reader holds.
        return None;
    }
    // What: `let result_size: usize = ...` binds the second stated size, the length of the object to build (siblings: `u64` for a number larger than an address; `usize` is what `Vec` allocates by).
    // Why: It is checked against the caller's limit before anything is allocated.
    let result_size: usize = delta_size(delta, &mut cursor)?;
    if result_size > result_limit {
        // What: `None` refuses the whole delta.
        // Why: An object larger than the reader confirms is Git's to build.
        return None;
    }
    // What: `Vec::with_capacity(result_size)` allocates room up front for the result (siblings: `&[u8]`, a borrowed view; `[u8; N]`, a fixed-size array; a `Vec` grows).
    // Why: The room is taken once, and it is exactly the size already bounded above.
    let mut result: Vec<u8> = Vec::with_capacity(result_size);
    while cursor < delta.len() {
        // What: `delta[cursor]` reads the instruction byte, whose top bit says copy from the base and whose lower bits say what to copy.
        // Why: Every instruction is either a copy of base bytes or an insertion of literal bytes.
        let op: u8 = delta[cursor];
        cursor += 1;
        if op & 0x80 != 0 {
            // What: `let mut offset: usize = 0;` is the position in the base the instruction copies from.
            // Why: The instruction carries only the bytes of that number it needs.
            let mut offset: usize = 0;
            // What: `let mut length: usize = 0;` is how many bytes the instruction copies.
            // Why: A length of zero means the whole 0x10000-byte window, as the constant above says.
            let mut length: usize = 0;
            for bit in 0..4 {
                if op & (1 << bit) != 0 {
                    // What: `*delta.get(cursor)?` reads the next byte of the copy's base position; `?` refuses a delta that ends here.
                    // Why: The instruction lists a byte only when its bit in `op` is set.
                    offset |= usize::from(*delta.get(cursor)?) << (8 * bit);
                    cursor += 1;
                }
            }
            for bit in 0..3 {
                if op & (0x10 << bit) != 0 {
                    // What: `*delta.get(cursor)?` reads the next byte of the copy's length.
                    // Why: A short length uses fewer bytes, and a delta that ends here is refused.
                    length |= usize::from(*delta.get(cursor)?) << (8 * bit);
                    cursor += 1;
                }
            }
            if length == 0 {
                // What: `length = COPY_WHOLE_WINDOW;` uses the length Git's format gives a copy that states none.
                // Why: A zero length would otherwise copy nothing and leave the result short.
                length = COPY_WHOLE_WINDOW;
            }
            // What: `base.get(offset..offset.checked_add(length)?)?` takes the copied bytes from the base, refusing an end past the base's length.
            // Why: The result is built only from bytes the base really holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = offset + length;
            // if (end > base.length) return undefined;
            // result.push(...base.slice(offset, end));
            // ```
            // Reject an oversized copy before the allocation can grow.
            if length > result_size.checked_sub(result.len())? {
                return None;
            }
            result.extend_from_slice(base.get(offset..offset.checked_add(length)?)?);
        } else if op != 0 {
            // What: `let end: usize = cursor.checked_add(usize::from(op))?;` is where this instruction's literal bytes end.
            // Why: The instruction byte itself is the count of bytes that follow it.
            if usize::from(op) > result_size.checked_sub(result.len())? {
                return None;
            }
            let end: usize = cursor.checked_add(usize::from(op))?;
            // What: `result.extend_from_slice(delta.get(cursor..end)?)` appends the literal bytes, refusing an end past the delta.
            // Why: An instruction that names more bytes than the delta holds is refused.
            result.extend_from_slice(delta.get(cursor..end)?);
            cursor = end;
        } else {
            // What: `return None;` refuses an instruction byte of zero.
            // Why: Git's format reserves zero, so a delta holding one is malformed.
            return None;
        }
    }
    if result.len() != result_size {
        // What: `return None;` refuses a delta that builds fewer bytes than it stated.
        // Why: A short result is not the object the delta describes.
        return None;
    }
    // What: `Some(result)` constructs the present variant of `Option`, wrapping the rebuilt bytes.
    // Why: Every number the delta stated agreed, so these are the object's bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Uint8Array.from(result);
    // ```
    return Some(result);
}
