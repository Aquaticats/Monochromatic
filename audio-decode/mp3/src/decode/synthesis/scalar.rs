//! What:
//!     The plain arithmetic of the 32-band synthesis filter bank and its 512-tap window:
//!     one ordinary addition or multiplication at a time,
//!     with no processor-specific instructions.
//!     It holds the three fixed tables the cosine matrixing needs,
//!     the scalar matrixing and its expansion to 64 history values,
//!     and the scalar window sum in both its returning and write-only forms.
//! Why:
//!     These functions keep the order of floating-point operations the fast
//!     vector twins are compared against bit for bit;
//!     they are also the fallback on CPUs without the vector instruction set and
//!     the only matrixing on targets without one-pass SIMD.
//!
//! # The cosine tables in this file
//!
//!     The standard's matrixing weights every band `k` (0 to 31) into every
//!     history value `i` (0 to 63) with the number
//!     `cos((16 + i) * (2k + 1) * pi / 64)`.
//!     The full 64-by-32 table is one fixed set of numbers,
//!     and `matrix()` builds it for the tests only,
//!     because the fast code never needs the whole table:
//!     `half_dct()` holds the 32 distinct rows of
//!     `cos(m * (2k + 1) * pi / 64)` for `m` from 0 to 31 and `k` from 0 to 15
//!     (the 16 fold pairs already summed),
//!     and `half_dct_t()` holds the same numbers transposed so the 32 `m` values
//!     for one `k` sit next to each other for vector lanes.
//!     In every table the entry is a weight between -1 and 1;
//!     a band whose position lines up with the row's angle gets a weight near 1
//!     or -1,
//!     and one half a period away gets a weight near 0.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function matrixingFast(s: Float32Array): Float32Array;
//! export function halfDctT(): Float32Array[];
//! export function expandG(g: Float32Array): Float32Array;
//! export function windowScalar(fifo: Float32Array, d: Float32Array, head: number, out: Float32Array): void;
//! export function windowScalarInto(fifo: Float32Array, d: Float32Array, head: number, out: Float32Array): void;
//! ```

/// What:
///     `PI` is the circle constant in double precision (`f64`),
///     the unit the cosine angles are built in.
///     Its sibling `std::f32::consts::PI` is the same constant in 32-bit floats
///     (less accurate) and a literal `3.14159` is a hand-rounded decimal;
///     computing the angle in `f64` keeps the rounded cosine accurate and casts to `f32` only at the end.
/// Why:
///     Every table entry is the cosine of a fraction of `pi`;
///     using the 32-bit constant would shift the angles enough to change the tables' bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PI = Math.PI; // a JavaScript number is a double
/// ```
use std::f64::consts::PI;

/// What:
///     `MaybeUninit` is Rust's wrapper for storage that has room for an `f32` but may not hold a valid one yet.
///     Its siblings are `f32` (always initialised) and `Option<f32>` (a number or nothing);
///     writing through `MaybeUninit` does not drop an old value and
///     tells the compiler someone else promises to write before reading.
/// Why:
///     `window_scalar_into` writes one 32-sample block into the decoder's output buffer without zeroing it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing to import: a Float32Array is always initialised.
/// ```
use std::mem::MaybeUninit;

/// What:
///     `OnceLock` is a cell that holds a value built once on the first read and
///     then only borrowed,
///     safe to share between threads.
///     Its siblings are `static mut` (unsafe mutable global),
///     `LazyLock` (builds through a closure) and a plain `static` (needs a `const` initializer,
///     which a function call is not);
///     `OnceLock::get_or_init` runs the builder once and every later caller borrows the same table.
/// Why:
///     Building the cosine tables takes trigonometry once per process;
///     every pass of every stream reuses the same fixed table without copying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cached: Float32Array | undefined;
/// function table(): Float32Array { return cached ??= buildTable(); }
/// ```
use std::sync::OnceLock;

