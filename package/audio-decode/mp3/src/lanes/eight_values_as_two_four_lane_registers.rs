//! What:
//!     [`Two`] makes an eight-lane [`Lanes`] value out of two four-lane baseline registers `F`,
//!     running every operation on the low half (lanes 0 to 3) and the high half (lanes 4 to 7).
//!     The four-lane register type is the trait [`Four`],
//!     implemented for SSE `__m128`,
//!     AArch64 NEON `float32x4_t` and WebAssembly `v128`.
//! Why:
//!     Those three baseline registers are 128 bits wide and hold four `f32` values each,
//!     so eight values need two registers and every operation becomes two instructions;
//!     this one adapter serves all three targets instead of repeating the split per architecture.
//!     A worked example:
//!     adding `[1, 2, 3, 4 | 5, 6, 7, 8]` to `[10, 20, 30, 40 | 50, 60, 70, 80]`
//!     returns `[11, 22, 33, 44 | 55, 66, 77, 88]`,
//!     with the low register doing the first four sums and the high register the last four.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Two<F extends Four> implements Lanes {
//!   constructor(private low: F, private high: F) {}
//!   add(o: Two<F>): Two<F> { return new Two(this.low.add(o.low), this.high.add(o.high)); }
//!   // the other Lanes methods follow the same two-halves pattern
//! }
//! ```

/// What:
///     `super::Four` is the four-lane register trait whose `load`,
///     `store`,
///     `add`,
///     `sub`,
///     `mul`,
///     `max`,
///     `reversed` and `transpose` this adapter calls on each half.
/// Why:
///     `Two<F>` is generic over any four-lane register type,
///     so it names that trait instead of one concrete architecture's register.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Four } from '../lanes.ts';
/// ```
use super::Four;
/// What:
///     `super::Lanes` is the eight-lane contract this file implements for `Two<F>`.
/// Why:
///     The implementation block below provides the eight-lane methods the decoder calls through `L: Lanes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Lanes } from '../lanes.ts';
/// ```
use super::Lanes;

/// What:
///     `struct Two<F>(F, F)` is a tuple struct holding two four-lane registers `F`,
///     which together represent eight `f32` lanes.
///     The siblings a reader might expect are [`Plain`](super::Plain),
///     an ordinary eight-element array,
///     and [`Avx`](super::Avx),
///     one 256-bit x86-64 AVX register;
///     `Two` works for every baseline register type shared by SSE,
///     NEON and wasm.
///     The type parameter `F` is constrained by [`Four`],
///     so it must be a four-lane register supporting the operations this file forwards;
///     `#[derive(Clone, Copy)]` gives copying because every four-lane register is `Copy`.
/// Why:
///     The decoder's eight-lane code can then run on CPUs with only four-lane baseline registers
///     without any run-time feature check,
///     at the cost of two instructions per lane operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Two<F extends Four> { constructor(private low: F, private high: F) {} }
/// ```
#[allow(dead_code)] // on a target without them
#[derive(Clone, Copy)]
pub struct Two<F>(
    /// What:
    ///     The first field holds the low four lanes (lane 0 to lane 3) in one four-lane register `F`.
    ///     Its siblings as a container are a `[f32; 4]` array and a `Vec<f32>`;
    ///     `F` is the architecture's register type whose operations this adapter calls.
    /// Why:
    ///     Every `Lanes` method splits the eight lanes into a low half handled by `self.0`
    ///     and a high half handled by `self.1`,
    ///     so the low register is stored first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private low: F; // lanes 0..3
    /// ```
    F,
    /// The second field holds the high four lanes (lane 4 to lane 7) in the other register.
    F,
);

