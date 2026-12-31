//! What:
//!     Where decoded spectrum values go.
//!     `LineSink` is the small trait the decode loop writes through:
//!     `put` stores one value and `put_pair` and `put_quad` unpack packed table entries.
//!     `IntSink` simply writes integer coefficients into a 576-element array.
//!     `DeqSink` writes dequantized floats straight into the caller's spectrum buffer,
//!     choosing each line's scalefactor band from precomputed long-block scales.
//!     For example the packed pair `(-1, +1)` becomes two integers in `IntSink`
//!     or two floats multiplied by the current band's scale in `DeqSink`.
//! Why:
//!     One monomorphised decode loop serves both plain coefficient decoding and the fused long-block requantizer.
//!     Integer output keeps the old exact code path and float output avoids a second pass over the spectrum.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface LineSink { put(i: number, v: number): void; putPair(i: number, e: number): void; putQuad(i: number, e: number): void; clear4(i: number): void; zero(from: number, to: number): void; }
//! class IntSink { constructor(out: Int32Array); }
//! class DeqSink { constructor(out: Float32Array, scales: number[], off: Uint16Array); }
//! ```

/// What:
///     `OnceLock` is the cell that stores the small power table on first use.
///     Its siblings `LazyLock` and `static mut` also hold process-wide values;
///     `OnceLock` safely stores once and gives a shared reference.
/// Why:
///     The 32 small powers are computed once from the main power table and reused by every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into JavaScript's lazy module state for one cached small table.
/// ```
use std::sync::OnceLock;

/// What:
///     `GRANULE_LINES` is the fixed 576-line size of one granule and channel.
/// Why:
///     Both sinks write into a 576-element spectrum and define their slice bounds against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES } from '../frame.ts';
/// ```
use crate::frame::GRANULE_LINES;

/// What:
///     `powers` holds the precomputed `|x|^(4/3)` low table;
///     `LOW` is that table's fixed length.
/// Why:
///     `small_powers` builds the signed 32-entry table from it and `DeqSink` holds the table for odd values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { powers, LOW } from '../powers.ts';
/// ```
use crate::powers::{
    self,
    LOW,
};