/// What:
///     `Det` is the crate's trait that adds the `dcos` method to `f64`:
///     `dcos` computes a double-precision cosine with the same bits as the
///     standard's C math library on every platform.
///     Its sibling is the built-in `f64::cos` method (available without a trait,
///     but whose last bits vary between platforms' math libraries).
/// Why:
///     The cosine tables must hold the same numbers on every target or two
///     machines would decode the same stream differently;
///     calling `.dcos()` uses the package's copied fdlibm routine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Math.cos(x).
/// ```
use crate::dmath::Det;

/// What:
///     `SUBBANDS` is 32,
///     the number of frequency bands in one pass.
///     Its siblings are the loop variable types (`usize` for array lengths,
///     `u32` for counts in stream parsing);
///     array lengths in Rust need `usize` constants,
///     and this is that constant.
/// Why:
///     Every matrixing signature and table row is sized by it;
///     naming it once stops a table's width and the loop bound from disagreeing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SUBBANDS } from "../../frame.ts";
/// ```
use crate::frame::SUBBANDS;

/// What:
///     `matrix` returns the full dense 64-by-32 table `N[i][k] = cos((16 + i) * (2k + 1) * pi / 64)`,
///     built once for the tests.
/// Why:
///     The fast matrixing uses symmetries and only the 32 half-size rows;
///     this dense table is the standard's literal definition the tests check
///     the fast version against (`fast_matrixing_matches_dense` and `matrix_matches_cosine_formula`),
///     so one bug in the index or sign map shows as a large error there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrix(): Float32Array[] { return table; } // 64 rows of 32 weights
/// ```
#[cfg(test)]
fn matrix() -> &'static [[f32; SUBBANDS]; 64] {
    /// What:
    ///     `T` is the once-built table of 64 rows,
    ///     each row 32 `f32` weights.
    /// Why:
    ///     Tests call `matrix()` many times;
    ///     the trig table is built once per process and borrowed afterwards.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const T: Float32Array[] = [];
    /// ```
    static T: OnceLock<[[f32; SUBBANDS]; 64]> = OnceLock::new();
    // What:
    //     `T.get_or_init(build_matrix)` returns the table, building it on the
    //     first call, and this is the function's return value.
    // Why:
    //     The builder is a named function because the linter requires a named
    //     path where a closure captures nothing;
    //     the result is borrowed for the rest of the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T; // filled on first call
    // ```
    return T.get_or_init(build_matrix);
}

/// What:
///     `build_matrix` fills the 64-by-32 cosine table once:
///     row `i` (0 to 63) and column `k` (0 to 31) hold `cos((16 + i) * (2k + 1) * pi / 64)`.
/// Why:
///     This is the literal definition of the standard's matrixing coefficients
///     and the source of truth the tests use;
///     it runs only inside `OnceLock`'s first initialisation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildMatrix(): number[][] {
///   const n = Array.from({ length: 64 }, () => new Float32Array(32));
///   for (let i = 0; i < 64; i++)
///     for (let k = 0; k < 32; k++)
///       n[i][k] = Math.fround(Math.cos(Math.PI / 64 * (16 + i) * (2 * k + 1)));
///   return n;
/// }
/// ```
#[cfg(test)]
fn build_matrix() -> [[f32; SUBBANDS]; 64] {
    // What:
    //     `n` is the 64-row table being filled, initially zeros.
    // Why:
    //     Rust arrays are fixed size, so the table is built in place and returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const n = Array.from({ length: 64 }, () => new Float32Array(32));
    // ```
    let mut n = [[0f32; SUBBANDS]; 64];
    // What:
    //     `n.iter_mut().enumerate()` walks the 64 rows with their index `i`.
    // Why:
    //     The angle for a row needs `16 + i`;
    //     `enumerate` supplies `i` without a separate counter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 64; i++) { const row = n[i]; ... }
    // ```
    for (i, row) in n.iter_mut().enumerate() {
        // What:
        //     `row.iter_mut().enumerate()` walks the 32 columns of this row with
        //     their index `k`.
        // Why:
        //     The angle also needs `2k + 1`;
        //     `enumerate` gives `k` while the mutable reference writes the cell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 32; k++) row[k] = ...;
        // ```
        for (k, c) in row.iter_mut().enumerate() {
            // What:
            //     Store the `f32` nearest to
            //     `cos(pi / 64 * (16 + i) * (2k + 1))` into this cell.
            // Why:
            //     This is the standard's weight for band `k` in history value
            //     `16 + i`, computed in double precision and rounded once to
            //     `f32`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *c = Math.fround(Math.cos(Math.PI / 64 * (16 + i) * (2 * k + 1)));
            // ```
            *c = (PI / 64.0 * (16 + i) as f64 * (2 * k + 1) as f64).dcos() as f32;
        }
    }
    // What:
    //     Return the filled table by value to `OnceLock`.
    // Why:
    //     The lock stores it and hands out a shared reference afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return n;
    // ```
    return n;
}

