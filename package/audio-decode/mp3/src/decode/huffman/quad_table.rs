//! What:
//!     One `count1` quad codebook and its slow reference reader.
//!     A count1 symbol is four values `(v, w, x, y)` that are each -1 or 0 or +1.
//!     The four-bit symbol index holds the four magnitudes:
//!     bit 3 is whether `v` is nonzero and bit 0 is whether `y` is nonzero.
//!     For example index 10 is binary `1010` so `(v, w, x, y)` has magnitudes `(1, 0, 1, 0)`.
//!     One sign bit follows each nonzero value in order.
//! Why:
//!     `fast_decode_matches_reference` and `quad_decode_bits_and_signs` in `huffman_tests.rs`
//!     test the fast quad table against this readable reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type QuadTable = { book: HuffBook };
//! function readQuad(q: QuadTable, r: BitReader): [number, number, number, number];
//! ```

/// What:
///     `HuffBook` maps stream bits to the four-bit quad index.
/// Why:
///     The quad table adds no fields to the codebook.
///     It only names the four-value interpretation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { HuffBook } from './canonical_codebook.ts';
/// ```
use super::canonical_codebook::HuffBook;

/// What:
///     `BitReader` is the slow MSB-first bit cursor used by the test and fuzz reference reader.
/// Why:
///     `quad_decode_bits_and_signs` and `fast_decode_matches_reference` in `huffman_tests.rs` read quads
///     through this test-only cursor;
///     the production fast table reads a whole quad through `BitCache`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
#[cfg(test)]
use crate::bitio::BitReader;

/// What:
///     `QuadTable` is one count1 codebook,
///     holding a 16-entry `HuffBook` whose symbol index is the four value bits.
/// Why:
///     Two ISO tables code count1 values differently;
///     wrapping each codebook in this type lets the decoder name quad tables and pair tables apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QuadTable = { book: HuffBook };
/// ```
pub struct QuadTable {
    /// What:
    ///     `book` maps the next stream bits to an index from 0 through 15.
    /// Why:
    ///     The four bits of that index are the magnitudes of the four output values.
    pub book: HuffBook,
}

/// What:
///     The `impl QuadTable` block holds the slow one-quad reference reader.
/// Why:
///     Tests check the fast quad table against this plain bit-by-bit version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class QuadTable {
///   read(r: BitReader): [number, number, number, number];
/// }
/// ```
impl QuadTable {
    /// What:
    ///     `read(&self, r)` decodes one `(v, w, x, y)` quad from `r`.
    ///     It turns the symbol index's four bits into magnitudes of 0 or 1,
    ///     then reads one sign bit for each nonzero value in order.
    ///     It is compiled only for tests because production uses the flat quad table.
    /// Why:
    ///     `quad_decode_bits_and_signs` and `fast_decode_matches_reference` in `huffman_tests.rs`
    ///     check the production table against this definition for every codeword and sign pattern;
    ///     this reader exists only in test builds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readQuad(table: QuadTable, r: BitReader): [number, number, number, number] {
    ///   const idx = table.book.decodeIndex(r) ?? 0;
    ///   const q = [(idx & 8) ? 1 : 0, (idx & 4) ? 1 : 0, (idx & 2) ? 1 : 0, (idx & 1) ? 1 : 0];
    ///   for (let i = 0; i < 4; i++) if (q[i] !== 0 && r.read(1) === 1) q[i] = -q[i];
    ///   return q;
    /// }
    /// ```
    #[cfg(test)]
    pub(super) fn read(
        &self,
        r: &mut BitReader,
    ) -> (i32, i32, i32, i32) {
        // What:
        //     `decode_index(r).unwrap_or(0)` reads the symbol index and replaces a failed lookup with zero.
        //     `Option::unwrap_or(0)` extracts the value inside `Some` or returns the given fallback when `None`.
        // Why:
        //     A corrupt codebook prefix counts as the all-zero quad rather than stopping the frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idx = self.book.decodeIndex(r) ?? 0;
        // ```
        let idx = self.book.decode_index(r).unwrap_or(0);
        // What:
        //     `q` is a four-element sorted array of `i32` magnitudes;
        //     each expression tests one bit of `idx` and converts the boolean to 0 or 1 with `i32::from`.
        //     The `mut` allows the sign loop below to negate entries.
        // Why:
        //     The four output values start as magnitudes and become signed after their sign bits are read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const q = [(idx & 8) !== 0 ? 1 : 0, (idx & 4) !== 0 ? 1 : 0, (idx & 2) !== 0 ? 1 : 0, (idx & 1) !== 0 ? 1 : 0];
        // ```
        let mut q = [
            i32::from(idx & 8 != 0),
            i32::from(idx & 4 != 0),
            i32::from(idx & 2 != 0),
            i32::from(idx & 1 != 0),
        ];
        // What:
        //     `for v in &mut q` walks the four entries by mutable reference;
        //     `*v != 0` tests whether the value has a sign bit,
        //     and `r.read(1) == 1` reads the sign bit;
        //     `*v = -*v` negates it through the reference.
        // Why:
        //     Only nonzero values carry a sign bit;
        //     values stay in output order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < q.length; i++) if (q[i] !== 0 && r.read(1) === 1) q[i] = -q[i];
        // ```
        for v in &mut q {
            if *v != 0 && r.read(1) == 1 {
                *v = -*v;
            }
        }
        // What:
        //     `return q.into();` converts the `[i32; 4]` array into the function's four-element tuple return type.
        //     The `.into()` call uses Rust's `From` conversion between the array and the tuple.
        // Why:
        //     The caller writes the four values into four consecutive spectrum lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [q[0], q[1], q[2], q[3]];
        // ```
        return q.into();
    }
}
