//! What:
//!     One `big_values` pair codebook and its slow reference reader.
//!     A pair codebook stores a square grid of `dim` by `dim` signed numbers.
//!     A Huffman symbol index `idx` in that grid means
//!     `x = idx / dim` and `y = idx % dim`.
//!     For example in a `dim = 2` table index 3 means `x = 1` and `y = 1`.
//!     When `linbits` is nonzero and a coordinate equals `dim - 1` (the largest grid value),
//!     the stream adds a `linbits`-wide unsigned escape number to it;
//!     this is how loud coefficients escape the small grid,
//!     for example `linbits = 4` and escape `0100` turns `1` into `5`.
//!     Then each nonzero coordinate reads one sign bit.
//! Why:
//!     The pair reader is the definition of one big-value symbol;
//!     the fast table decoder is tested against it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PairTable = { book: HuffBook; dim: number; linbits: number };
//! function readPair(table: PairTable, r: BitReader): [number, number];
//! ```

/// What:
///     `HuffBook` is the prefix-free codebook whose symbol index this table turns into grid coordinates.
/// Why:
///     The pair table stores only the grid size and escape width on top of the shared codebook lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { HuffBook } from './canonical_codebook.ts';
/// ```
use super::canonical_codebook::HuffBook;

/// What:
///     `BitReader` is the MSB-first bit cursor used by this slow reference reader.
///     Its sibling `BitCache` is the fast 64-bit window used by production.
/// Why:
///     Tests compare the fast path against this straightforward field-by-field reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `DIV_TAB: [[u8; 256]; 17]` is a compile-time table where row `d` entry `i` holds `i / d`.
///     Row 0 is unused;
///     rows 1 through 16 cover every pair table dimension,
///     and columns 0 through 255 cover every square index.
///     `[u8; 256]` is a fixed array of 256 bytes;
///     its siblings `Vec<u8>` (heap allocated) and `&[u8]` (borrowed) would add an atomic load or pointer chase.
/// Why:
///     Integer division costs tens of cycles and the old code ran it for every decoded pair;
///     one table load plus a multiply-subtract gives `x` and `y` without dividing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIV_TAB: Uint8Array[] = [/* row d holds i / d for i in 0..255 */];
/// ```
#[allow(clippy::cast_possible_truncation)]
const DIV_TAB: [[u8; 256]; 17] = {
    // What:
    //     `t` is the table being filled and `d` walks the divisor rows 1 through 16.
    // Why:
    //     `const` evaluation runs this loop while the program is compiled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t = Array.from({ length: 17 }, () => new Uint8Array(256));
    // ```
    let mut t = [[0u8; 256]; 17];
    let mut d = 1;
    while d < 17 {
        // What:
        //     `i` walks every possible pair index from 0 through 255;
        //     `t[d][i] = (i / d) as u8` stores the quotient as one byte.
        // Why:
        //     `i / d` is below 256 for every row so the narrowing cast cannot lose a bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 256; i++) t[d][i] = Math.trunc(i / d);
        // ```
        let mut i = 0;
        while i < 256 {
            t[d][i] = (i / d) as u8;
            i += 1;
        }
        d += 1;
    }
    t
};

/// What:
///     `PairTable` is one big-value codebook:
///     its `book` of codewords,
///     the square grid side `dim`,
///     and the escape width `linbits`.
///     `dim: u8` holds a side from 0 through 16;
///     its siblings `u16` and `usize` are wider than the small grid needs,
///     and `u8` keeps the table compact beside the other small fields.
///     `linbits: u8` holds an escape width from 0 through 13;
///     its siblings `u16` and `u32` are wider than needed.
/// Why:
///     ISO table selection picks one of 32 of these static values;
///     the reader needs the grid and escape rules from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PairTable = { book: HuffBook; dim: number; linbits: number };
/// ```
pub struct PairTable {
    /// What:
    ///     `book` maps stream bits to a symbol index.
    /// Why:
    ///     The index then splits into the pair coordinates inside the square grid.
    pub book: HuffBook,
    /// What:
    ///     `dim` is the grid side length,
    ///     zero for the unused empty tables.
    /// Why:
    ///     One pair index runs from 0 through `dim * dim - 1`.
    pub dim: u8,
    /// What:
    ///     `linbits` is how many extra bits add to a coordinate at `dim - 1`,
    ///     or zero when the table has no escape.
    /// Why:
    ///     Loud coefficients use this escape instead of a much larger codebook.
    pub linbits: u8,
}