/// What:
///     `half_dct` returns the 32-by-16 table `C[m][k] = cos(m * (2k + 1) * pi / 64)` for `m` from 0 to 31 and `k` from
///     0 to 15,
///     built once.
///     It holds the 32 distinct sums `G[m]` the fast matrixing needs after the
///     band fold pairs band `k` with band `31 - k`.
/// Why:
///     Each `G[m]` is a dot product of one 16-entry row with the folded band values;
///     keeping 32 rows of 16 numbers instead of the full 64-by-32 matrix is what
///     makes 512 multiplications replace 2,048.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function halfDct(): Float32Array[] { return table; } // 32 rows of 16 weights
/// ```
fn half_dct() -> &'static [[f32; 16]; 32] {
    /// What:
    ///     `T` is the once-built 32-row table of 16 `f32` weights per row.
    /// Why:
    ///     SIMD matrixing reads it on every pass;
    ///     building once removes the trigonometry from the hot loop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const T: Float32Array[] = [];
    /// ```
    static T: OnceLock<[[f32; 16]; 32]> = OnceLock::new();
    // What:
    //     Return the shared table, initialising it through `build_half_dct` on
    //     the first call.
    // Why:
    //     A named function is passed because the linter avoids unused-capture
    //     closures; the table is built once and borrowed forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T;
    // ```
    return T.get_or_init(build_half_dct);
}

/// What:
///     `build_half_dct` fills the 32-by-16 cosine table once:
///     row `m` and column `k` hold `cos(m * (2k + 1) * pi / 64)`.
/// Why:
///     These are the weights for the 32 distinct sums `G[m]`;
///     every matrixing kernel (scalar and vector) reads them as its cosine constants,
///     so the table must be the same bits everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildHalfDct(): number[][] {
///   const c = Array.from({ length: 32 }, () => new Float32Array(16));
///   for (let m = 0; m < 32; m++)
///     for (let k = 0; k < 16; k++)
///       c[m][k] = Math.fround(Math.cos(Math.PI / 64 * m * (2 * k + 1)));
///   return c;
/// }
/// ```
fn build_half_dct() -> [[f32; 16]; 32] {
    // What:
    //     `c` is the 32-row table being filled.
    // Why:
    //     It is built in place and handed to the `OnceLock`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const c = Array.from({ length: 32 }, () => new Float32Array(16));
    // ```
    let mut c = [[0f32; 16]; 32];
    // What:
    //     Walk the 32 rows with index `m`.
    // Why:
    //     The angle uses `m`;
    //     `enumerate` gives it while `row` is a mutable borrow of the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let m = 0; m < 32; m++) { const row = c[m]; ... }
    // ```
    for (m, row) in c.iter_mut().enumerate() {
        // What:
        //     Walk the 16 fold-pair columns with index `k`.
        // Why:
        //     Each column is one pair of bands `k` and `31 - k`;
        //     `k` enters the angle `(2k + 1) * pi / 64`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 16; k++) row[k] = ...;
        // ```
        for (k, e) in row.iter_mut().enumerate() {
            // What:
            //     Store the `f32` nearest to `cos(m * (2k + 1) * pi / 64)`.
            // Why:
            //     This is the exact weight for `G[m]`'s term `k` under the
            //     `k`-fold symmetry; all fast matrixing reads it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *e = Math.fround(Math.cos(Math.PI / 64 * m * (2 * k + 1)));
            // ```
            *e = (PI / 64.0 * m as f64 * (2 * k + 1) as f64).dcos() as f32;
        }
    }
    // What:
    //     Return the filled 32-by-16 table.
    // Why:
    //     `OnceLock` stores it and returns the shared reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return c;
    // ```
    return c;
}

