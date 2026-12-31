//! What:
//!     Builders and caches for the flat lookup tables of the two count1 quad codebooks.
//!     A quad entry packs a 4-bit bit count and four 2-bit signed values into a `u16`.
//!     The values are -1 or 0 or +1 and the sign bits follow the codeword in the stream.
//!     For example quad codebook B codeword `0101` is index 10 = `(1, 0, 1, 0)`;
//!     sign bits `10` make it `(-1, 0, +1, 0)`.
//! Why:
//!     One 10-bit table lookup resolves a whole quad and its signs;
//!     the two tables are built once and shared by every frame.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function fastQuad(useB: boolean): Uint16Array;
//! ```

/// What:
///     `OnceLock` is the cell that holds each built quad table after first use.
///     Its siblings `LazyLock` and `static mut` also hold process-wide values;
///     `OnceLock` stores safely from any thread and gives a shared reference.
/// Why:
///     Both quad tables are built lazily and then read for every count1 quad.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into JavaScript's lazy module state for the two cached tables.
/// ```
use std::sync::OnceLock;

/// What:
///     `QUAD_A` and `QUAD_B` are the two ISO count1 codebooks.
/// Why:
///     Table selection chooses one of them to build the flat lookup table from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QUAD_A, QUAD_B } from '../codebooks.ts';
/// ```
use super::super::codebooks::{
    QUAD_A,
    QUAD_B,
};

/// What:
///     `apply_signs` gives signs to the four quad magnitudes and `fill` writes a codeword run into the table.
/// Why:
///     The builder enumerates every sign pattern with these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { applySigns, fill } from './lut_filling.ts';
/// ```
use super::lut_filling::{
    apply_signs,
    fill,
};

/// What:
///     `QuadTable` is the canonical quad codebook whose codes are expanded here.
/// Why:
///     The builder reads its 16 codewords and lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QuadTable } from './quad_table.ts';
/// ```
use super::quad_table::QuadTable;

/// What:
///     `QUAD_BITS: u32` is the quad table width of 10 bits:
///     the longest quad codeword (6 bits) plus four sign bits.
///     Its siblings `u8` and `usize` also hold 10;
///     `u32` matches shift counts and peeks.
/// Why:
///     Every quad codeword with all its sign bits fits in one 10-bit lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUAD_BITS = 10;
/// ```
pub(super) const QUAD_BITS: u32 = 10;

/// What:
///     `fast_quad(b)` returns the cached flat table for quad codebook B when `b` is true,
///     and for codebook A when `b` is false.
///     `bool` is the side information's one-bit table selection;
///     its sibling `u8` would carry the same one bit but need masking.
/// Why:
///     Both the fast decoder and its tests need one shared table per count1 codebook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fastQuad(b: boolean): Uint16Array {
///   return caches[b ? 1 : 0].getOrInit(() => buildQuad(b ? QUAD_B : QUAD_A));
/// }
/// ```
pub(super) fn fast_quad(b: bool) -> &'static [u16; 1 << QUAD_BITS] {
    /// What:
    ///     `T` is the static pair of empty cache cells shared by every decode call.
    /// Why:
    ///     One cell per quad codebook keeps each built table alive for the process.
    static T: [OnceLock<Box<[u16; 1 << QUAD_BITS]>>; 2] = [const { OnceLock::new() }; 2];
    // What:
    //     `usize::from(b)` turns the boolean into index 0 or 1;
    //     the loop returns `T[index].get()` when the table is stored;
    //     otherwise it calls `set(build_quad(...))` and checks again;
    //     `if b { &QUAD_B } else { &QUAD_A }` borrows the chosen canonical codebook.
    // Why:
    //     The side information picks one of two fixed codebooks;
    //     the cache avoids rebuilding it per frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { const t = T[b ? 1 : 0].get(); if (t) return t; T[b ? 1 : 0].set(buildQuad(b ? QUAD_B : QUAD_A)); }
    // ```
    let codebook = if b { &QUAD_B } else { &QUAD_A };
    loop {
        if let Some(table) = T[usize::from(b)].get() {
            return table;
        }
        let _ = T[usize::from(b)].set(build_quad(codebook));
    }
}