/// What:
///     `LineSink` is the destination of the shared decode loop.
///     `put` stores one signed value,
///     `put_pair` unpacks two values from a plain pair entry,
///     `put_quad` unpacks four values from a quad entry,
///     `clear4` zeroes four lines after a dropped straddling quad,
///     and `zero` zeroes a whole region coded with the empty book.
///     `&mut self` lends the sink mutably so methods can write through it;
///     the sibling `&self` would be read-only.
/// Why:
///     The decode loop is generic over this trait and rustc compiles a separate copy for each sink,
///     so the integer path pays no virtual call or branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LineSink {
///   put(i: number, v: number): void;
///   putPair(i: number, e: number): void;
///   putQuad(i: number, e: number): void;
///   clear4(i: number): void;
///   zero(from: number, to: number): void;
/// }
/// ```
pub(super) trait LineSink {
    /// What:
    ///     `put(&mut self, i, v)` writes one signed value at spectrum line `i`.
    ///     `i: usize` indexes the line;
    ///     its sibling `u32` would need widening for slice indexing.
    /// Why:
    ///     Escape pairs and single values can be written directly without a packed helper.
    fn put(
        &mut self,
        i: usize,
        v: i32,
    );
    /// What:
    ///     `put_pair(&mut self, i, e)` unpacks two signed five-bit values from plain pair entry `e` and writes lines `i` and `i + 1`.
    ///     `entry = i32::from(e)` widens the unsigned packed entry;
    ///     `(entry << 22) >> 27` moves `x`'s five bits to the top and sign-extends them;
    ///     `(entry << 17) >> 27` does the same for `y`.
    /// Why:
    ///     The default implementation serves sinks that do not care about band boundaries;
    ///     `DeqSink` overrides it to scale both lines in one band check.
    ///     For example entry bits `x = 31` (minus one) decode to `-1`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putPair(i: number, e: number): void {
    ///   const entry = e | 0;
    ///   this.put(i, (entry << 22) >> 27);
    ///   this.put(i + 1, (entry << 17) >> 27);
    /// }
    /// ```
    #[inline]
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        // What:
        //     `entry` widens the packed `u16` into `i32` so signed shifts work;
        //     the two `self.put` calls write `x` and `y` extracted by left shift and arithmetic right shift.
        // Why:
        //     The packed entry stores each signed coordinate in five-bit two's complement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = e | 0;
        // this.put(i, (entry << 22) >> 27);
        // this.put(i + 1, (entry << 17) >> 27);
        // ```
        let entry = i32::from(e);
        self.put(i, (entry << 22) >> 27);
        self.put(i + 1, (entry << 17) >> 27);
    }
    /// What:
    ///     `put_quad(&mut self, i, e)` unpacks four signed two-bit values from quad entry `e` and writes lines `i` through `i + 3`.
    ///     The shifts `26` and `24` and `22` and `20` followed by arithmetic shift `30` put each value at the sign bit and extend it.
    /// Why:
    ///     The default sink writes raw -1 or 0 or +1 values;
    ///     `DeqSink` overrides it to use the precomputed `UNITS` table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putQuad(i: number, e: number): void {
    ///   const entry = e | 0;
    ///   this.put(i, (entry << 26) >> 30);
    ///   this.put(i + 1, (entry << 24) >> 30);
    ///   this.put(i + 2, (entry << 22) >> 30);
    ///   this.put(i + 3, (entry << 20) >> 30);
    /// }
    /// ```
    #[inline]
    fn put_quad(
        &mut self,
        i: usize,
        e: u16,
    ) {
        // What:
        //     `entry` widens the entry;
        //     each line gets one two-bit two's-complement field starting at bit 4 of the packed value.
        // Why:
        //     Four count1 values each need one of -1, 0, or +1;
        //     sign extension of each field produces the exact signed value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = e | 0;
        // this.put(i, (entry << 26) >> 30);
        // this.put(i + 1, (entry << 24) >> 30);
        // this.put(i + 2, (entry << 22) >> 30);
        // this.put(i + 3, (entry << 20) >> 30);
        // ```
        let entry = i32::from(e);
        self.put(i, (entry << 26) >> 30);
        self.put(i + 1, (entry << 24) >> 30);
        self.put(i + 2, (entry << 22) >> 30);
        self.put(i + 3, (entry << 20) >> 30);
    }
    /// What:
    ///     `clear4(&mut self, i)` zeroes lines `i` through `i + 3` after the decoder drops a straddling quad.
    /// Why:
    ///     The quad may have written values before the budget check discovered it overran.
    fn clear4(
        &mut self,
        i: usize,
    );
    /// What:
    ///     `zero(&mut self, from, to)` writes zeros to lines `from..to` for a region coded with the empty book.
    /// Why:
    ///     The empty codebook still fills its whole line region with zeros,
    ///     which lets the fast decoder skip a per-pair loop.
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    );
}

/// What:
///     `IntSink<'a>` is the integer destination:
///     it owns a mutable borrow of the caller's 576-element coefficient array.
///     `'a` is the borrow lifetime;
///     `&'a mut [i32; GRANULE_LINES]` is a mutable reference to a fixed-size array on the caller's stack.
/// Why:
///     `decode` returns the same array it fills;
///     borrowing it through the sink avoids copying 576 coefficients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class IntSink { constructor(private out: Int32Array) {} }
/// ```
pub(super) struct IntSink<'a>(
    /// What:
    ///     The borrowed 576-element coefficient array this sink writes into.
    /// Why:
    ///     `decode` fills the caller's array and returns it after decoding.
    pub(super) &'a mut [i32; GRANULE_LINES],
);