/// What:
///     `matrixing_fast` turns one pass's 32 band values `s` into the 64 history
///     values `V` of that pass using two exact cosine symmetries,
///     so it does 512 multiplications instead of the dense matrix's 2,048.
///     It computes 32 distinct sums `G[m] = sum over k of cos(m * (2k + 1) * pi / 64) * (s[k] plus or minus
///     s[31 - k])` (plus for even `m`,
///     minus for odd `m`),
///     then maps those 32 values to the 64 outputs with signs and indices.
/// Why:
///     The matrixing feeds every pass of playback and its dense form costs four times the multiplications;
///     the symmetries are exact so the result equals the dense formula up to a
///     tiny rounding difference from summing in a different order,
///     pinned by `fast_matrixing_matches_dense` and `matrixing_fast_matches_serial`.
///
/// # An example in numbers
///     If a pass has 1.0 in band 0 and 0.0 in every other band,
///     then `plus[0] = 1` and `minus[0] = 1` and all other folded pairs are 0,
///     so `G[m] = cos(m * pi / 64)`:
///     `G[0] = 1`, `G[16] = 0.7071` and `G[31] = 0.0491`.
///     `expand_g` then gives `V[0] = G[16] = 0.7071`, `V[16] = 0`,
///     `V[32] = -G[16] = -0.7071` and `V[48] = -G[0] = -1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixingFast(s: Float32Array): Float32Array {
///   const plus = new Float32Array(16), minus = new Float32Array(16);
///   for (let k = 0; k < 16; k++) { plus[k] = s[k] + s[31 - k]; minus[k] = s[k] - s[31 - k]; }
///   const ct = halfDctT(); // ct[k][m] = cos(m * (2k + 1) * pi / 64)
///   const g = new Float32Array(32);
///   for (let k = 0; k < 16; k++)
///     for (let m = 0; m < 32; m += 2) {
///       g[m] += ct[k][m] * plus[k];
///       g[m + 1] += ct[k][m + 1] * minus[k];
///     }
///   return expandG(g);
/// }
/// ```
pub(super) fn matrixing_fast(s: &[f32; SUBBANDS]) -> [f32; 64] {
    // What:
    //     `plus[k] = s[k] + s[31 - k]` and `minus[k] = s[k] - s[31 - k]` fold
    //     each pair of bands that the cosine symmetry relates.
    //     The cosine of `m * (63 - 2k) * pi / 64` equals
    //     `(-1)^m * cos(m * (2k + 1) * pi / 64)`,
    //     so even `m` sums the pair and odd `m` subtracts it.
    // Why:
    //     Folding halves the number of multiplications from 32 to 16 per output
    //     `G[m]`;
    //     the two arrays are the 16 sums and 16 differences reused by all 32
    //     outputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plus = new Float32Array(16), minus = new Float32Array(16);
    // for (let k = 0; k < 16; k++) {
    //   plus[k] = s[k] + s[31 - k];
    //   minus[k] = s[k] - s[31 - k];
    // }
    // ```
    let mut plus = [0f32; 16];
    let mut minus = [0f32; 16];
    // What:
    //     `k` walks the 16 band pairs; `s[k]` and `s[31 - k]` are the mirror
    //     bands.
    // Why:
    //     This fills both folded arrays in one pass over the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) { ... }
    // ```
    for k in 0..16 {
        // What:
        //     `plus[k]` is the sum of the pair and `minus[k]` their difference.
        // Why:
        //     Even `m` uses the sum and odd `m` the difference, as the `(-1)^m`
        //     sign says.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plus[k] = s[k] + s[31 - k];
        // minus[k] = s[k] - s[31 - k];
        // ```
        plus[k] = s[k] + s[31 - k];
        minus[k] = s[k] - s[31 - k];
    }
    // What:
    //     `ct` borrows the transposed half table, where `ct[k][m]` is the cosine
    //     for fold pair `k` and output `m`.
    // Why:
    //     With `k` outer, row `ct[k]` holds all 32 `m` cosine values contiguously
    //     so the inner loop reads them in order and the optimizer can vectorise
    //     across `m`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = halfDctT();
    // ```
    let ct = half_dct_t();
    // What:
    //     `g` is the 32 distinct sums `G[0..31]`, each accumulating its 16 terms
    //     in `k` order.
    // Why:
    //     Keeping all 32 accumulators live together means each tap's multiply and
    //     add has no dependency on the previous `m`, unlike one dot product at a
    //     time;
    //     the accumulation order per `G[m]` stays the original one, so it is
    //     bit-identical to the serial form (pinned by
    //     `matrixing_fast_matches_serial`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const g = new Float32Array(32);
    // ```
    let mut g = [0f32; 32];
    // What:
    //     Outer loop over the 16 fold pairs `k`.
    // Why:
    //     For each pair, one cosine row `ct[k]` is read and applied to all 32
    //     outputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) { ... }
    // ```
    for k in 0..16 {
        // What:
        //     `p` is the pair sum and `q` the pair difference for this `k`.
        // Why:
        //     Even `m` multiplies `p` and odd `m` multiplies `q`, so binding them
        //     once avoids indexing `plus`/`minus` in the inner loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const p = plus[k], q = minus[k];
        // ```
        let (p, q) = (plus[k], minus[k]);
        // What:
        //     `m` steps by 2 over the 32 outputs, handling the even output `m`
        //     with `p` and the odd output `m + 1` with `q`.
        // Why:
        //     The parity of `m` decides which folded value multiplies the cosine;
        //     pairs of outputs share one loop step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let m = 0; m < 32; m += 2) { ... }
        // ```
        for m in (0..32).step_by(2) {
            // What:
            //     Add this pair's contribution to even output `g[m]` and odd
            //     output `g[m + 1]`.
            // Why:
            //     Each `G[m]` must sum all 16 pairs in the same order as the dense
            //     formula's dot product to stay bit-identical.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // g[m] += ct[k][m] * p;
            // g[m + 1] += ct[k][m + 1] * q;
            // ```
            g[m] += ct[k][m] * p;
            g[m + 1] += ct[k][m + 1] * q;
        }
    }
    // What:
    //     Return the 64 history values `expand_g(&g)` makes from the 32 sums.
    // Why:
    //     The output needs 64 history values, not 32;
    //     the sign-and-index expansion is exact and shared with the vector code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expandG(g);
    // ```
    return expand_g(&g);
}

