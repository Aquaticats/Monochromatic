//! What:
//!     [`Plain`] is the eight-lane [`Lanes`] implementation that keeps the eight `f32` values
//!     in an ordinary `[f32; 8]` array and runs one scalar loop over the eight slots.
//!     It is compiled into test builds and into targets whose baseline has no four-lane SIMD register.
//! Why:
//!     Safe code on any CPU can run this implementation,
//!     and every SSE,
//!     NEON,
//!     `simd128` and AVX implementation is tested bit for bit against it.
//!     Keeping the oracle in its own file lets the trait file describe the contract alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Plain {
//!   constructor(private values: Float32Array) {}
//!   static load(from: Float32Array): Plain { return new Plain(from.slice()); }
//!   store(to: Float32Array): void { to.set(this.values); }
//!   add(o: Plain): Plain { /* add each of 8 lanes */ }
//!   sub(o: Plain): Plain { /* subtract each of 8 lanes */ }
//!   mul(o: Plain): Plain { /* multiply each of 8 lanes */ }
//!   reversed(): Plain { return new Plain(this.values.slice().reverse()); }
//! }
//! ```

/// What:
///     `super::Lanes` is the parent `lanes` module's eight-lane trait whose methods this file implements,
///     and the `cfg` condition below compiles this import only when [`Plain`] itself exists.
///     `use` brings a name into scope for the rest of the file without copying any code.
/// Why:
///     The `impl Lanes for Plain` block needs the trait in scope,
///     and on x86-64 shipping builds [`Plain`] is compiled out,
///     so an unconditional import would be an unused-import warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Lanes } from '../lanes.ts';
/// ```
#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
use super::Lanes;

/// What:
///     `struct Plain([f32; 8])` is a tuple struct holding exactly eight `f32` values in one fixed array.
///     The siblings a reader might expect are a named-field struct (`struct Plain { values: [f32; 8] }`)
///     and a bare type alias to `[f32; 8]`;
///     the tuple struct keeps the array private while still deriving copying.
///     `[f32; 8]` is a fixed-size array on the stack (siblings `Vec<f32>` on the heap and `&[f32]` a borrow);
///     its length is part of its type,
///     so no capacity or bounds checks beyond the eight lanes exist.
///     `f32` is the decoder's sample type (sibling `f64` would hold twice the fraction bits).
/// Why:
///     Every operation on `Plain` is just a loop over `self.0`,
///     and the fixed array lets the compiler inline and unroll it wherever a caller uses `Here` on a CPU
///     without SIMD lanes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Plain { private values: Float32Array; constructor(values: Float32Array) { this.values = values; } }
/// ```
#[derive(Clone, Copy)]
#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
pub struct Plain(
    /// What:
    ///     The single tuple field holds the eight `f32` lanes in lane order;
    ///     its type `[f32; 8]` is a fixed array (siblings `[f32; 4]`,
    ///     `Vec<f32>` and `&[f32]`),
    ///     so the length is known at compile time and the values live on the stack with no allocation.
    /// Why:
    ///     Every operation on `Plain` iterates or assigns this one array,
    ///     and private fields keep other modules using the trait methods instead of reaching into lane slots.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private values: Float32Array; // length 8
    /// ```
    [f32; 8],
);