/// What:
///     The `impl LineSink for IntSink` block writes decoded values directly into the borrowed array.
/// Why:
///     This is the plain pre-requantization path used by short blocks and tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // IntSink implements LineSink by assigning out[i] = v.
/// ```
impl LineSink for IntSink<'_> {
    /// What:
    ///     `put` writes `v` at line `i` through the mutable borrow.
    /// Why:
    ///     A directly decoded integer value is stored as is.
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        // What:
        //     `self.0[i] = v;` indexes the borrowed array through the tuple field and writes the value.
        // Why:
        //     The caller reads the finished array after decode returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.out[i] = v;
        // ```
        self.0[i] = v;
    }
    /// What:
    ///     `clear4` fills the four-line slice with integer zeros.
    /// Why:
    ///     A dropped straddling quad must leave no values behind.
    fn clear4(
        &mut self,
        i: usize,
    ) {
        // What:
        //     `self.0[i..i + 4]` borrows four consecutive elements and `.fill(0)` overwrites them.
        // Why:
        //     One range fill replaces four separate stores.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.out.fill(0, i, i + 4);
        // ```
        self.0[i..i + 4].fill(0);
    }
    /// What:
    ///     `zero` fills the region `from..to` with integer zeros.
    /// Why:
    ///     An empty pair table covers its whole line range without moving the bit cursor.
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    ) {
        // What:
        //     `self.0[from..to]` borrows the region and `.fill(0)` writes zeros everywhere in it.
        // Why:
        //     The decoder promises every line below its rzero count was written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.out.fill(0, from, to);
        // ```
        self.0[from..to].fill(0);
    }
}

/// What:
///     `UNITS: [[f32; 4]; 256]` maps an eight-bit packed quad value field to its four floats.
///     Each two-bit group encodes 0 as 0.0 and 1 as 1.0 and 2 as 0.0 and 3 as -1.0.
///     The outer array is fixed at 256 possible two-byte value combinations;
///     its siblings `Vec<[f32; 4]>` (heap) and `&[[f32; 4]]` (borrowed) would add indirection or an owner.
/// Why:
///     `DeqSink::put_quad` turns the four decoded values into scaled floats with one table index and four multiplies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNITS: number[][] = Array.from({ length: 256 }, (_, e) => [
///   [0, 1, 0, -1][e & 3], [0, 1, 0, -1][(e >> 2) & 3], [0, 1, 0, -1][(e >> 4) & 3], [0, 1, 0, -1][e >> 6],
/// ]);
/// ```
static UNITS: [[f32; 4]; 256] = {
    // What:
    //     `of` maps a two-bit value 0 through 3 to 0.0 or 1.0 or 0.0 or -1.0;
    //     `t` is the 256-row output array being filled and `e` walks its rows.
    // Why:
    //     Computing every row at compile time makes the decode path a single lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const of = [0, 1, 0, -1];
    // const t = Array.from({ length: 256 }, () => [0, 0, 0, 0]);
    // ```
    let of = [0.0, 1.0, 0.0, -1.0];
    let mut t = [[0.0; 4]; 256];
    let mut e = 0;
    while e < 256 {
        // What:
        //     `t[e]` builds the four floats from four two-bit slices of the row index `e`.
        // Why:
        //     Each row matches the value bits of one packed quad entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // t[e] = [of[e & 3], of[(e >> 2) & 3], of[(e >> 4) & 3], of[e >> 6]];
        // e += 1;
        // ```
        t[e] = [of[e & 3], of[e >> 2 & 3], of[e >> 4 & 3], of[e >> 6]];
        e += 1;
    }
    // What:
    //     `t` is the static table value.
    // Why:
    //     The compile-time evaluator stores it as read-only data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return t;
    // ```
    t
};