/// What:
///     `half_dct_t` returns the same 32-by-16 cosine numbers as `half_dct` but transposed to a 16-by-32 table:
///     `ct[k][m] = cos(m * (2k + 1) * pi / 64)`,
///     built once.
/// Why:
///     Each matrixing kernel accumulates over `k` for 32 outputs `m`;
///     with `m` contiguous in memory the 32 outputs sit in adjacent vector lanes,
///     so a SIMD instruction updates 8 or 4 outputs at once while every output
///     still adds its terms in the original `k` order (a horizontal sum over `k`
///     would reassociate and stop being bit-identical).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function halfDctT(): Float32Array[] { return table; } // 16 rows of 32 weights
/// ```
pub(super) fn half_dct_t() -> &'static [[f32; 32]; 16] {
    /// What:
    ///     `T` is the once-built 16-row table,
    ///     each row 32 `f32` cosines.
    /// Why:
    ///     Every matrixing pass reads these rows;
    ///     building them once keeps the trig cost out of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const T: Float32Array[] = [];
    /// ```
    static T: OnceLock<[[f32; 32]; 16]> = OnceLock::new();
    // What:
    //     Return the transposed table, building it through `build_half_dct_t`
    //     on the first call.
    // Why:
    //     The builder is passed by path so no unused-closure warning fires;
    //     the table is read for the rest of the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T;
    // ```
    return T.get_or_init(build_half_dct_t);
}

