//! What:
//!     The cosine and window tables of the MP3 hybrid synthesis inverse MDCT.
//!     Every table is built once from its mathematical formula and then borrowed for the life of the process.
//! Why:
//!     The transform kernel multiplies each of a subband's 18 frequency lines by a table of cosines for
//!     every one of its 36 time samples,
//!     and every subband is multiplied by the same 36-sample window.
//!     Computing those sine and cosine values per granule would repeat millions of trig calls,
//!     and keeping the formulas in this one file lets a reader see the signs and window shapes directly.
//!
//! What the sound gets:
//!     For a long block,
//!     one frequency line `k = 0` with amplitude `1` in subband 0 and no earlier tail produces the
//!     36-sample waveform `cos(pi/72 * (2n + 19))` for output sample `n`,
//!     multiplied sample by sample by the rising long window `sin(pi/36 * (n + 0.5))`.
//!     At `n = 0` the cosine is `cos(19 * pi/72)`,
//!     about `0.6756`,
//!     and the window is `sin(pi/72)`,
//!     about `0.0436`,
//!     so the first output sample is about `0.0295`.
//!     At `n = 17` the cosine is `cos(53 * pi/72)`,
//!     about `-0.6756`,
//!     and the window is `sin(35 * pi/72)`,
//!     about `0.9969`,
//!     so the waveform reaches about `-0.6735` just before the middle.
//!     The cosine alternates sign because one frequency line at the bottom of a band stands for a
//!     wave that goes through half a cycle across the 36 samples,
//!     and the window is what fades that wave in and out so the next granule's tail can join it smoothly.
//!     A short block uses the 12-point table instead:
//!     one frequency line with amplitude `1` produces 12 samples whose middle sample `n = 5` is `cos(17 * pi/24)`,
//!     about `-0.6088`,
//!     windowed by `sin(11 * pi/24)`,
//!     about `0.9914`,
//!     to about `-0.6036`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Kernels = {
//!   cos36: Float32Array; // 36 rows x 18 columns
//!   cos12: Float32Array; // 12 rows x 6 columns
//!   win: Float32Array[]; // rows: Long, Start, Stop, unused
//!   winShort: Float32Array; // 12 values
//! };
//! export function kernels(): Kernels;
//! export const IMDCT_N: number[];
//! export const IMDCT_N_AVX: number[];
//! export function cos36_t(): Float32Array;
//! export function cos36_t_avx(): Float32Array;
//! ```

/// What:
///     `use std::f64::consts::PI;` imports the mathematical constant pi as a 64-bit floating-point number.
///     Its siblings are `std::f32::consts::PI`,
///     which has only 24 bits of fraction and would round the angles more coarsely,
///     and a decimal literal such as `3.141592653589793`,
///     which is the same value but hides its name.
/// Why:
///     The table angles are multiples of pi divided by 72 or 24,
///     so every sine and cosine starts from this one exact-as-`f64` ratio before the final narrowing cast to `f32`.
///     Computing the angle in `f64` first keeps the rounded `f32` table entry the same on every target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PI = Math.PI;
/// ```
use std::f64::consts::PI;

/// What:
///     `use std::sync::OnceLock;` imports a cell that starts empty and holds one value after the first
///     writer fills it,
///     safely shared across threads.
///     Its siblings are `static mut`,
///     which needs unsafe access and is easy to race,
///     and `std::sync::LazyLock`,
///     which also computes lazily but always through its own closure stored at the static.
///     `OnceLock::get_or_init` runs the closure only on the first call and returns a reference to the
///     stored value on every later call.
/// Why:
///     Building the trig tables calls sine and cosine 1,104 times,
///     and every granule of every channel in the process reuses the same immutable tables.
///     A plain `static` cannot call `dcos` or `dsin` in its initializer because those are not `const` functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, using a module variable initialized once and returned by a function.
/// let cached: Kernels | undefined;
/// ```
use std::sync::OnceLock;

/// What:
///     `use crate::dmath::Det;` imports the crate's private trait of deterministic maths methods.
///     `Det` provides `.dcos()` and `.dsin()` on `f64`:
///     the same sine and cosine algorithms on every platform,
///     copied from the Rust `libm` crate instead of the platform C maths library.
/// Why:
///     The standard maths library may differ by one last bit between CPUs,
///     and a one-bit difference in a table entry would make the SIMD and scalar twins disagree or make
///     decoded samples differ between machines.
///     The trait brings those methods into scope for the table builders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Math.cos and Math.sin, with the same implementation on every platform.
/// ```
use crate::dmath::Det;