/// What:
///     `small_powers()` returns a 32-entry table of `sign(v) * |v|^(4/3)` for five-bit two's-complement pair values.
///     Values 0 through 15 index positive powers directly;
///     values 16 through 31 represent -16 through -1 and read the negative power for `32 - v`.
///     It returns `&'static [f64; 32]` which is a shared slice of the static table.
/// Why:
///     A packed pair entry stores signed five-bit values;
///     looking up the already-computed power avoids a floating-point power call for every pair.
///     For example code 31 means -1 and reads `-pow[1] = -1.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function smallPowers(): Float64Array {
///   return cache ??= Float64Array.from({ length: 32 }, (_, v) => v < 16 ? pow[v] : -pow[32 - v]);
/// }
/// ```
pub(super) fn small_powers() -> &'static [f64; 32] {
    /// What:
    ///     `T` is the static cache cell that holds the built 32-entry power table.
    /// Why:
    ///     Every sink construction asks for the same table.
    static T: OnceLock<[f64; 32]> = OnceLock::new();
    // What:
    //     `T.get_or_init(|| { ... })` builds the table once and returns a reference to it;
    //     `pow` borrows the main low power table,
    //     and `std::array::from_fn(|v| ...)` builds each of 32 entries by index.
    // Why:
    //     The table depends only on the fixed low power table and lives for the whole process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T.getOrInit(() => {
    //   const pow = powers.low();
    //   return Array.from({ length: 32 }, (_, v) => v < 16 ? pow[v] : -pow[32 - v]);
    // });
    // ```
    return T.get_or_init(build_small_powers);
}

/// What:
///     `build_small_powers()` builds the 32-entry signed power table from the crate low power table.
/// Why:
///     `small_powers` hands this named function to `OnceLock::get_or_init` without a capturing closure.
fn build_small_powers() -> [f64; 32] {
    // What:
    //     `pow` borrows the low power table;
    //     `table` is a zeroed 32-entry array that the loop fills.
    // Why:
    //     Every pair entry power is copied from this table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pow = powers.low(); const table = new Float64Array(32);
    // ```
    let pow = powers::low();
    let mut table = [0.0f64; 32];
    // What:
    //     `for v in 0..32` walks all five-bit values;
    //     values below 16 read the positive power and values 16 through 31 negate `pow[32 - v]`.
    // Why:
    //     Five-bit two's complement stores negative values in the upper half.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 32; v++) table[v] = v < 16 ? pow[v] : -pow[32 - v];
    // ```
    for v in 0..32 {
        table[v] = if v < 16 {
            pow[v]
        } else {
            -pow[32 - v]
        };
    }
    // What:
    //     `return table;` hands the filled array to the `OnceLock`.
    // Why:
    //     Every later sink borrows this stored table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return table;
    // ```
    return table;
}
/// What:
///     `pair_powers(small, e)` returns the two `sign(v) * |v|^(4/3)` powers for the signed values in plain pair entry `e`.
///     `small: &[f64; 32]` borrows the small power table;
///     `e: u16` is the packed pair entry.
/// Why:
///     `DeqSink::put_pair` scales both values by their own band's scale without decoding them to integers first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pairPowers(small: Float64Array, e: number): [number, number] {
///   return [small[(e >> 5) & 31], small[(e >> 10) & 31]];
/// }
/// ```
#[inline]
pub(super) fn pair_powers(
    small: &[f64; 32],
    e: u16,
) -> [f64; 2] {
    // What:
    //     `at` is a small closure taking a shift count and reading one five-bit field from `e` in `small`.
    //     It captures `small` and `e` by reference;
    //     `usize::from(e >> shift)` widens the masked field for array indexing.
    // Why:
    //     The two values live at shifts 5 and 10;
    //     one closure keeps the mask and index expression in one place.
    //     `return [at(5), at(10)]` calls it for both fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = (shift: number) => small[(e >> shift) & 31];
    // return [at(5), at(10)];
    // ```
    return [
        small[usize::from(e >> 5) & 31],
        small[usize::from(e >> 10) & 31],
    ];
}