/// What:
///     `build_half_dct_t` copies `half_dct` transposed:
///     `t[k][m] = half_dct()[m][k]`.
/// Why:
///     The transposition is done once here so hot loops read a contiguous row of
///     32 output weights for each fold pair `k`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildHalfDctT(): number[][] {
///   const c = halfDct();
///   const t = Array.from({ length: 16 }, () => new Float32Array(32));
///   for (let m = 0; m < 32; m++) for (let k = 0; k < 16; k++) t[k][m] = c[m][k];
///   return t;
/// }
/// ```
fn build_half_dct_t() -> [[f32; 32]; 16] {
    // What:
    //     `c` borrows the 32-by-16 `half_dct` table this function transposes.
    // Why:
    //     Both tables are the same numbers in two layouts;
    //     reading the slightly cheaper-to-build one avoids computing cosines twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const c = halfDct();
    // ```
    let c = half_dct();
    // What:
    //     `t` is the 16-by-32 destination, filled below.
    // Why:
    //     Returning it by value hands it to the `OnceLock`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t = Array.from({ length: 16 }, () => new Float32Array(32));
    // ```
    let mut t = [[0f32; 32]; 16];
    // What:
    //     Walk the 32 rows of `c` with index `m`.
    // Why:
    //     `m` is the column index in the transposed table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let m = 0; m < 32; m++) { const row = c[m]; ... }
    // ```
    for (m, row) in c.iter().enumerate() {
        // What:
        //     Walk `row`'s 16 values with index `k`.
        // Why:
        //     `k` is the row index in the transposed table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 16; k++) t[k][m] = row[k];
        // ```
        for (k, v) in row.iter().enumerate() {
            // What:
            //     Copy this value into transposed position `[k][m]`.
            // Why:
            //     This one assignment swaps the two loop indices.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // t[k][m] = v;
            // ```
            t[k][m] = *v;
        }
    }
    // What:
    //     Return the transposed 16-by-32 table.
    // Why:
    //     `OnceLock` stores it for every later pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return t;
    // ```
    return t;
}

/// What:
///     `expand_g` turns the 32 distinct matrixing sums `G[0..31]` into the 64
///     history values `V[0..63]` by sign and index:
///     `V[0..16] = G[16..32]`,
///     `V[16] = 0`,
///     `V[17..48]` is `-G[31]` down to `-G[1]`,
///     and `V[48..64]` is `-G[0..16]`.
/// Why:
///     The standard defines 64 history values,
///     but their cosines repeat with signs because `cos((m + 64)x) = -cos(mx)` and `cos((64 - m)x) = -cos(mx)`
///     for `x = (2k + 1) * pi / 64`;
///     this map is the exact consequence of those two identities and costs no arithmetic beyond a negation.
///     It is shared by the scalar and AVX matrixing,
///     and pinned by `matrix_matches_cosine_formula` and `fast_matrixing_matches_dense`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expandG(g: Float32Array): Float32Array {
///   const v = new Float32Array(64);
///   for (let i = 0; i < 64; i++) {
///     if (i < 16) v[i] = g[16 + i];
///     else if (i === 16) v[i] = 0;
///     else if (i < 48) v[i] = -g[48 - i];
///     else v[i] = -g[i - 48];
///   }
///   return v;
/// }
/// ```
#[inline]
pub(super) fn expand_g(g: &[f32; 32]) -> [f32; 64] {
    // What:
    //     `vv` is the 64-value history array being filled.
    // Why:
    //     `expand_g` returns an owned array; every slot is written by the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vv = new Float32Array(64);
    // ```
    let mut vv = [0f32; 64];
    // What:
    //     Walk all 64 output slots with index `i` and a mutable borrow `vi`.
    // Why:
    //     The index alone decides which `G` value and sign fill the slot,
    //     so one loop covers all four ranges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 64; i++) vv[i] = ...;
    // ```
    for (i, vi) in vv.iter_mut().enumerate() {
        // What:
        //     Pick the source sum by `i`'s range:
        //     indices 0..15 copy `g[16 + i]`,
        //     index 16 is the constant 0 (the cosine of `pi / 2`),
        //     indices 17..47 negate `g[48 - i]`,
        //     and indices 48..63 negate `g[i - 48]`.
        // Why:
        //     These are the two cosine symmetries applied to the standard's
        //     `V[i] = sum_k cos((16 + i)(2k + 1)pi / 64) s[k]`:
        //     subtracting 64 from the angle flips the sign and reflecting around 64
        //     flips it again, which is why the middle run walks `G` backwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // *vi = i < 16 ? g[16 + i] : i === 16 ? 0 : i < 48 ? -g[48 - i] : -g[i - 48];
        // ```
        *vi = if i < 16 {
            g[16 + i]
        } else if i == 16 {
            0.0
        } else if i < 48 {
            -g[48 - i]
        } else {
            -g[i - 48]
        };
    }
    // What:
    //     Return the filled 64-value array.
    // Why:
    //     Callers receive the history slot by value from the matrixing function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return vv;
    // ```
    return vv;
}