/// What:
///     The `impl PairTable` block holds the slow one-pair reader.
/// Why:
///     It is the readable reference for the fused table path and for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PairTable {
///   read(r: BitReader): [number, number];
/// }
/// ```
impl PairTable {
    /// What:
    ///     `read(&self, r)` decodes one `(x, y)` pair from `r`:
    ///     codebook symbol index to coordinates,
    ///     linbits escape on the maximum coordinate,
    ///     then one sign bit for each nonzero coordinate.
    ///     It returns `(0, 0)` for the empty table or an invalid codeword.
    /// Why:
    ///     This is the direct definition the fast decoder is compared against.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readPair(table: PairTable, r: BitReader): [number, number] {
    ///   if (table.dim === 0) return [0, 0];
    ///   const idx = table.book.decodeIndex(r);
    ///   if (idx === undefined) return [0, 0];
    ///   let x = Math.floor(idx / table.dim);
    ///   let y = idx % table.dim;
    ///   const max = table.dim - 1;
    ///   if (table.linbits > 0 && x === max) x += r.read(table.linbits);
    ///   if (x !== 0 && r.read(1) === 1) x = -x;
    ///   if (table.linbits > 0 && y === max) y += r.read(table.linbits);
    ///   if (y !== 0 && r.read(1) === 1) y = -y;
    ///   return [x, y];
    /// }
    /// ```
    // The symbol index is below 256 and linbits below 14,
    // so every narrowing cast below is exact.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read(
        &self,
        r: &mut BitReader,
    ) -> (i32, i32) {
        // What:
        //     `if self.dim == 0` catches the empty ISO table;
        //     `return (0, 0)` is the zero pair in a two-element tuple.
        // Why:
        //     An empty table consumes no bits and stands for silence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.dim === 0) return [0, 0];
        // ```
        if self.dim == 0 {
            return (0, 0);
        }
        // What:
        //     `let Some(idx) = self.book.decode_index(r) else { return (0, 0); };`
        //     uses `let ... else` to bind the symbol index on success;
        //     `decode_index` returns an `Option<usize>` whose `None` variant means corrupt bits.
        //     On `None` the reader advances as the codebook decoder requires and returns the zero pair.
        // Why:
        //     A malformed stream must not crash;
        //     it decodes to zeros and keeps the bit position consistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idx = self.book.decodeIndex(r);
        // if (idx === undefined) return [0, 0];
        // ```
        let Some(idx) = self.book.decode_index(r) else {
            return (0, 0);
        };
        // What:
        //     `d` widens `self.dim` to `usize` for array indexing and subtraction.
        // Why:
        //     `DIV_TAB` is indexed by rows of length 256.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.dim;
        // ```
        let d = self.dim as usize;
        // What:
        //     `DIV_TAB[d.min(16)][idx & 0xFF]` reads `idx / d`.
        //     `.min(16)` keeps the row index inside the 17-row table without a bounds check;
        //     `idx & 0xFF` masks the index to its eight-bit range.
        //     `i32::from(...)` widens the byte to a signed coefficient;
        //     `y = (idx - x as usize * d) as i32` recovers the remainder by multiply-subtract.
        // Why:
        //     The old path divided per codeword, which is slow on the hottest decode stage;
        //     one table load is exact because `dim <= 16` and `idx < dim * dim <= 256`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let x = DIV_TAB[Math.min(d, 16)][idx & 0xFF];
        // let y = idx - x * d;
        // ```
        let mut x = i32::from(DIV_TAB[d.min(16)][idx & 0xFF]);
        let mut y = (idx - x as usize * d) as i32;
        // What:
        //     `maxc` is the largest grid coordinate, `dim - 1`.
        // Why:
        //     Only a coordinate equal to `maxc` triggers the linbits escape in ISO tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxc = self.dim - 1;
        // ```
        let maxc = i32::from(self.dim) - 1;
        // What:
        //     `if self.linbits > 0 && x == maxc` tests for an escaped `x`;
        //     `x += r.read(u32::from(self.linbits)) as i32` adds the unsigned escape bits.
        //     `u32::from` widens the width for `read`;
        //     `as i32` converts the unsigned read to a signed integer that stays small.
        // Why:
        //     This is how a value above the grid maximum is represented.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.linbits > 0 && x === maxc) x += r.read(self.linbits);
        // ```
        if self.linbits > 0 && x == maxc {
            x += r.read(u32::from(self.linbits)) as i32;
        }
        // What:
        //     `if x != 0 && r.read(1) == 1` reads the sign bit only for a nonzero value;
        //     `x = -x` turns the magnitude negative.
        // Why:
        //     Zero has no sign bit in the stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (x !== 0 && r.read(1) === 1) x = -x;
        // ```
        if x != 0 && r.read(1) == 1 {
            x = -x;
        }
        // What:
        //     These lines repeat the escape test and sign read for `y`.
        // Why:
        //     The ISO pair stream orders `x`'s escape and sign before `y`'s.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.linbits > 0 && y === maxc) y += r.read(self.linbits);
        // if (y !== 0 && r.read(1) === 1) y = -y;
        // ```
        if self.linbits > 0 && y == maxc {
            y += r.read(u32::from(self.linbits)) as i32;
        }
        if y != 0 && r.read(1) == 1 {
            y = -y;
        }
        // What:
        //     `return (x, y);` hand back the two signed coordinates as a tuple.
        // Why:
        //     The caller writes them into consecutive spectrum lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [x, y];
        // ```
        return (x, y);
    }
}
