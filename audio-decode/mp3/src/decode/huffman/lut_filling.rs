//! What:
//!     Two helpers that fill a Huffman lookup table from one codeword.
//!     `fill` writes one entry into every table slot whose leading bits are a codeword prefix.
//!     `apply_signs` turns a list of magnitudes into signed values from the sign-bit field that follows the codeword.
//!     For example a two-bit prefix in a four-bit table fills four slots,
//!     and magnitudes `[1, 1, 0]` with sign bits `10` become `[-1, +1, 0]`.
//! Why:
//!     The pair and quad table builders both expand codewords and apply signs;
//!     sharing these helpers keeps the bit layout identical between the two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function fill(lut: Uint16Array, bits: number, prefix: number, len: number, e: number): void;
//! function applySigns(mags: number[], signs: number, s: number): number[];
//! ```

/// What:
///     `fill(lut, bits, prefix, len, e)` writes `e` into every slot of `lut` whose top `len` bits equal `prefix`.
///     `lut: &mut [u16]` borrows the table mutably so this function can change it;
///     the sibling `&[u16]` would be read-only.
///     `bits` is the table width;
///     `prefix` is the codeword's bits;
///     `len` is its length;
///     and `e` is the packed pair or quad entry.
/// Why:
///     A codeword shorter than the table matches every continuation of its low bits;
///     filling that contiguous run lets one table load resolve the symbol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fill(lut: Uint16Array, bits: number, prefix: number, len: number, e: number): void {
///   const shift = bits - len;
///   const start = prefix << shift;
///   lut.fill(e, start, start + (1 << shift));
/// }
/// ```
pub(super) fn fill(
    lut: &mut [u16],
    bits: u32,
    prefix: u32,
    len: u32,
    e: u16,
) {
    // What:
    //     `shift` is how many low table bits remain free after the codeword;
    //     `start` is the first slot whose prefix is this codeword.
    //     `(prefix as usize) << shift` widens the prefix for indexing and moves it to the top bits.
    // Why:
    //     The table is indexed by the next `bits` stream bits;
    //     every number from `start` through `start + (1 << shift) - 1` shares this codeword prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shift = bits - len;
    // const start = prefix << shift;
    // ```
    let shift = bits - len;
    let start = (prefix as usize) << shift;
    // What:
    //     `lut[start..start + (1usize << shift)].fill(e);` borrows that slice of the table
    //     and writes `e` into every element.
    //     The slice range uses `usize` because slice indices must be pointer-sized.
    // Why:
    //     The whole matched run decodes to the same pair or quad entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = start; k < start + (1 << shift); k++) lut[k] = e;
    // ```
    lut[start..start + (1usize << shift)].fill(e);
}

/// What:
///     `apply_signs(mags, signs, s)` gives signs to a pair or quad's nonzero magnitudes.
///     `signs` holds the `s` sign bits packed most-significant-first,
///     one for each nonzero value in value order.
///     The generic const parameter `N` is the fixed array length (2 for a pair and 4 for a quad).
///     It returns a new `[i32; N]` with the same values signed.
/// Why:
///     The table builder precomputes signed entries for every possible sign-bit pattern;
///     one small function handles both pair and quad tables.
///     For example `mags = [1, 0, 1]` and `signs = 10` and `s = 2` produce `[1, 0, -1]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applySigns(mags: number[], signs: number, s: number): number[] {
///   const out = mags.slice();
///   let k = s;
///   for (let i = 0; i < out.length; i++) {
///     if (out[i] !== 0) {
///       k -= 1;
///       if (((signs >> k) & 1) === 1) out[i] = -out[i];
///     }
///   }
///   return out;
/// }
/// ```
pub(super) fn apply_signs<const N: usize>(
    mags: [i32; N],
    signs: u32,
    s: u32,
) -> [i32; N] {
    // What:
    //     `out` copies the magnitude array;
    //     arrays of `i32` are `Copy`, so `let mut out = mags;` duplicates it.
    //     `k` starts at the sign-bit count and counts down as nonzero values are signed.
    // Why:
    //     The sign bits are stored most-significant-first;
    //     counting down picks the next one for each nonzero magnitude.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = [...mags];
    // let k = s;
    // ```
    let mut out = mags;
    let mut k = s;
    // What:
    //     `for v in &mut out` visits each value as a mutable reference;
    //     `*v != 0` checks whether a sign bit exists for it.
    //     `k -= 1` moves to its sign bit and `(signs >> k) & 1 == 1` tests that bit;
    //     `*v = -*v` negates the value through the reference.
    // Why:
    //     Zero values have no sign bit in the stream;
    //     every other value takes the next bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < out.length; i++) {
    //   if (out[i] !== 0) {
    //     k -= 1;
    //     if (((signs >> k) & 1) === 1) out[i] = -out[i];
    //   }
    // }
    // ```
    for v in &mut out {
        if *v != 0 {
            k -= 1;
            if (signs >> k) & 1 == 1 {
                *v = -*v;
            }
        }
    }
    // What:
    //     `return out;` returns the signed copy to the table builder.
    // Why:
    //     The builder packs these signed values into a lookup entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}