/// What:
///     `impl<F: Four> Lanes for Two<F>` implements all eight-lane operations by calling the matching
///     four-lane operation on `self.0` and `self.1` and pairing the results back into a `Two`.
///     `#[allow(clippy::inline_always)]` and `#[inline(always)]` let each method paste into its caller
///     so the two register operations are issued in place.
/// Why:
///     One generic implementation gives SSE,
///     NEON and wasm their eight-lane type without duplicating the same two-halves arithmetic in three files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Two<F> implements Lanes by forwarding to this.low and this.high.
/// ```
#[allow(clippy::inline_always)] // compiled for its caller's lanes
impl<F: Four> Lanes for Two<F> {
    /// What:
    ///     `load` splits the borrowed eight-float array `from` into its first four and last four
    ///     floats and asks `F::load` to put each half into a four-lane register,
    ///     returning the two registers as a `Two`.
    /// Why:
    ///     The decoder's arrays are eight floats wide;
    ///     the baseline registers load four at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): Two<F> {
    ///   return new Two(F.load(from.slice(0, 4)), F.load(from.slice(4, 8)));
    /// }
    /// ```
    #[inline(always)]
    fn load(from: &[f32; 8]) -> Self {
        // What:     `let [a, b, c, d, e, f, g, h] = *from;` copies the eight floats out of the
        //           borrowed array (`*from` dereferences `&[f32; 8]`; arrays are `Copy`) into eight
        //           local names by array destructuring.
        // Why:      Each half needs its own four-float array to pass as a borrowed slice to `F::load`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [a, b, c, d, e, f, g, h] = from;
        // ```
        let [a, b, c, d, e, f, g, h] = *from;
        // What:     `Self(F::load(&[a, b, c, d]), F::load(&[e, f, g, h]))` builds two temporary
        //           four-float arrays (the `&` loans each to `F::load` read-only) and wraps the two
        //           loaded registers in a `Two` via `Self(...)`; `F::load` is the four-lane trait's
        //           method resolved for this `F`.
        // Why:      Two register loads produce the eight lanes the caller asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Two(F.load([a, b, c, d]), F.load([e, f, g, h]));
        // ```
        return Self(F::load(&[a, b, c, d]), F::load(&[e, f, g, h]));
    }
    /// What:
    ///     `store` writes the low register into a four-float temporary array and the high register into another,
    ///     then copies those halves into the borrowed eight-float array `to`.
    /// Why:
    ///     The caller needs the eight lanes back in an ordinary array in lane order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// store(to: Float32Array): void {
    ///   to.set(this.low.storeTo4(), 0);
    ///   to.set(this.high.storeTo4(), 4);
    /// }
    /// ```
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 8],
    ) {
        // What:     `let (mut low, mut high) = ([0.0; 4], [0.0; 4]);` creates two four-float
        //           arrays in a tuple pattern; `mut` makes each writable so `F::store` can fill it.
        // Why:      `F::store` writes into a borrowed four-float array, so each half needs a
        //           small destination array first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let low = new Float32Array(4); let high = new Float32Array(4);
        // ```
        let (mut low, mut high) = ([0.0; 4], [0.0; 4]);
        // What:     `self.0.store(&mut low)` lends the low array mutably to the low register's
        //           `store`; `&mut` says it may write into those four slots.
        // Why:      It fills the first temporary with the low four lanes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.low.store(low);
        // ```
        self.0.store(&mut low);
        // What:     The same call for the high register fills the second temporary array.
        // Why:      Together the two temporaries now hold all eight lanes in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.high.store(high);
        // ```
        self.1.store(&mut high);
        // What:     `to[..4]` is a range-index slice of `to` covering lanes 0 to 3;
        //           `.copy_from_slice(&low)` copies the four floats from the borrowed `low` into
        //           those slots, requiring equal lengths.
        // Why:      The low half lands in the first four array positions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // to.set(low, 0);
        // ```
        to[..4].copy_from_slice(&low);
        // What:     `to[4..]` covers lanes 4 to 7, and the same copy writes the high temporary there.
        // Why:      The high half lands in the last four array positions, completing the store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // to.set(high, 4);
        // ```
        to[4..].copy_from_slice(&high);
    }
    /// What:
    ///     `all` asks the four-lane type to broadcast `x` into both registers,
    ///     so all eight lanes hold `x`;
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests use it as a test-only helper for the eight-lane trait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): Two<F> { return new Two(F.all(x), F.all(x)); }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn all(x: f32) -> Self {
        // What:     Two `F::all(x)` calls broadcast `x` into the low and high registers,
        //           and `Self(..., ...)` wraps them as one eight-lane value.
        // Why:      Both halves need the same repeated value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Two(F.all(x), F.all(x));
        // ```
        return Self(F::all(x), F::all(x));
    }
    /// What:
    ///     `add` returns the lane-wise sum of `self` and `o`,
    ///     with the low four lanes added in register `F` and the high four added in the other.
    /// Why:
    ///     The decoder's alias butterfly and cosine transform need eight additions per step,
    ///     and two four-lane instructions perform them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: Two<F>): Two<F> { return new Two(this.low.add(o.low), this.high.add(o.high)); }
    /// ```
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        // What:     `Self(self.0.add(o.0), self.1.add(o.1))` calls the low register's `add` on
        //           `o`'s low register and the high register's `add` on `o`'s high register,
        //           then wraps the two results in a new `Two`.
        // Why:      Each half adds four lanes independently with the same rounding as `Plain`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Two(this.low.add(o.low), this.high.add(o.high));
        // ```
        return Self(self.0.add(o.0), self.1.add(o.1));
    }
    /// What:
    ///     `sub` returns the lane-wise difference `self - o`,
    ///     low four lanes in `self.0` and high four in `self.1`.
    /// Why:
    ///     The alias butterfly subtracts each weighted upper line from its lower partner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: Two<F>): Two<F> { return new Two(this.low.sub(o.low), this.high.sub(o.high)); }
    /// ```
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        // What:     The same pair of register `sub` calls, one per half.
        // Why:      Each half subtracts four lanes with the same rounding as `Plain`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Two(this.low.sub(o.low), this.high.sub(o.high));
        // ```
        return Self(self.0.sub(o.0), self.1.sub(o.1));
    }
    /// What:
    ///     `mul` returns the lane-wise product `self * o`,
    ///     low four lanes in `self.0` and high four in `self.1`.
    /// Why:
    ///     The butterfly weights and cosine constants multiply all eight lanes by matching weights.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: Two<F>): Two<F> { return new Two(this.low.mul(o.low), this.high.mul(o.high)); }
    /// ```
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        // What:     The same pair of register `mul` calls, one per half.
        // Why:      Each half multiplies four lanes with the same rounding as `Plain`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Two(this.low.mul(o.low), this.high.mul(o.high));
        // ```
        return Self(self.0.mul(o.0), self.1.mul(o.1));
    }
    /// What:
    ///     `max` returns the lane-wise greater value with the NaN and signed-zero rule of [`Plain`],
    ///     low four lanes in `self.0` and high four in `self.1`;
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests compare this eight-lane type's register implementations with [`Plain`].
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: Two<F>): Two<F> { return new Two(this.low.max(o.low), this.high.max(o.high)); }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        // What:     The same pair of register `max` calls, one per half.
        // Why:      Each half applies the test oracle's rule to four lanes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Two(this.low.max(o.low), this.high.max(o.high));
        // ```
        return Self(self.0.max(o.0), self.1.max(o.1));
    }
    /// What:
    ///     `reversed` swaps the two four-lane registers and reverses each register,
    ///     turning lanes `[0, 1, 2, 3 | 4, 5, 6, 7]` into `[7, 6, 5, 4 | 3, 2, 1, 0]`.
    /// Why:
    ///     Reversing eight lanes with four-lane registers is exactly one reverse per half plus a swap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): Two<F> { return new Two(this.high.reversed(), this.low.reversed()); }
    /// ```
    #[inline(always)]
    fn reversed(self) -> Self {
        // What:     `Self(self.1.reversed(), self.0.reversed())` puts the reversed high register
        //           first and the reversed low register second.
        // Why:      The high half's reversed lanes become lanes 0 to 3, and the low half's become 4 to 7,
        //           so the result is the full eight-lane reverse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Two(this.high.reversed(), this.low.reversed());
        // ```
        return Self(self.1.reversed(), self.0.reversed());
    }
    /// What:
    ///     `transpose` turns eight input `Two` rows into eight `Two` columns by transposing four four-by-four blocks:
    ///     the low halves of rows 0 to 3,
    ///     the high halves of rows 0 to 3,
    ///     the low halves of rows 4 to 7
    ///     and the high halves of rows 4 to 7;
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests exercise every lane position through the transpose helper,
    ///     and this registers-only transpose needs no memory traffic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transpose(x: Two<F>[]): Two<F>[] {
    ///   const [a,b,c,d] = F.transpose([x[0].low, x[1].low, x[2].low, x[3].low]);
    ///   const [e,f,g,h] = F.transpose([x[0].high, x[1].high, x[2].high, x[3].high]);
    ///   const [i,j,k,l] = F.transpose([x[4].low, x[5].low, x[6].low, x[7].low]);
    ///   const [m,n,o,p] = F.transpose([x[4].high, x[5].high, x[6].high, x[7].high]);
    ///   return [new Two(a,i), new Two(b,j), new Two(c,k), new Two(d,l),
    ///           new Two(e,m), new Two(f,n), new Two(g,o), new Two(h,p)];
    /// }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn transpose(x: [Self; 8]) -> [Self; 8] {
        // What:     `F::transpose([x[0].0, x[1].0, x[2].0, x[3].0])` gathers the low registers of
        //           the first four rows into a four-element array and asks `F` to transpose that
        //           four-by-four block; `let [a, b, c, d] = ...` destructures the four resulting rows.
        // Why:      `a` to `d` are the first four columns of the top-left block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [a, b, c, d] = F.transpose([x[0].low, x[1].low, x[2].low, x[3].low]);
        // ```
        let [a, b, c, d] = F::transpose([x[0].0, x[1].0, x[2].0, x[3].0]);
        // What:     The same transpose for the high registers of the first four rows gives `e` to `h`,
        //           the top-right block's columns.
        // Why:      These go into lanes 4 to 7 of output rows 0 to 3.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [e, f, g, h] = F.transpose([x[0].high, x[1].high, x[2].high, x[3].high]);
        // ```
        let [e, f, g, h] = F::transpose([x[0].1, x[1].1, x[2].1, x[3].1]);
        // What:     The low registers of the last four rows transpose into `i` to `l`,
        //           the bottom-left block's columns.
        // Why:      These go into lanes 0 to 3 of output rows 4 to 7.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [i, j, k, l] = F.transpose([x[4].low, x[5].low, x[6].low, x[7].low]);
        // ```
        let [i, j, k, l] = F::transpose([x[4].0, x[5].0, x[6].0, x[7].0]);
        // What:     The high registers of the last four rows transpose into `m` to `p`,
        //           the bottom-right block's columns.
        // Why:      These go into lanes 4 to 7 of output rows 4 to 7.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [m, n, o, p] = F.transpose([x[4].high, x[5].high, x[6].high, x[7].high]);
        // ```
        let [m, n, o, p] = F::transpose([x[4].1, x[5].1, x[6].1, x[7].1]);
        // What:     The eight `Self(a, i)` to `Self(h, p)` literals pair each top-half column
        //           (`a` to `h`) with its bottom-half column (`i` to `p`),
        //           building the eight output rows in order; this array is returned by value.
        // Why:      Each output row now holds one column of the original eight-by-eight grid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [new Two(a, i), new Two(b, j), new Two(c, k), new Two(d, l),
        //         new Two(e, m), new Two(f, n), new Two(g, o), new Two(h, p)];
        // ```
        return [
            Self(a, i),
            Self(b, j),
            Self(c, k),
            Self(d, l),
            Self(e, m),
            Self(f, n),
            Self(g, o),
            Self(h, p),
        ];
    }
}