/// What:
///     `Kernels` is the one bundle of precomputed tables the hybrid IMDCT reads:
///     the two cosine tables,
///     the long/start/stop window rows,
///     the short window,
///     and on x86-64,
///     the two compact lanes the short AVX kernel loads.
///     It is a plain record borrowed by every subband,
///     not an owned value passed by copy,
///     because every field is a fixed-size array.
/// Why:
///     One bundle initialized once in `kernels` means the two long transforms,
///     the short transform,
///     the window lookup and the SIMD transposes all read the same memory and cannot drift.
///     The `pub(super)` visibility lets the sibling files under `decode::imdct` read the fields without
///     exposing the table type to the rest of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kernels = {
///   cos36: Float32Array; // 36 x 18
///   cos12: Float32Array; // 12 x 6
///   win: Float32Array[]; // 4 x 36
///   winShort: Float32Array; // 12
/// };
/// ```
pub(super) struct Kernels {
    /// What:
    ///     `cos36: [[f32; 18]; 36]` is the long-block IMDCT cosine table:
    ///     36 output rows `n`,
    ///     each holding 18 frequency columns `k`,
    ///     where entry `[n][k]` is `cos((PI / 72) * (2n + 19) * (2k + 1))`.
    ///     The siblings of this type are a flat `Vec<f32>`,
    ///     which would allocate its buffer on the heap and need one index multiply per lookup,
    ///     and a `[[f64; 18]; 36]`,
    ///     whose doubles would double the table size and change the rounded arithmetic.
    ///     `f32` is the decoder's sample precision because the synthesis kernels operate on single
    ///     precision floats and keep the same rounding as the imported decoder.
    /// Why:
    ///     The scalar long transform reads one row per output sample,
    ///     and the SIMD kernels transpose this same table once so each lane owns one output.
    ///     Its two exact symmetries let the decoder compute only half the rows.
    pub(super) cos36: [[f32; 18]; 36],
    /// What:
    ///     `cos12: [[f32; 6]; 12]` is the short-block IMDCT cosine table:
    ///     12 output rows `n` by 6 frequency columns `k`,
    ///     entry `[n][k] = cos((PI / 24) * (2n + 7) * (2k + 1))`.
    ///     Its siblings are a `Vec<f32>` for dynamic sizing and `[[f64; 6]; 12]` for double precision;
    ///     the shape is fixed at compile time and the sample type is `f32` for the same reason as `cos36`.
    /// Why:
    ///     Each short subband runs three of these 12-point transforms,
    ///     and the short scalar arm writes one mirrored pair of windowed outputs per row of this table.
    pub(super) cos12: [[f32; 6]; 12],
    /// What:
    ///     `win: [[f32; 36]; 4]` holds the four possible 36-sample block windows.
    ///     Row 0 is the Long window,
    ///     row 1 the Start window,
    ///     row 2 is unused,
    ///     and row 3 the Stop window;
    ///     the Short window is kept separately in `win_short` because it is only 12 samples long.
    ///     Its siblings are a `Vec<[f32; 36]>` and a `[[f32; 36]; 3]`;
    ///     the array is fixed and row 2 is kept as a zero row so the window type number
    ///     `0, 1, 3` can index it directly without a mapping branch.
    ///     That spare row costs 144 bytes once per process.
    /// Why:
    ///     Each block type selects one row by its bitstream type number and multiplies the transform
    ///     output sample by sample.
    ///     The four rows together let a long-to-short or short-to-long switch fade without a click.
    pub(super) win: [[f32; 36]; 4],
    /// What:
    ///     `win_short: [f32; 12]` is the short-block window:
    ///     sample `n` is `sin((PI / 12) * (n + 0.5))`.
    ///     Its siblings are a `Vec<f32>`,
    ///     which would allocate,
    ///     and `[f64; 12]`,
    ///     which would hold wider numbers than the `f32` samples they multiply.
    /// Why:
    ///     The three short transforms of a short subband each multiply their 12 outputs by this one
    ///     rising-and-falling curve,
    ///     so the overlapping short blocks add to a steady gain.
    pub(super) win_short: [f32; 12],
    /// What:
    ///     `cos12_t: [[f32; 8]; 6]` is `cos12` transposed for the x86-64 short AVX kernel:
    ///     six rows for the six frequency lines,
    ///     eight lanes holding the cosine values for the eight outputs `[0, 1, 2, 2, 6, 7, 8, 8]`.
    ///     It exists only when compiling for x86-64.
    ///     Its siblings are keeping `cos12` row-major and letting the compiler gather,
    ///     or building the transpose per subband;
    ///     the array is fixed and pre-transposed so one aligned 8-lane load per frequency line feeds all
    ///     eight outputs at once.
    /// Why:
    ///     The short AVX kernel sums three 12-point transforms side by side,
    ///     and without this transpose each output would need its own scalar dot product.
    #[cfg(target_arch = "x86_64")]
    pub(super) cos12_t: [[f32; 8]; 6],
    /// What:
    ///     `win_short_t: [[f32; 8]; 2]` holds the two halves of the short window prepared for the x86-64 AVX kernel:
    ///     the first row is `[w0, w1, w2, -w3, -w4, -w5, 0, 0]`,
    ///     and the second is `[w6, w7, w8, w9, w10, w11, 0, 0]`.
    ///     Its siblings are reading `win_short` element by element or negating inside the kernel;
    ///     the fixed array stores the sign the mirrored half needs so the kernel multiplies by one loaded vector.
    /// Why:
    ///     The first three transform outputs mirror to outputs 3,
    ///     4 and 5 with a minus sign,
    ///     so encoding that minus in the window lets the AVX kernel reuse one multiply-subtract for both halves.
    #[cfg(target_arch = "x86_64")]
    pub(super) win_short_t: [[f32; 8]; 2],
}