/// What:
///     `DeqSink<'a>` is the float destination for long blocks.
///     It borrows the caller's 576-line `out` buffer,
///     the main `pow` table,
///     the `small` 32-entry signed power table,
///     the 22 long-band `scales`,
///     the 23 long-band `off` offsets,
///     and the current `band` index and its `band_end`.
///     It is constructed in `granule_decoder.rs` and filled through the decode loop.
/// Why:
///     The fused long-block path writes dequantized floats straight into the spectrum buffer;
///     it needs the scale and band of the line currently being written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeqSink = { out: Float32Array; pow: Float64Array; small: Float64Array; scales: number[]; off: Uint16Array; band: number; bandEnd: number };
/// ```
pub(super) struct DeqSink<'a> {
    /// What:
    ///     `out` borrows the caller's spectrum lines mutably;
    ///     `'a` is that borrow lifetime.
    /// Why:
    ///     Each decoded value is written directly to its final dequantized line.
    pub(super) out: &'a mut [f32; GRANULE_LINES],
    /// What:
    ///     `pow` borrows the crate's precomputed `|x|^(4/3)` table;
    ///     `&'static [f64; LOW]` is shared for the whole program.
    /// Why:
    ///     Escape values use the full power table.
    pub(super) pow: &'static [f64; LOW],
    /// What:
    ///     `small` borrows the 32-entry signed table for packed pair values.
    /// Why:
    ///     Plain pair entries take the shorter table path.
    pub(super) small: &'static [f64; 32],
    /// What:
    ///     `scales` holds the 22 long-band scales already computed for this granule.
    /// Why:
    ///     The sink only needs to find which band owns line `i`.
    pub(super) scales: [f64; 22],
    /// What:
    ///     `off` borrows the 23 long-band line offsets for this sample rate.
    /// Why:
    ///     Advancing `band` reads the next band boundary from this shared table.
    pub(super) off: &'static [u16; 23],
    /// What:
    ///     `band` is the index of the scalefactor band holding the last written line.
    /// Why:
    ///     Lines arrive in increasing order and the band cursor only moves upward.
    pub(super) band: usize,
    /// What:
    ///     `band_end` is the first line after `band`.
    /// Why:
    ///     When `i >= band_end` the sink advances to the next band.
    pub(super) band_end: usize,
}

/// What:
///     The `impl DeqSink` block holds `scale`,
///     which returns line `i`'s band scale while moving the band cursor up.
/// Why:
///     Both `put` and the overridden pair and quad methods ask for the scale of the line they write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // DeqSink.scale(i): advances band until off[band + 1] > i, then returns scales[band].
/// ```
impl DeqSink<'_> {
    /// What:
    ///     `scale(&mut self, i)` returns the scale for line `i`.
    ///     While `i >= self.band_end` and `band < 21` it increments `band` and sets `band_end` to `self.off[band + 1]`.
    /// Why:
    ///     The decoder calls `scale` with nondecreasing line indices;
    ///     one upward cursor finds the band in constant total steps instead of a search per line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scale(sink: DeqSink, i: number): number {
    ///   while (i >= sink.bandEnd && sink.band < 21) {
    ///     sink.band += 1;
    ///     sink.bandEnd = sink.off[sink.band + 1];
    ///   }
    ///   return sink.scales[sink.band];
    /// }
    /// ```
    #[inline]
    fn scale(
        &mut self,
        i: usize,
    ) -> f64 {
        // What:
        //     `while i >= self.band_end && self.band < 21` advances the band cursor while the line is past the current band
        //     and stops at band 21;
        //     `self.off[self.band + 1] as usize` widens the next boundary.
        // Why:
        //     Long blocks have 22 bands indexed 0 through 21 and no line past 576.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (i >= sink.bandEnd && sink.band < 21) {
        //   sink.band += 1;
        //   sink.bandEnd = sink.off[sink.band + 1];
        // }
        // ```
        while i >= self.band_end && self.band < 21 {
            self.band += 1;
            self.band_end = self.off[self.band + 1] as usize;
        }
        // What:
        //     `return self.scales[self.band];` returns the scale of the band now containing line `i`.
        // Why:
        //     Every line in the band uses that scale.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sink.scales[sink.band];
        // ```
        return self.scales[self.band];
    }
}