/// What:
///     `window_scalar_into` writes the scalar window sum's 32 samples into a block of uninitialised output storage.
/// Why:
///     The decoder appends into memory it has not zeroed;
///     this wrapper computes one block in a local array and copies each sample
///     through `MaybeUninit::write` so every slot is initialised once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowScalarInto(fifo: Float32Array, d: Float32Array, head: number, out: Float32Array): void {
///   windowScalar(fifo, d, head, out); // out is uninitialised in Rust, same indices
/// }
/// ```
#[inline]
pub(super) fn window_scalar_into(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    // What:
    //     `block` is a temporary 32-sample array the scalar sum can write into.
    // Why:
    //     `window_scalar` takes ordinary `&mut [f32; 32]`;
    //     computing there and then moving each value into `out` reuses the
    //     existing scalar oracle without duplicating its loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const block = new Float32Array(32);
    // ```
    let mut block = [0f32; 32];
    // What:
    //     Fill `block` with the window sum at this ring head.
    // Why:
    //     This is the scalar arithmetic the vector twins match bit for bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // windowScalar(fifo, d, head, block);
    // ```
    window_scalar(fifo, d, head, &mut block);
    // What:
    //     Copy each of the 32 samples into the corresponding uninitialised slot
    //     with `write`.
    // Why:
    //     `write` initialises the slot without reading or dropping old contents,
    //     so every slot of `out` becomes valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let j = 0; j < 32; j++) out[j] = block[j];
    // ```
    for (o, x) in out.iter_mut().zip(block) {
        o.write(x);
    }
}