/// What:
///     `impl Lanes for Plain` gives the plain array all eight operations of the [`Lanes`] trait,
///     each written as a loop that visits the eight slots in lane order.
///     `#[allow(clippy::inline_always)]` and `#[inline(always)]` ask the compiler to paste these small
///     bodies into the caller,
///     where the loop is compiled for that caller's own `Lanes` type or scalar code;
///     the `cfg` matches [`Plain`] so the implementation exists exactly when the type does.
/// Why:
///     The decoder's alias and cosine-transform code calls `L::add`,
///     `L::mul` and friends generically;
///     this implementation is what makes that code work unchanged on any CPU and in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain implements the Lanes interface with a loop over eight floats per method.
/// ```
#[allow(clippy::inline_always)] // compiled for its caller's lanes
#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
impl Lanes for Plain {
    /// What:
    ///     `load` copies the eight floats from the borrowed array `from` into a new `Plain`;
    ///     the `&[f32; 8]` parameter is a read-only loan,
    ///     so the caller keeps its array.
    /// Why:
    ///     The decoder starts each lane operation by loading eight values from its arrays;
    ///     this version copies them into the tuple struct.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): Plain { return new Plain(from.slice()); }
    /// ```
    #[inline(always)]
    fn load(from: &[f32; 8]) -> Self {
        // What:     `Self(*from)` constructs a `Plain` from the array obtained by dereferencing
        //           the borrowed `&[f32; 8]`; arrays are `Copy`, so `*from` copies the eight floats.
        //           `Self` names the type this `impl` block is for.
        // Why:      The caller's array stays untouched and the new `Plain` owns its copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Plain(from.slice());
        // ```
        return Self(*from);
    }
    /// What:
    ///     `store` writes the eight floats of `self` into the borrowed array `to`;
    ///     `&mut [f32; 8]` lends the array for writing while the caller keeps ownership.
    /// Why:
    ///     The computed lanes must go back into the decoder's arrays for the next stage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// store(to: Float32Array): void { to.set(this.values); }
    /// ```
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 8],
    ) {
        // What:     `*to = self.0` writes the array on the right into the borrowed array behind
        //           `to`; `*` on a mutable reference names the target it points at.
        // Why:      One assignment copies all eight floats into the caller's array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // to.set(this.values);
        // ```
        *to = self.0;
    }
    /// What:
    ///     `all` builds a `Plain` whose eight slots all hold `x`;
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests and Layer I window tests need a broadcast value to exercise `Plain` against
    ///     the register implementations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): Plain { return new Plain(new Float32Array(8).fill(x)); }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn all(x: f32) -> Self {
        // What:     `[x; 8]` is Rust's array-repeat literal: it builds an eight-float array with
        //           `x` copied into every slot; `Self(...)` wraps it as a `Plain`.
        // Why:      One expression produces the broadcast without a loop at run time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Plain(new Float32Array(8).fill(x));
        // ```
        return Self([x; 8]);
    }
    /// What:
    ///     `add` returns a new `Plain` whose lane `i` is `self.0[i] + o.0[i]`,
    ///     adding each of the eight floats independently and rounding each result to `f32`.
    /// Why:
    ///     The alias butterfly and cosine transform add eight lanes at once in the decoder,
    ///     and this is the scalar rule the SIMD instructions must match bit for bit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: Plain): Plain {
    ///   const out = new Float32Array(8);
    ///   for (let i = 0; i < 8; i++) out[i] = this.values[i] + o.values[i];
    ///   return new Plain(out);
    /// }
    /// ```
    #[inline(always)]
    fn add(
        mut self,
        o: Self,
    ) -> Self {
        // What:     `self.0.iter_mut()` borrows each of the eight slots for writing in order;
        //           `.zip(o.0)` pairs them with the eight values of `o` by value (arrays are `Copy`);
        //           the `for (a, b)` pattern destructures each pair, with `a` a mutable reference
        //           and `b` a copied float.
        // Why:      One loop visits both operands in lane order and leaves the sum in `self`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) self.values[i] += o.values[i];
        // ```
        for (a, b) in self.0.iter_mut().zip(o.0) {
            // What:     `*a += b` adds `b` to the float behind the mutable reference `a`
            //           and writes the rounded result back into that slot.
            // Why:      The lane result replaces its input slot in place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *a += b;
            // ```
            *a += b;
        }
        // What:     `return self` hands the modified `Plain` back; `return` is explicit because
        //           this crate's lint policy forbids implicit tail returns.
        // Why:      The caller gets a new value with the sums, as the trait promises.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self;
        // ```
        return self;
    }
    /// What:
    ///     `sub` returns a new `Plain` whose lane `i` is `self.0[i] - o.0[i]`,
    ///     subtracting each of the eight floats independently and rounding each result.
    /// Why:
    ///     The alias butterfly subtracts the weighted upper line from the weighted lower one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: Plain): Plain { return new Plain(this.values.map((v, i) => v - o.values[i])); }
    /// ```
    #[inline(always)]
    fn sub(
        mut self,
        o: Self,
    ) -> Self {
        // What:     The same mutable slot iterator and zip pair each of the eight slots with `o`.
        // Why:      It subtracts lane by lane into `self`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) self.values[i] -= o.values[i];
        // ```
        for (a, b) in self.0.iter_mut().zip(o.0) {
            // What:     `*a -= b` writes the rounded difference back through the mutable reference.
            // Why:      Each lane's result replaces its input slot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *a -= b;
            // ```
            *a -= b;
        }
        // What:     Hand the subtracted `Plain` back to the caller.
        // Why:      The trait's `sub` returns the result value, and this crate writes `return` explicitly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self;
        // ```
        return self;
    }
    /// What:
    ///     `mul` returns a new `Plain` whose lane `i` is `self.0[i] * o.0[i]`,
    ///     multiplying each of the eight floats independently and rounding each result.
    /// Why:
    ///     The butterfly weights and cosine-transform scales multiply every lane by a matching weight.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: Plain): Plain { return new Plain(this.values.map((v, i) => v * o.values[i])); }
    /// ```
    #[inline(always)]
    fn mul(
        mut self,
        o: Self,
    ) -> Self {
        // What:     The mutable slot iterator paired with `o`'s eight values walks the lanes.
        // Why:      It multiplies each lane by its partner in place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) self.values[i] *= o.values[i];
        // ```
        for (a, b) in self.0.iter_mut().zip(o.0) {
            // What:     `*a *= b` writes the rounded product through the mutable reference.
            // Why:      Each lane's result replaces its input slot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *a *= b;
            // ```
            *a *= b;
        }
        // What:     Hand the multiplied `Plain` back to the caller.
        // Why:      The trait's `mul` returns the result value, and this crate writes `return` explicitly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self;
        // ```
        return self;
    }
    /// What:
    ///     `max` returns a new `Plain` whose lane `i` is `self.0[i]` when it is greater than `o.0[i]`,
    ///     and `o.0[i]` otherwise (including when either is NaN or the two are equal zeros);
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests compare every register implementation's NaN and signed-zero behaviour with this rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: Plain): Plain { /* lane = a > b ? a : b */ }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn max(
        mut self,
        o: Self,
    ) -> Self {
        // What:     The same mutable slot iterator paired with `o` visits the eight lanes.
        // Why:      It applies the greater-of rule into `self` one lane at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) self.values[i] = this.values[i] > o.values[i] ? this.values[i] : o.values[i];
        // ```
        for (a, b) in self.0.iter_mut().zip(o.0) {
            // What:     `if *a > b { *a } else { b }` is an if-expression producing a value:
            //           when `*a > b` is true it picks `*a`, otherwise it picks `b`.
            //           A NaN comparison is false, so either NaN (and a tie such as +0 against -0) picks `b`.
            // Why:      This is the exact rule the SSE `maxps`, NEON compare-and-select and AVX `maxps`
            //           implementations must reproduce for the tests.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *a = *a > b ? *a : b;
            // ```
            *a = if *a > b { *a } else { b };
        }
        // What:     Hand the lane-wise maximum back to the caller.
        // Why:      The trait's `max` returns the result value, and this crate writes `return` explicitly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self;
        // ```
        return self;
    }
    /// What:
    ///     `reversed` copies the eight lanes of `self` into a new `Plain` in reverse order,
    ///     so lane 7 moves to lane 0 and lane 0 to lane 7.
    /// Why:
    ///     The alias butterfly reverses eight lines below a subband edge so each pairs with its matching line above.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): Plain { return new Plain(new Float32Array([...this.values].reverse())); }
    /// ```
    #[inline(always)]
    fn reversed(self) -> Self {
        // What:     `let [a, b, c, d, e, f, g, h] = self.0;` destructures the eight-element array
        //           into eight names in one pattern; because `self.0` is `Copy`, the names receive copies.
        // Why:      Naming the eight lanes makes the reverse order below explicit and checkable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [a, b, c, d, e, f, g, h] = self.values;
        // ```
        let [a, b, c, d, e, f, g, h] = self.0;
        // What:     `Self([h, g, f, e, d, c, b, a])` builds the reversed array literal and wraps it
        //           in a `Plain`; the old lanes are all consumed by value here.
        // Why:      One array literal writes the reversed lanes in the order the caller expects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Plain(new Float32Array([h, g, f, e, d, c, b, a]));
        // ```
        return Self([h, g, f, e, d, c, b, a]);
    }
    /// What:
    ///     `transpose` turns eight input rows of eight lanes into eight output rows,
    ///     with output row `j` holding lane `j` of every input row;
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests use a transposed grid so every lane position passes through every
    ///     implementation of [`Lanes`].
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transpose(rows: Plain[]): Plain[] {
    ///   const out = Array.from({ length: 8 }, () => new Plain(new Float32Array(8)));
    ///   for (let i = 0; i < 8; i++) for (let j = 0; j < 8; j++) out[i].values[j] = rows[j].values[i];
    ///   return out;
    /// }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn transpose(rows: [Self; 8]) -> [Self; 8] {
        // What:     `let mut out = [Self([0.0; 8]); 8];` builds an eight-element array whose
        //           eight elements are `Plain([0.0; 8])` copies; `mut` makes the outer array
        //           writable so the loops below can replace its slots.
        // Why:      The transposed result needs eight owned rows to write into.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out = Array.from({ length: 8 }, () => new Plain(new Float32Array(8)));
        // ```
        let mut out = [Self([0.0; 8]); 8];
        // What:     `out.iter_mut().enumerate()` walks the eight output rows with their column
        //           index `i`; the pattern `(i, out_row)` names the index and the mutable row.
        // Why:      Each outer iteration fills one column of the transpose.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) {
        // ```
        for (i, out_row) in out.iter_mut().enumerate() {
            // What:     `out_row.0.iter_mut().zip(&rows)` walks the eight slots of one output row
            //           together with borrowed references to the eight input rows;
            //           `&rows` lends the array read-only, and `row` is `&Self`.
            // Why:      For this output row, every lane `value` gets input row `row`'s lane `i`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   for (let j = 0; j < 8; j++) out[i].values[j] = rows[j].values[i];
            // ```
            for (value, row) in out_row.0.iter_mut().zip(&rows) {
                // What:     `*value = row.0[i]` copies the `i`-th float of the borrowed input row
                //           through the mutable reference `value` into the output slot.
                // Why:      This is the transpose assignment `out[i][j] = rows[j][i]`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //   *value = row.0[i];
                // ```
                *value = row.0[i];
            }
        }
        // What:     `return out` hands the eight transposed rows back to the test harness.
        // Why:      The caller expects the new grid as the trait's return value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return out;
    }
}