/// What:
///     `build_quad(q)` turns one `QuadTable` into a 1024-entry `Box<[u16]>` lookup table.
///     For each of the 16 codewords it reads the four magnitude bits,
///     counts how many values are nonzero (`s`),
///     and enumerates every sign pattern from 0 through `2^s - 1`.
///     Each pattern is packed with the bit count and four two-bit signed values,
///     then filled into the slots for its codeword and sign bits.
/// Why:
///     The hot loop reads one entry and writes four signed values without testing signs itself.
///     `Box<[u16; 1024]>` is a heap-allocated fixed array;
///     its sibling `[u16; 1024]` on the stack would be copied;
///     `Vec<u16>` would keep spare capacity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildQuad(q: QuadTable): Uint16Array {
///   const lut = new Uint16Array(1 << QUAD_BITS);
///   for (let idx = 0; idx < q.book.codes.length; idx++) {
///     const code = q.book.codes[idx]; const len = q.book.lens[idx];
///     const mags = [(idx & 8) ? 1 : 0, (idx & 4) ? 1 : 0, (idx & 2) ? 1 : 0, (idx & 1) ? 1 : 0];
///     const s = popcount(idx);
///     for (let sb = 0; sb < (1 << s); sb++) {
///       const v = applySigns(mags, sb, s);
///       let e = len + s;
///       for (let k = 0; k < 4; k++) e |= (v[k] & 3) << (4 + 2 * k);
///       fill(lut, QUAD_BITS, (code << s) | sb, len + s, e);
///     }
///   }
///   return lut;
/// }
/// ```
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn build_quad(q: &QuadTable) -> Box<[u16; 1 << QUAD_BITS]> {
    // What:
    //     `lut` allocates 1024 zero entries on the heap;
    //     zero entries stay unused or escape slots.
    // Why:
    //     The table is indexed by 10 stream bits and written once while building.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lut = new Uint16Array(1 << QUAD_BITS);
    // ```
    let mut lut = Box::new([0u16; 1 << QUAD_BITS]);
    // What:
    //     `q.book.codes.iter().zip(q.book.lens.iter()).enumerate()` walks each symbol with index `idx`.
    // Why:
    //     The index's four bits are the magnitudes and its bit count is the number of sign bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let idx = 0; idx < q.book.codes.length; idx++) { const code = q.book.codes[idx]; const len = q.book.lens[idx]; }
    // ```
    for (idx, (&code, &len)) in q.book.codes.iter().zip(q.book.lens.iter()).enumerate() {
        // What:
        //     `len_bits` widens the bit length;
        //     `mags` builds the four magnitudes from the index bits 3 down to 0.
        // Why:
        //     Magnitudes are 0 or 1 before the sign loop signs them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lenBits = len;
        // const mags = [(idx & 8) ? 1 : 0, (idx & 4) ? 1 : 0, (idx & 2) ? 1 : 0, (idx & 1) ? 1 : 0];
        // ```
        let len_bits = u32::from(len);
        let mags = [
            i32::from(idx & 8 != 0),
            i32::from(idx & 4 != 0),
            i32::from(idx & 2 != 0),
            i32::from(idx & 1 != 0),
        ];
        // What:
        //     `s` is the number of set bits in the index, found by `count_ones()`;
        //     it is how many sign bits follow this quad codeword.
        // Why:
        //     Each nonzero magnitude needs one sign bit;
        //     zero magnitudes need none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s = popcount(idx);
        // ```
        let s = (idx as u32).count_ones();
        // What:
        //     `for sb in 0..(1u32 << s)` walks every sign-bit pattern;
        //     `apply_signs(mags, sb, s)` gives the four values their signs.
        // Why:
        //     The table stores one entry for each possible sign pattern so the stream lookup needs no loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let sb = 0; sb < (1 << s); sb++) { const v = applySigns(mags, sb, s); }
        // ```
        for sb in 0..(1u32 << s) {
            let v = apply_signs(mags, sb, s);
            // What:
            //     `e` starts with the total bit count `len_bits + s`;
            //     the inner loop ORs each signed value masked to two bits into fields starting at bit 4.
            //     A value of -1 is stored as binary 11 in its two-bit field.
            // Why:
            //     The hot decoder shifts each field out as a signed 2-bit value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let e = lenBits + s;
            // for (let k = 0; k < 4; k++) e |= (v[k] & 3) << (4 + 2 * k);
            // ```
            let mut e = (len_bits + s) as u16;
            for (k, &vk) in v.iter().enumerate() {
                e |= (vk as u16 & 3) << (4 + 2 * k);
            }
            // What:
            //     `fill` writes that entry into every table slot whose leading bits are the codeword followed by sign pattern `sb`.
            //     `&mut *lut` reborrows the boxed array as a mutable slice.
            // Why:
            //     One lookup on those bits returns the four signed values.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fill(lut, QUAD_BITS, (code << s) | sb, lenBits + s, e);
            // ```
            fill(
                &mut *lut,
                QUAD_BITS,
                (u32::from(code) << s) | sb,
                len_bits + s,
                e,
            );
        }
    }
    // What:
    //     `return lut;` returns the finished heap-allocated table to its `OnceLock`.
    // Why:
    //     Every later quad decode indexes this stored array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lut;
    // ```
    return lut;
}