/// What:
///     The `impl LineSink for DeqSink` block writes dequantized floats for single values and pairs and quads,
///     with fast paths that scale both pair values or all four quad values in one band.
/// Why:
///     These overrides avoid calling `scale` and dequantization once per line for the common packed entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // DeqSink implements LineSink with fast paths for pair and quad entries.
/// ```
impl LineSink for DeqSink<'_> {
    /// What:
    ///     `put` writes one dequantized value at line `i`.
    ///     `scale = self.scale(i)` gets the band scale and `requantize::dequant(v, self.pow, scale)` turns the integer into a float.
    /// Why:
    ///     Escape pairs and odd single values need the full power lookup and sign rule.
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        // What:
        //     `let scale = self.scale(i)` finds the band;
        //     `crate::decode::requantize::dequant(v, self.pow, scale)` computes `sign(v) * |v|^(4/3) * scale` as `f32`
        //     and stores it in `self.out[i]`.
        // Why:
        //     This is the exact two-pass dequantization expression applied directly to the array slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scale = sink.scale(i);
        // sink.out[i] = requantize.dequant(v, sink.pow, scale);
        // ```
        let scale = self.scale(i);
        self.out[i] = crate::decode::requantize::dequant(v, self.pow, scale);
    }
    // The pair values are below 16 and the output precision is the same as `dequant`,
    // so the cast to `f32` below is exact for the value's precision.
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    /// What:
    ///     `put_pair` writes a plain pair at lines `i` and `i + 1`.
    ///     When the pair stays inside the current band it looks up both powers once,
    ///     multiplies them by the band's scale and writes two `f32` lines.
    ///     When the pair crosses a band boundary it falls back to two `put` calls so each line gets its own band scale.
    /// Why:
    ///     Most pairs sit inside one band and can skip two band lookups and the full power table.
    ///     For example a pair `(1, 1)` with band scale `0.25` becomes `0.25` and `0.25`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function putPair(sink: DeqSink, i: number, e: number): void {
    ///   const scale = sink.scale(i);
    ///   if (i + 2 > sink.bandEnd) { /* fallback to put each value */ return; }
    ///   const [x, y] = pairPowers(sink.small, e);
    ///   if (i + 1 < sink.out.length) { sink.out[i] = x * scale; sink.out[i + 1] = y * scale; }
    /// }
    /// ```
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        // What:
        //     `scale` is the band scale at line `i`.
        //     `if i + 2 > self.band_end` detects a pair that would cross into the next band;
        //     the fallback extracts the two signed values and calls `self.put` for each line.
        //     `let entry = i32::from(e)` widens the packed entry and the shifts sign-extend its fields.
        // Why:
        //     Two lines in different bands need two different scales,
        //     while a pair inside one band can use the fast lookup below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scale = sink.scale(i);
        // if (i + 2 > sink.bandEnd) {
        //   const entry = e | 0;
        //   sink.put(i, (entry << 22) >> 27);
        //   sink.put(i + 1, (entry << 17) >> 27);
        //   return;
        // }
        // ```
        let scale = self.scale(i);
        if i + 2 > self.band_end {
            let entry = i32::from(e);
            self.put(i, (entry << 22) >> 27);
            self.put(i + 1, (entry << 17) >> 27);
            return;
        }
        // What:
        //     `let [x, y] = pair_powers(self.small, e)` reads the two precomputed signed powers;
        //     `if let Some(o) = self.out.get_mut(i..i + 2)` borrows the two output slots when in range;
        //     `o[0] = (x * scale) as f32` and `o[1] = ...` write the scaled floats.
        // Why:
        //     `get_mut` keeps an out-of-range line silent instead of panicking on damaged side information.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [x, y] = pairPowers(sink.small, e);
        // if (i + 1 < sink.out.length) { sink.out[i] = x * scale; sink.out[i + 1] = y * scale; }
        // ```
        let [x, y] = pair_powers(self.small, e);
        if let Some(o) = self.out.get_mut(i..i + 2) {
            o[0] = (x * scale) as f32;
            o[1] = (y * scale) as f32;
        }
    }
    // The quads hold only -1 and 0 and +1, so their powers equal their values,
    // and scaling in `f32` matches `dequant`'s rounded result for those values.
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    /// What:
    ///     `put_quad` writes four quad values at lines `i` through `i + 3`.
    ///     If all four lie in one band it indexes the `UNITS` table with the entry's eight value bits
    ///     and multiplies all four by the band's `f32` scale in one array write.
    ///     If the quad crosses a band boundary it unpacks the four signed values and calls `put` for each line.
    /// Why:
    ///     Count1 values are only -1 or 0 or +1 and their power is the value itself;
    ///     the table and four multiplies avoid four full dequantizations.
    ///     For example entry values `(1, 0, 1, 0)` with scale `0.5` become `0.5, 0.0, 0.5, 0.0`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function putQuad(sink: DeqSink, i: number, e: number): void {
    ///   const scale = sink.scale(i);
    ///   if (i + 4 > sink.bandEnd) { /* fallback: put four fields */ return; }
    ///   if (i + 3 < sink.out.length) {
    ///     const row = UNITS[(e >> 4) & 0xFF];
    ///     for (let k = 0; k < 4; k++) sink.out[i + k] = row[k] * scale;
    ///   }
    /// }
    /// ```
    fn put_quad(
        &mut self,
        i: usize,
        e: u16,
    ) {
        // What:
        //     `scale` is the band scale;
        //     `if i + 4 > self.band_end` detects a quad crossing a band boundary;
        //     the fallback widens the entry and loops over the four sign-extended fields, calling `self.put`.
        //     `[entry << 26, ...].into_iter().enumerate()` creates the four shifted values and yields `(k, v)`.
        // Why:
        //     A boundary-crossing quad needs per-line band scales.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scale = sink.scale(i);
        // if (i + 4 > sink.bandEnd) {
        //   const entry = e | 0;
        //   for (const [k, v] of [entry << 26, entry << 24, entry << 22, entry << 20].entries())
        //     sink.put(i + k, v >> 30);
        //   return;
        // }
        // ```
        let scale = self.scale(i);
        if i + 4 > self.band_end {
            let entry = i32::from(e);
            for (k, v) in [entry << 26, entry << 24, entry << 22, entry << 20]
                .into_iter()
                .enumerate()
            {
                self.put(i + k, v >> 30);
            }
            return;
        }
        // What:
        //     `self.out.get_mut(i..).and_then(|o| return o.first_chunk_mut::<4>())` asks for a four-element chunk at `i`;
        //     `if let Some(o)` binds it as a mutable array reference.
        //     `UNITS[usize::from(e >> 4) & 0xFF]` looks up the four unit values from the entry's value bits;
        //     `.map(|v| return v * scale as f32)` scales all four and `*o = ...` writes them together.
        // Why:
        //     One table lookup and one four-lane map write the whole quad when it stays inside one band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (i + 3 < sink.out.length) {
        //   const row = UNITS[(e >> 4) & 0xFF];
        //   for (let k = 0; k < 4; k++) sink.out[i + k] = row[k] * scale;
        // }
        // ```
        let Some(tail) = self.out.get_mut(i..) else {
            return;
        };
        let Some(o) = tail.first_chunk_mut::<4>() else {
            return;
        };
        let units = UNITS[usize::from(e >> 4) & 0xFF];
        *o = [
            units[0] * scale as f32,
            units[1] * scale as f32,
            units[2] * scale as f32,
            units[3] * scale as f32,
        ];
    }
    /// What:
    ///     `clear4` fills four output floats with `+0.0`.
    /// Why:
    ///     A straddling quad that was dropped must leave no stale spectrum values.
    fn clear4(
        &mut self,
        i: usize,
    ) {
        // What:
        //     `self.out[i..i + 4]` borrows the four lines and `.fill(0.0)` writes positive zero.
        // Why:
        //     The decoder contract leaves dropped lines silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sink.out.fill(0.0, i, i + 4);
        // ```
        self.out[i..i + 4].fill(0.0);
    }
    /// What:
    ///     `zero` fills the region `from..to` with positive zero floats.
    /// Why:
    ///     The empty pair table still defines its line region as silence.
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    ) {
        // What:
        //     `self.out[from..to]` borrows the region and `.fill(0.0)` writes zeros.
        // Why:
        //     Every line below the returned watermark must be written for the reusable spectrum buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sink.out.fill(0.0, from, to);
        // ```
        self.out[from..to].fill(0.0);
    }
}