/// What:
///     `window_scalar` computes one block of 32 output samples from the history ring `fifo`,
///     the window weights `d` and the physical ring head `head`:
///     for each output sample `j`,
///     `out[j] = sum over i from 0 to 7 of V[128 i + j] * D[64 i + j] + V[128 i + 96 + j] * D[64 i + 32 + j]`,
///     where logical history index `L` is `fifo[(head + L) & 1023]`.
///     It is the scalar oracle the SIMD twins are gated against and the fallback
///     where no vector kernel exists.
/// Why:
///     This is step 2 of the filterbank,
///     the sum that blends the last 16 passes into 32 smooth samples;
///     keeping the plain loop lets every SIMD twin be compared bit for bit with
///     the same accumulation order (i ascending,
///     the `a` term before the `b` term).
///
/// # An example in numbers
///     If the newest 64 history values are all zero except `V[1] = 1.0`,
///     then output sample `1` is `1.0 * D[1] = -0.000015259`
///     and every other output sample of the block is zero;
///     the next passes carry that 1.0 older by 64 positions per pass so it meets
///     the other 15 window taps for sample 1.
///
/// # A warning kept from an earlier optimization
///     Masking the second offset with 960 instead of 1023 looked equivalent
///     because the first offset is 64-aligned;
///     it is wrong for the second offset because adding 96 leaves bit 5 set
///     (96 mod 64 = 32), and clearing that bit destroys signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowScalar(fifo: Float32Array, d: Float32Array, head: number, out: Float32Array): void {
///   out.fill(0);
///   for (let i = 0; i < 8; i++) {
///     const a = (head + i * 128) & 0x3c0;
///     const b = (head + i * 128 + 96) & 1023;
///     for (let j = 0; j < 32; j++) {
///       out[j] += fifo[a + j] * d[i * 64 + j];
///       out[j] += fifo[b + j] * d[i * 64 + 32 + j];
///     }
///   }
/// }
/// ```
#[inline]
pub(super) fn window_scalar(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [f32; 32],
) {
    // What:
    //     Clear the 32 output samples before summing products into them.
    // Why:
    //     Each sample accumulates 16 products with `+=`;
    //     starting from zero keeps the exact addition order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // out.fill(0);
    // ```
    out.fill(0.0);
    // What:
    //     `i` walks the 8 pairs of window rows (16 taps) that feed every output
    //     sample.
    // Why:
    //     The standard's 512 weights are grouped in 8 blocks of 64 per pass;
    //     each block supplies one `a` term and one `b` term to all 32 outputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 8; i++) { ... }
    // ```
    for i in 0..8 {
        // What:
        //     `a = (head + i * 128) & 0x3C0` (960) and
        //     `b = (head + i * 128 + 96) & 1023` are the physical history indices
        //     of the two 32-value runs for this tap pair.
        //     `head` is a multiple of 64, so `head + i * 128` is a multiple of 64
        //     and masking it with 960 equals masking with 1023 while also proving
        //     `a <= 960`;
        //     `+ 96` is not 64-aligned, so its mask must be the full 1023.
        // Why:
        //     These two masks turn the circular ring into two contiguous slices
        //     without a branch and tell the compiler the slices stay inside the
        //     1,024-element array.
        //     The asymmetry is deliberate and a refuted change tried to narrow the
        //     second mask too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = (head + i * 128) & 0x3c0;
        // const b = (head + i * 128 + 96) & 1023;
        // ```
        let a = (head + i * 128) & 0x3C0; // 960
        let b = (head + i * 128 + 96) & 1023;
        // What:
        //     Borrow the two 32-value history runs `fa`, `fb` and the two 32-value
        //     window rows `da`, `db` as fixed-length slices.
        // Why:
        //     Fixed lengths prove the inner loop's `j` index is in bounds for all
        //     four, removing 512 bounds checks per call;
        //     `d` is 512 floats and `i` reaches 7, so its two rows end at index
        //     512.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fa = fifo.subarray(a, a + 32), fb = fifo.subarray(b, b + 32);
        // const da = d.subarray(i * 64, i * 64 + 32), db = d.subarray(i * 64 + 32, i * 64 + 64);
        // ```
        let (fa, fb) = (&fifo[a..a + 32], &fifo[b..b + 32]);
        let (da, db) = (&d[i * 64..i * 64 + 32], &d[i * 64 + 32..i * 64 + 64]);
        // What:
        //     For each of the 32 outputs `j`, add the `a` product and then the `b`
        //     product to `out[j]`.
        // Why:
        //     Keeping `i` outer makes all four operand slices contiguous and lets
        //     the compiler vectorize across `j`,
        //     and keeping the `a` term before the `b` term preserves the exact
        //     addition order the vector twins match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let j = 0; j < 32; j++) {
        //   out[j] += fa[j] * da[j];
        //   out[j] += fb[j] * db[j];
        // }
        // ```
        for j in 0..32 {
            // What:
            //     `out[j] += fa[j] * da[j]` adds this tap's first product.
            // Why:
            //     It is the `V[128i + j] * D[64i + j]` term of the formula.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // out[j] += fa[j] * da[j];
            // ```
            out[j] += fa[j] * da[j];
            // What:
            //     `out[j] += fb[j] * db[j]` adds this tap's second product.
            // Why:
            //     It is the `V[128i + 96 + j] * D[64i + 32 + j]` term; adding it
            //     after the first keeps the scalar order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // out[j] += fb[j] * db[j];
            // ```
            out[j] += fb[j] * db[j];
        }
    }
}

/// What:
///     `tests` is the sidecar test module `scalar_tests.rs` beside this file.
///     It checks the fast matrixing against the serial dot product and the dense table,
///     and checks the dense table against the cosine formula.
/// Why:
///     The tests stay out of this module so the arithmetic reads without fixtures,
///     and the repository's sidecar rule requires them in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./scalar_tests.ts"; // only in the test runner
/// ```
#[cfg(test)]
#[path = "scalar_tests.rs"]
mod tests;