/// What:
///     `kernels()` returns the process-wide `Kernels` bundle,
///     building every table on the first call and returning the same reference on every later call.
/// Why:
///     The tables depend only on pi and the fixed MP3 window formulas,
///     so one initialization per process serves every frame and every channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kernels(): Kernels {
///   return cached ??= buildKernels();
/// }
/// ```
pub(super) fn kernels() -> &'static Kernels {
    /// What:
    ///     `static T: OnceLock<Kernels> = OnceLock::new();` is a process-wide cell that starts empty.
    ///     Its siblings are a mutable global and a `LazyLock`;
    ///     `OnceLock` lets this function pass the initialization closure each call,
    ///     and `OnceLock::new()` is a `const` constructor so it can sit in a static without running code
    ///     before `main`.
    /// Why:
    ///     Every call to `kernels` must reach the same initialized tables without a data race.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const T = new OnceLock<Kernels>();
    /// ```
    static T: OnceLock<Kernels> = OnceLock::new();
    // What:
    //     `T.get_or_init(|| { ... })` takes a closure that returns a `Kernels` value.
    //     The first caller runs that closure,
    //     later callers skip it,
    //     and the function returns a `&'static Kernels` reference that lives for the whole process.
    //     The `&` in the return type means borrowed, not copied.
    // Why:
    //     The tables are read-only after construction,
    //     so borrowing one shared value avoids copying several kilobytes per granule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T.getOrInit(() => {
    //   // ...build and return Kernels...
    // });
    // ```
    return T.get_or_init(|| {
        // What:
        //     `let mut cos36 = [[0f32; 18]; 36];` allocates the 36-by-18 cosine table as a mutable local,
        //     filled with `0.0` initially.
        //     The type is fully fixed at compile time,
        //     unlike a `Vec`, and this local is moved into the stored `Kernels`.
        // Why:
        //     The loops below fill every entry in turn before the table is frozen inside `OnceLock`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cos36: number[][] = Array.from({ length: 36 }, () => Array(18).fill(0));
        // ```
        let mut cos36 = [[0f32; 18]; 36];
        // What:
        //     `for (n, row) in cos36.iter_mut().enumerate()` walks the 36 rows,
        //     giving each row its index `n` and a mutable reference to its 18 slots.
        //     `.iter_mut()` is the mutable iterator over array elements,
        //     and `.enumerate()` pairs each value with its zero-based index.
        // Why:
        //     Each row is output sample `n` of the long transform,
        //     and its 18 entries are the cosines for frequency lines `k = 0..17`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 0; n < 36; n++) {
        //   const row = cos36[n];
        // ```
        for (n, row) in cos36.iter_mut().enumerate() {
            // What:
            //     `for (k, c) in row.iter_mut().enumerate()` walks the 18 columns of one row,
            //     with `k` the frequency line index and `c` a mutable reference to the slot to fill.
            // Why:
            //     Writing through `*c` fills the table in place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   for (let k = 0; k < 18; k++) {
            //     row[k] = Math.cos((Math.PI / 72) * (2 * n + 19) * (2 * k + 1));
            //   }
            // ```
            for (k, c) in row.iter_mut().enumerate() {
                // What:
                //     `*c = (PI / 72.0 * (2 * n + 1 + 18) as f64 * (2 * k + 1) as f64).dcos() as f32;`
                //     computes the angle in `f64`,
                //     takes its deterministic cosine `.dcos()`,
                //     and narrows the result to `f32` before storing it through the mutable reference `*c`.
                //     `2 * n + 1 + 18` equals `2n + 19` from the IMDCT formula,
                //     written as the offset `1 + 18`.
                //     `as f64` widens the integer factors to double so the multiplication happens before
                //     narrowing,
                //     and `as f32` narrows the result once.
                // Gotcha:
                //     Rust's `as` cast on floats rounds to nearest an `f32` and is not the same as
                //     JavaScript's `Math.fround`,
                //     which also rounds to `f32` but in the middle of an expression;
                //     here the cast is only after the full `f64` cosine returns.
                // Why:
                //     This stores the one long-block cosine coefficient at `[n][k]`);
                //     it is the mathematical kernel `cos((pi/72)(2n+19)(2k+1))` of the inverse MDCT.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     row[k] = Math.fround(Math.cos((Math.PI / 72) * (2 * n + 19) * (2 * k + 1)));
                //   }
                // }
                // ```
                *c = (PI / 72.0 * (2 * n + 1 + 18) as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        // What:
        //     `let mut cos12 = [[0f32; 6]; 12];` allocates the short-block cosine table:
        //     12 output rows by 6 frequency columns.
        // Why:
        //     The same two nested loops fill the short table from its own formula before it is moved
        //     into `Kernels`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cos12: number[][] = Array.from({ length: 12 }, () => Array(6).fill(0));
        // ```
        let mut cos12 = [[0f32; 6]; 12];
        // What:
        //     `for (n, row) in cos12.iter_mut().enumerate()` walks the 12 short output rows.
        // Why:
        //     Row `n` of the short table is one of the 12 samples each short transform produces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 0; n < 12; n++) {
        //   const row = cos12[n];
        // ```
        for (n, row) in cos12.iter_mut().enumerate() {
            // What:
            //     `for (k, c) in row.iter_mut().enumerate()` walks the 6 frequency columns of row `n`.
            // Why:
            //     Each short frequency line `k = 0..5` contributes one cosine to each of the 12
            //     outputs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   for (let k = 0; k < 6; k++) {
            //     row[k] = Math.fround(Math.cos((Math.PI / 24) * (2 * n + 7) * (2 * k + 1)));
            //   }
            // }
            // ```
            for (k, c) in row.iter_mut().enumerate() {
                // What:
                //     The same formula as the long table with `PI / 24` and offset `1 + 6`,
                //     so the entry is `cos((PI / 24)(2n + 7)(2k + 1))`,
                //     computed in `f64` and stored as `f32`.
                // Why:
                //     This is the short-block IMDCT kernel coefficient at row `n`,
                //     column `k`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     row[k] = Math.fround(Math.cos((Math.PI / 24) * (2 * n + 7) * (2 * k + 1)));
                // ```
                *c = (PI / 24.0 * (2 * n + 1 + 6) as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        // What:
        //     `let sin = |x: f64| return x.dsin() as f32;` defines a local closure named `sin`:
        //     a function value that takes an `f64` angle and returns its deterministic sine narrowed to
        //     `f32`.
        //     The closure syntax `|x: f64|` is Rust's arrow function,
        //     and `return` inside a closure sends that value back to the closure caller,
        //     not out of `kernels`.
        // Why:
        //     Every window table below is a sine of a multiple of pi,
        //     and naming the one conversion once keeps the angle-to-sample rounding identical at every
        //     window row.
        //     The sibling of this closure would be a full `fn sin_at(angle: f64) -> f32`,
        //     which would add a named item for one local use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sin = (x: number): number => Math.fround(Math.sin(x));
        // ```
        let sin = |x: f64| return x.dsin() as f32;
        // What:
        //     `let mut win = [[0f32; 36]; 4];` allocates four 36-sample window rows,
        //     all zero at first:
        //     row 0 is Long,
        //     row 1 Start,
        //     row 2 unused,
        //     and row 3 Stop.
        //     The integer array shape is fixed and the zero row 2 stays untouched.
        // Why:
        //     The Long, Start and Stop windows are all 36 samples,
        //     and the per-block-type loop picks a row by its type number without any branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const win: number[][] = Array.from({ length: 4 }, () => Array(36).fill(0));
        // ```
        let mut win = [[0f32; 36]; 4];
        // What:
        //     `for (n, slot) in win[0].iter_mut().enumerate()` walks the 36 samples of the Long window
        //     row mutably.
        // Why:
        //     The Long window is one smooth sine rise on the first 18 samples and one cosine fall on
        //     the second 18,
        //     written here as `sin(pi/36 * (n + 0.5))` across all 36 samples because that formula is
        //     already symmetric about the middle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 0; n < 36; n++) {
        //   win[0][n] = sin((Math.PI / 36) * (n + 0.5));
        // }
        // ```
        for (n, slot) in win[0].iter_mut().enumerate() {
            // What:
            //     The mutable slot receives the Long window's sine at sample `n`.
            // Why:
            //     That is `sin(pi/36 * (n + 0.5))`,
            //     which is `0.0436` at `n = 0`,
            //     `1.0` between `n = 17` and `n = 18`,
            //     and `0.0436` at `n = 35`.
            // Gotcha:
            //     The rows are `f32` even though the angle was `f64`;
            //     the window value is later multiplied by `f32` transform output,
            //     so narrowing here keeps one rounding step.
            // Why:
            //     It defines the Long block's fade-in and fade-out.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   win[0][n] = sin((Math.PI / 36) * (n + 0.5));
            // ```
            *slot = sin(PI / 36.0 * (n as f64 + 0.5)); // Long
        }
        // What:
        //     `win[1].iter_mut().enumerate().take(18)` walks the first 18 samples of the Start window
        //     row.
        // Why:
        //     A Start block begins like a Long block,
        //     so its first 18 samples use the same long rising sine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 0; n < 18; n++) win[1][n] = sin((Math.PI / 36) * (n + 0.5));
        // ```
        for (n, slot) in win[1].iter_mut().enumerate().take(18) {
            // What:
            //     Each of the first 18 Start slots receives the long rising sine value.
            // Why:
            //     The next granule's Long window tail overlaps this rising half with matching gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   win[1][n] = sin((Math.PI / 36) * (n + 0.5));
            // ```
            *slot = sin(PI / 36.0 * (n as f64 + 0.5)); // Start
        }
        // What:
        //     `win[1].iter_mut().take(24).skip(18)` walks Start samples 18 through 23.
        // Why:
        //     The Start window holds full gain `1.0` for 6 samples before its short fall begins,
        //     so the overlap across the switch keeps constant power.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 18; n < 24; n++) win[1][n] = 1.0;
        // ```
        for slot in win[1].iter_mut().take(24).skip(18) {
            // What:
            //     Each Start sample in the flat middle receives `1.0`.
            // Why:
            //     Full unity gain keeps the window from dipping at the block-type change.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   win[1][n] = 1.0;
            // ```
            *slot = 1.0;
        }
        // What:
        //     `win[1].iter_mut().enumerate().take(30).skip(24)` walks Start samples 24 through 29.
        // Why:
        //     The last 6 nonzero Start samples use the short-window falling sine of length 12,
        //     starting at position 6 of that short window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 24; n < 30; n++) win[1][n] = sin((Math.PI / 12) * ((n - 18) + 0.5));
        // ```
        for (n, slot) in win[1].iter_mut().enumerate().take(30).skip(24) {
            // What:
            //     Each of these six Start slots receives the short falling sine at `((n - 18) + 0.5)`.
            // Why:
            //     It fades from about `0.9914` at `n = 24` down to about `0.1305` at `n = 29`,
            //     the falling half of a short window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   win[1][n] = sin((Math.PI / 12) * ((n - 18) + 0.5));
            // ```
            *slot = sin(PI / 12.0 * ((n - 18) as f64 + 0.5));
        }
        // What:
        //     `win[3].iter_mut().enumerate().take(12).skip(6)` walks Stop samples 6 through 11.
        // Why:
        //     A Stop block begins with six zero samples and then the short-window rising half at
        //     positions 0 through 5 of the short curve.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 6; n < 12; n++) win[3][n] = sin((Math.PI / 12) * ((n - 6) + 0.5));
        // ```
        for (n, slot) in win[3].iter_mut().enumerate().take(12).skip(6) {
            // What:
            //     Each Stop slot in this range receives `sin(pi/12 * ((n - 6) + 0.5))`.
            // Why:
            //     It rises from about `0.1305` at `n = 6` to about `0.9914` at `n = 11`,
            //     matching the short window's rising half.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   win[3][n] = sin((Math.PI / 12) * ((n - 6) + 0.5));
            // ```
            *slot = sin(PI / 12.0 * ((n - 6) as f64 + 0.5)); // Stop
        }
        // What:
        //     `win[3].iter_mut().take(18).skip(12)` walks Stop samples 12 through 17.
        // Why:
        //     The flat unity part of the Stop window fills these 6 samples between the short rise
        //     and the long fall.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 12; n < 18; n++) win[3][n] = 1.0;
        // ```
        for slot in win[3].iter_mut().take(18).skip(12) {
            // What:
            //     Each flat Stop slot receives `1.0`.
            // Why:
            //     Unity gain keeps the switch from short back to long at full power.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   win[3][n] = 1.0;
            // ```
            *slot = 1.0;
        }
        // What:
        //     `win[3].iter_mut().enumerate().skip(18)` walks Stop samples 18 through 35.
        // Why:
        //     A Stop block ends like a Long block,
        //     so its second half is the long falling half from the middle to the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 18; n < 36; n++) win[3][n] = sin((Math.PI / 36) * (n + 0.5));
        // ```
        for (n, slot) in win[3].iter_mut().enumerate().skip(18) {
            // What:
            //     Each of the second-half Stop slots receives the long window's sine at `n`.
            // Why:
            //     It falls from about `0.9969` at `n = 18` to about `0.0436` at `n = 35`,
            //     joining the next Long window's rising half.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   win[3][n] = sin((Math.PI / 36) * (n + 0.5));
            // ```
            *slot = sin(PI / 36.0 * (n as f64 + 0.5));
        }
        // What:
        //     `let mut win_short = [0f32; 12];` allocates the 12-sample short window row.
        // Why:
        //     Short blocks use three 12-point transforms whose outputs all multiply this one curve,
        //     kept apart from the 36-sample rows because it is half their length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const winShort = new Array(12).fill(0);
        // ```
        let mut win_short = [0f32; 12];
        // What:
        //     `for (n, w) in win_short.iter_mut().enumerate()` walks the 12 samples of the short
        //     window.
        // Why:
        //     Each sample `n` of the short window is `sin(pi/12 * (n + 0.5))`,
        //     rising from `0.1305` at `n = 0` to `0.9914` at `n = 5`,
        //     then falling back to `0.1305` at `n = 11`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 0; n < 12; n++) {
        //   winShort[n] = sin((Math.PI / 12) * (n + 0.5));
        // }
        // ```
        for (n, w) in win_short.iter_mut().enumerate() {
            // What:
            //     The slot `w` receives the short window's sine at sample `n`.
            // Why:
            //     It defines the short block's fade-in and fade-out,
            //     and the same curve serves all three short windows of a short block.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   winShort[n] = sin((Math.PI / 12) * (n + 0.5));
            // ```
            *w = sin(PI / 12.0 * (n as f64 + 0.5));
        }
        // What:
        //     The next block is compiled only for x86-64:
        //     `std::array::from_fn(|k| ...)` builds a 6-row array by calling its closure with each
        //     index `k = 0..5`,
        //     and inside it `.map` builds each row of 8 floats by applying the closure to the
        //     constant output-index list `[0, 1, 2, 2, 6, 7, 8, 8]`.
        //     The array is transposed so row `k` holds the eight outputs the short AVX kernel reads at
        //     frequency line `k`.
        // Why:
        //     The x86-64 short kernel needs one aligned 8-lane load per frequency line,
        //     so this precomputed transpose removes both the gather and the permutation from the hot
        //     loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cos12T = [0, 1, 2, 3, 4, 5].map(k => [0, 1, 2, 2, 6, 7, 8, 8].map(n => cos12[n][k]));
        // ```
        #[cfg(target_arch = "x86_64")]
        let cos12_t = std::array::from_fn(|k| {
            // What:
            //     `return [0, 1, 2, 2, 6, 7, 8, 8].map(|n: usize| return cos12[n][k]);`
            //     builds one eight-lane row by looking up each output index in the row-major `cos12`
            //     table at column `k`.
            //     The inner closure has an explicit `return` so the mapped value is clear.
            // Why:
            //     The output indices `0, 1, 2, 2` fill the first four lanes and `6, 7, 8, 8` fill the
            //     second four,
            //     matching the two halves the short kernel processes in parallel.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [0, 1, 2, 2, 6, 7, 8, 8].map(n => cos12[n][k]);
            // ```
            return [0, 1, 2, 2, 6, 7, 8, 8].map(|n: usize| return cos12[n][k]);
        });
        // What:
        //     The next block is compiled only for x86-64:
        //     `let w = &win_short;` borrows the 12-sample short window read-only.
        // Why:
        //     The row literal below reads each short window value once and does not move the array,
        //     so a borrow keeps `win_short` available to move into `Kernels` afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w = winShort;
        // ```
        #[cfg(target_arch = "x86_64")]
        let w = &win_short;
        // What:
        //     `let win_short_t = [ ... ];` builds the two 8-float rows the short AVX kernel loads:
        //     the first row stores window values `0..2` and the negatives of `3..5`,
        //     while the second stores `6..11`,
        //     with trailing zero lanes padding both rows to 8.
        //     The `w[..]` copies read the short window's `f32` values,
        //     and `-w[3]` negates the value through `f32` negation.
        // Why:
        //     The mirror symmetry of the short transform gives outputs `3, 4, 5` the negative of
        //     outputs `2, 1, 0`;
        //     storing those signs in the window lets one multiply produce both halves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const winShortT = [
        //   [w[0], w[1], w[2], -w[3], -w[4], -w[5], 0, 0],
        //   [w[6], w[7], w[8], w[9], w[10], w[11], 0, 0],
        // ];
        // ```
        #[cfg(target_arch = "x86_64")]
        let win_short_t = [
            [w[0], w[1], w[2], -w[3], -w[4], -w[5], 0.0, 0.0],
            [w[6], w[7], w[8], w[9], w[10], w[11], 0.0, 0.0],
        ];
        // What:
        //     `return Kernels { ... };` builds the completed struct value,
        //     moving each table into its named field and using the `#[cfg]` attribute on the two
        //     x86-64-only fields so they appear only on that architecture.
        //     There is no trailing semicolon after the closing brace? No: the `return` statement ends
        //     with `;`,
        //     and the closure returns `Kernels` to `get_or_init`.
        // Why:
        //     Hand the finished tables to the `OnceLock`, which stores them for every later caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   cos36, cos12, win, win_short: winShort,
        //   cos12_t: cos12T, win_short_t: winShortT,
        // };
        // ```
        return Kernels {
            cos36,
            cos12,
            win,
            win_short,
            #[cfg(target_arch = "x86_64")]
            cos12_t,
            #[cfg(target_arch = "x86_64")]
            win_short_t,
        };
    });
}

/// What:
///     `IMDCT_N` lists the 18 output sample indices of a long block that the fast transform computes directly:
///     `0..=8` in the first half and `18..=26` in the second half.
///     The siblings of this `[usize; 18]` are a `Vec<usize>` and a `[u8; 18]`;
///     `usize` is the index type the slices and loops use without casting,
///     and the fixed array avoids heap allocation for a compile-time constant of 18 entries.
/// Why:
///     The long IMDCT has two exact mirror symmetries:
///     `cos36[17 - n][k] == -cos36[n][k]` for `n = 0..=8`,
///     and `cos36[53 - n][k] == cos36[n][k]` for `n = 18..=26`.
///     So output `0..=8` mirrors to `17..=9` with a minus,
///     and output `18..=26` mirrors to `35..=27` with the same sign.
///     Inside that list,
///     the first nine outputs are the first half of the 36-sample block and the
///     second nine are the first half of the second 18 samples;
///     computing only these 18 dot products instead of all 36 is the **D3** half-work form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMDCT_N = [0, 1, 2, 3, 4, 5, 6, 7, 8, 18, 19, 20, 21, 22, 23, 24, 25, 26];
/// ```
pub(super) const IMDCT_N: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 18, 19, 20, 21, 22, 23, 24, 25, 26,
];

/// What:
///     `cos36_t()` returns the long cosine table transposed and compacted to `[[f32; 24]; 18]`:
///     row `k` is frequency line `k`,
///     columns `j = 0..17` are the output indices in [`IMDCT_N`] order,
///     and columns `18..23` are zero padding to fill three 8-wide SIMD lanes.
///     Its sibling functions are `kernels()` and `cos36_t_avx()`;
///     the transposed table has the opposite axis order from `Kernels::cos36` because the scalar loop
///     sums over `k` while the vector loop wants one output per lane.
/// Why:
///     The dot product for each output `j` is a sum over `k = 0..17`.
///     Writing the natural loop as `for j` outside and `for k` inside makes each output a serial
///     dependency chain and stops the compiler from filling vector lanes.
///     Transposing lets the loop run `for k` outside and accumulate all 18 outputs side by side,
///     each in its own vector lane,
///     without changing the order of the 18 additions for any single output.
///     That is why the SIMD result stays bit-identical to the scalar result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cos36T(): Float32Array {
///   return cached ??= transpose(cos36, IMDCT_N);
/// }
/// ```
pub(super) fn cos36_t() -> &'static [[f32; 24]; 18] {
    /// What:
    ///     `static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();` is the one-time cell holding the transposed table,
    ///     and `OnceLock::new()` creates it empty without allocating.
    /// Why:
    ///     The transpose loops run once and every long subband reads the same borrowed table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const T = new OnceLock<number[][]>();
    /// ```
    static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();
    // What:
    //     `T.get_or_init(|| { ... })` returns the cached `&'static [[f32; 24]; 18]` and builds it on
    //     the first call.
    // Why:
    //     This is the lazy initialization that keeps the static table immutable after first use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T.getOrInit(() => {
    //   const c = kernels().cos36;
    //   const t = Array.from({ length: 18 }, () => Array(24).fill(0));
    //   for (let j = 0; j < 18; j++) for (let k = 0; k < 18; k++) t[k][j] = c[IMDCT_N[j]][k];
    //   return t;
    // });
    // ```
    return T.get_or_init(|| {
        // What:
        //     `let c = &kernels().cos36;` borrows the 36-by-18 long table read-only from the shared
        //     `Kernels`.
        // Why:
        //     The transpose only reads entries; borrowing avoids copying the table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const c = kernels().cos36;
        // ```
        let c = &kernels().cos36;
        // What:
        //     `let mut t = [[0f32; 24]; 18];` allocates the 18-row,
        //     24-column transposed table,
        //     zero-filled so the six padding columns already hold zero.
        // Why:
        //     Only columns `0..=17` will be assigned,
        //     and the untouched columns `18..=23` give the vector loads harmless zero lanes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = Array.from({ length: 18 }, () => Array(24).fill(0));
        // ```
        let mut t = [[0f32; 24]; 18];
        // What:
        //     `for (j, &n) in IMDCT_N.iter().enumerate()` walks each chosen output index,
        //     with `j` its column in the transposed table and `n` the original row in `cos36`.
        //     `&n` copies the `usize` out of the borrowed iterator item.
        // Why:
        //     Column `j` of `t` must equal row `n` of `c`,
        //     so the loop keeps the mapping from the compact output order to the original rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let j = 0; j < 18; j++) {
        //   const n = IMDCT_N[j];
        // ```
        for (j, &n) in IMDCT_N.iter().enumerate() {
            // What:
            //     `for k in 0..18` walks the 18 frequency line columns for this output.
            // Why:
            //     Each row `k` of the transposed table receives the cosines of one frequency line
            //     across all output lanes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   for (let k = 0; k < 18; k++) t[k][j] = c[n][k];
            // }
            // ```
            for k in 0..18 {
                // What:
                //     `t[k][j] = c[n][k];` copies one `f32` cosine straight across with no arithmetic.
                // Why:
                //     The transpose is a pure memory rearrangement,
                //     so its values and signs stay exactly those the scalar formula produced.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     t[k][j] = c[n][k];
                // ```
                t[k][j] = c[n][k];
            }
        }
        // What:
        //     `return t;` hands the filled array back as the closure's tail value,
        //     and `get_or_init` stores it in the static.
        // Why:
        //     The first caller receives `&t` from the `OnceLock`;
        //     the value is moved into the cell, not copied on every call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return t;
        // ```
        return t;
    });
}

/// What:
///     `IMDCT_N_AVX` lists the 18 long-block output indices in the lane order the whole-subband SIMD kernels use:
///     vector A holds outputs `0..=7`,
///     vector B holds outputs `18..=25`,
///     and vector C holds outputs `8` and `26` in its first two lanes,
///     with the rest padding.
///     Its siblings are [`IMDCT_N`],
///     which groups outputs by their two halves,
///     and a scalar output order;
///     this order keeps outputs that mirror together on the same lane position so the mirror can be a
///     register reversal.
/// Why:
///     The mirrored output pairs are `n` and `17 - n` in the first half,
///     and `n` and `53 - n` in the second half.
///     Laying lanes in ascending `0..7` and `18..25` order makes reversing the register produce the
///     mirrored lane's partner in the same multiply step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMDCT_N_AVX = [0, 1, 2, 3, 4, 5, 6, 7, 18, 19, 20, 21, 22, 23, 24, 25, 8, 26];
/// ```
pub(super) const IMDCT_N_AVX: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 18, 19, 20, 21, 22, 23, 24, 25, 8, 26,
];

/// What:
///     `cos36_t_avx()` returns the long cosine table transposed into [`IMDCT_N_AVX`] lane order,
///     padded to 24 columns.
///     Row `k` is frequency line `k`;
///     columns `0..=7` are outputs `0..=7`,
///     columns `8..=15` are outputs `18..=25`,
///     columns `16` and `17` are outputs `8` and `26`,
///     and columns `18..=23` are zero padding.
///     Its siblings are `cos36_t`,
///     which uses the grouped output order for the scalar and older dot-product kernels,
///     and `kernels().cos36`;
///     this one exists so the whole-subband SIMD kernels load one lane order directly.
/// Why:
///     The long-subband SIMD kernels do the windowing and mirror in registers after the dot products,
///     and they expect the lane order that lets a register reverse pair `n` with `17 - n` or `53 - n`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cos36TAvx(): Float32Array {
///   return cached ??= transpose(cos36, IMDCT_N_AVX);
/// }
/// ```
pub(super) fn cos36_t_avx() -> &'static [[f32; 24]; 18] {
    /// What:
    ///     `static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();` is the one-time cell for this
    ///     lane-ordered transpose.
    /// Why:
    ///     The whole-subband kernels call this on every subband,
    ///     so caching the 18-by-24 table avoids rebuilding it per granule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const T = new OnceLock<number[][]>();
    /// ```
    static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();
    // What:
    //     `T.get_or_init(|| { ... })` runs the transpose once and returns the shared reference.
    // Why:
    //     Every SIMD long subband borrows the same table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T.getOrInit(() => {
    //   const c = kernels().cos36;
    //   const t = Array.from({ length: 18 }, () => Array(24).fill(0));
    //   for (let j = 0; j < 18; j++) for (let k = 0; k < 18; k++) t[k][j] = c[IMDCT_N_AVX[j]][k];
    //   return t;
    // });
    // ```
    return T.get_or_init(|| {
        // What:
        //     `let c = &kernels().cos36;` borrows the shared long cosine table.
        // Why:
        //     The transposition copies values from it without owning or changing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const c = kernels().cos36;
        // ```
        let c = &kernels().cos36;
        // What:
        //     `let mut t = [[0f32; 24]; 18];` allocates the 18-by-24 zero-filled output table.
        // Why:
        //     The padding columns stay zero while the first 18 columns receive the transposed values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = Array.from({ length: 18 }, () => Array(24).fill(0));
        // ```
        let mut t = [[0f32; 24]; 18];
        // What:
        //     `for (j, &n) in IMDCT_N_AVX.iter().enumerate()` walks the lane order,
        //     pairing transposed column `j` with source row `n`.
        // Why:
        //     The kernel expects lane `j` to hold output `IMDCT_N_AVX[j]`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let j = 0; j < 18; j++) {
        //   const n = IMDCT_N_AVX[j];
        // ```
        for (j, &n) in IMDCT_N_AVX.iter().enumerate() {
            // What:
            //     `for k in 0..18` walks the 18 frequency lines for this output column.
            // Why:
            //     Row `k` of the transposed table is one frequency line's 18-lane cosine vector.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   for (let k = 0; k < 18; k++) t[k][j] = c[n][k];
            // }
            // ```
            for k in 0..18 {
                // What:
                //     `t[k][j] = c[n][k];` copies the cosine for frequency line `k` and output `n`
                //     into lane `j` of row `k`.
                // Why:
                //     It is a pure copy with no arithmetic,
                //     so the lane-ordered table carries the same rounded bits as `cos36`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     t[k][j] = c[n][k];
                // ```
                t[k][j] = c[n][k];
            }
        }
        // What:
        //     `return t;` returns the filled table to `get_or_init` as the closure's value.
        // Why:
        //     The static owns the table afterwards and every kernel borrows it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return t;
        // ```
        return t;
    });
}
