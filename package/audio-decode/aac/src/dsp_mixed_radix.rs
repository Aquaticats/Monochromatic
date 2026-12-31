//! What:
//!     The DCT-IV engine for lengths that are not powers of two:
//!     the 960/480/120-sample AAC frames and their halves,
//!     whose prime factors are only 2,
//!     3 and 5.
//!     It runs the same factorisation as the power-of-two path of `dsp_pow2_dct4`:
//!     a pre-rotation of packed pairs,
//!     one complex FFT of `L/2` points,
//!     and a post-rotation that unpacks the result.
//!     The FFT here is recursive and mixed-radix:
//!     it splits a length by 4,
//!     2,
//!     3 or 5 until one point remains.
//!     This file also holds `imdct_half`,
//!     which dispatches power-of-two lengths to `Pow2Dct4` and the rest here,
//!     and `mdct_any`,
//!     the forward MDCT for any 2/3/5-factor length.
//! Why:
//!     A 960-sample frame has no power-of-two FFT (`960 = 2^6 * 3 * 5`).
//!     The direct DCT-IV costs `L^2` multiply-adds;
//!     this plan costs one mixed-radix FFT of half the size
//!     plus the two rotations,
//!     with the twiddles and angles computed once per cached length.
//!     The codec's lengths 60,
//!     120,
//!     240,
//!     480,
//!     960 and 1920 stay cached for the life of the process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function imdctHalf(spec: Float32Array, out: Float32Array, gain: number): void {
//!   /* pow2 plan or mixed plan */
//! }
//! export function mdctAny(x: Float32Array): Float32Array {
//!   /* fold, mixed DCT-IV, cast to f32 */
//! }
//! ```

/// What:
///     `PI` is the circle constant `3.14159...`,
///     half a full turn in radians.
///     Its siblings are `TAU` (`2*PI`) and `FRAC_PI_2` (`PI/2`).
/// Why:
///     The twiddle table and the pre- and post-rotation angle tables are all built from `PI`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Math.PI.
/// ```
use std::f64::consts::PI;
/// What:
///     `OnceLock<T>` is a cell holding one value,
///     built on the first call and read afterwards.
///     Its siblings `Mutex<T>` and `RwLock<T>` add locking for values that change.
/// Why:
///     The six mixed-radix plans the codec uses are built at most once per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level \`let cache: T | undefined\`.
/// ```
use std::sync::OnceLock;

/// What:
///     `mdct_fold` reads folded time-domain sample `mm` of a block `x` of `N = 2L` samples.
///     It is the shared TDAC fold of the fast and general MDCTs:
///     negated sums in the first half,
///     first-half minus mirror in the second.
/// Why:
///     `mdct_any` below folds its input with the same definition `mdct_fast` uses in `dsp_mdct_fft`,
///     and the definition lives there so both transforms explain it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mdctFold } from './dsp_mdct_fft.ts';
/// ```
use super::mdct_fft::mdct_fold;

/// What:
///     `MixedFft` is a complex DFT plan for any size whose prime factors are 2,
///     3 and 5.
///     It stores the size `n` and the full twiddle table `w`,
///     where `w[t]` is `e^{-2*pi*i*t/n}` for `t` in `0..n`.
///     `Vec<(f64, f64)>` is a borrowed or owned list of complex numbers stored as `(real, imaginary)` tuples;
///     its siblings are two parallel `Vec<f64>` tables.
/// Why:
///     The recursion combines its subtransforms with twiddle factors `w[x]` for any `x`;
///     one flat table of `n` complex numbers replaces a `cos` and `sin` call per butterfly.
///     A tuple holds the two components together,
///     so one index reads both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MixedFft = { n: number; w: [number, number][] };
/// ```
struct MixedFft {
    /// What:
    ///     `n` is the transform size in complex points,
    ///     a `usize` because it bounds every loop.
    /// Why:
    ///     The twiddle lookups use `% self.n` and `self.n / n` to index the full table,
    ///     so the size is kept.
    n: usize,
    /// What:
    ///     `w` holds `e^{-2*pi*i*t/n}` for `t` in `0..n`,
    ///     one `(cos, sin)` pair per entry.
    /// Why:
    ///     Every recursion level and every radix combines its subtransforms with one of these roots.
    w: Vec<(f64, f64)>,
}

/// What:
///     `impl MixedFft` holds the constructor,
///     the radix choice,
///     the recursive transform
///     and the entry point that allocates the output.
///     An `impl` block is where Rust writes a type's methods.
/// Why:
///     All four methods work on the same plan and share its `n` and `w`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MixedFft { constructor(n: number) { /* build w */ } forward(x: Complex[]): Complex[] { /* ... */ } }
/// ```
impl MixedFft {
    /// What:
    ///     `MixedFft::new(n)` builds the plan for an `n`-point complex transform.
    /// Why:
    ///     The plan owns its twiddle table,
    ///     so every later `forward` call does no trigonometry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newMixedFft(n: number): MixedFft { return { n, w: twiddles(n) }; }
    /// ```
    fn new(n: usize) -> Self {
        // What:
        //     `let mut w: Vec<(f64, f64)> = Vec::with_capacity(n);` reserves `n` complex slots for
        //     the twiddle table; the `for t in 0..n` loop computes the angle
        //     `a = -2.0 * PI * t as f64 / n as f64` (negative for the forward transform's `e^{-i*angle}`)
        //     and pushes `(a.cos(), a.sin())`.
        // Why:
        //     One entry per `t` in index order, computed once for the plan's whole life;
        //     a loop keeps the closure-free form with the same speed as an iterator chain.
        //     `as f64` widens the integer counts before the division; the whole table is in `f64`
        //     because the mixed-radix FFT feeds the `f64` DCT-IV values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w: [number, number][] = [];
        // for (let t = 0; t < n; ++t) { const a = -2 * Math.PI * t / n; w.push([Math.cos(a), Math.sin(a)]); }
        // ```
        let mut w: Vec<(f64, f64)> = Vec::with_capacity(n);
        for t in 0..n {
            // `a` is the angle of entry `t` in radians.
            let a = -2.0 * PI * t as f64 / n as f64;
            // Append the complex root as a `(cos, sin)` tuple.
            w.push((a.cos(), a.sin()));
        }
        // What:     `return Self { n, w };` builds the plan value from the size and the table.
        // Why:      The caller keeps this owned plan for the whole transform.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { n, w };
        // ```
        return Self {
            n,
            w,
        };
    }

    /// What:
    ///     `MixedFft::radix(n)` chooses the next factor to split an `n`-point transform by:
    ///     4 when divisible by four,
    ///     else 2,
    ///     3 or 5,
    ///     else `n` itself for a prime remainder.
    /// Why:
    ///     A factor of four halves the recursion depth compared with factor two,
    ///     and the small factors 2,
    ///     3 and 5 cover every codec frame length;
    ///     a prime remainder runs one direct DFT of that small size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function radix(n: number): number {
    ///   if (n % 4 === 0) return 4; if (n % 2 === 0) return 2;
    ///   if (n % 3 === 0) return 3; if (n % 5 === 0) return 5;
    ///   return n;
    /// }
    /// ```
    fn radix(n: usize) -> usize {
        // What: `if n % 4 == 0` tests divisibility by four, the widest small radix first.
        // Why: Splitting by four removes two factors of two in one recursion level.
        if n % 4 == 0 {
            return 4;
        } else if n % 2 == 0 {
            // Divisible by two but not four: one factor of two.
            return 2;
        } else if n % 3 == 0 {
            // A factor of three has its own small butterfly in `rec`.
            return 3;
        } else if n % 5 == 0 {
            // A factor of five has its own small butterfly too.
            return 5;
        } else {
            // In TS: `return n;`. A prime remainder runs a direct DFT of `n` points.
            return n;
        }
    }

    /// What:
    ///     `MixedFft::rec` computes the `n`-point DFT of the strided input `x[off + j * stride]`
    ///     by decimation in time,
    ///     writing its result into `out`.
    ///     Output `k` is `sum_j x[off + j*stride] * e^{-2*pi*i*j*k/n}`.
    ///     `&self` borrows the plan read-only;
    ///     `x` is a borrowed slice of complex pairs;
    ///     `out` is a mutable borrowed slice with room for `n` outputs;
    ///     `off`,
    ///     `stride` and `n` are `usize` indices.
    /// Why:
    ///     Splitting `n` by the radix `r` turns one transform into `r` smaller transforms
    ///     plus a small `r`-point combination,
    ///     giving `O(n log n)` instead of `n^2`.
    ///     Reading with a stride lets the recursion work on the caller's input without copying a sub-array per branch.
    /// Gotcha:
    ///     The function recurses to the depth of the number of prime factors of `n`,
    ///     about ten at most for the codec's lengths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rec(x: Complex[], off: number, stride: number, n: number, out: Complex[]): void {
    ///   if (n === 1) { out[0] = x[off]; return; }
    ///   const r = radix(n), m = n / r;
    ///   for (let j1 = 0; j1 < r; ++j1) rec(x, off + j1 * stride, stride * r, m, out.subarray(j1 * m, (j1 + 1) * m));
    ///   // combine with twiddles w[...]
    /// }
    /// ```
    fn rec(
        &self,
        x: &[(f64, f64)],
        off: usize,
        stride: usize,
        n: usize,
        out: &mut [(f64, f64)],
    ) {
        // What:
        //     `if n == 1 { out[0] = x[off]; return; }` is the base case: a one-point DFT copies one pair.
        //     The `x[off]` reads the pair by value because `(f64, f64)` is a value type.
        // Why:
        //     Every recursion branch ends at a single input sample, which needs no arithmetic.
        if n == 1 {
            // In TS you'd write (pseudocode): `out[0] = x[off];`
            out[0] = x[off];
            return;
        }
        // What:
        //     `let r = Self::radix(n);` is this level's radix and `let m = n / r;` is the size of
        //     each of the `r` subtransforms.
        // Why:
        //     Decimation in time splits the inputs by index modulo `r`, leaving `r` transforms of `m` points.
        let r = Self::radix(n);
        let m = n / r;
        // What:
        //     `for j1 in 0..r` visits each subtransform.
        // Why:
        //     Subtransform `j1` reads input indices `j1, j1 + r, j1 + 2r, ...`,
        //     which is `off + j1 * stride` with step `stride * r`.
        for j1 in 0..r {
            // What:
            //     `self.rec(x, off + j1 * stride, stride * r, m, &mut out[j1 * m..(j1 + 1) * m])`
            //     recurses into the subtransform and writes its `m` outputs into the slice
            //     `out[j1*m .. (j1+1)*m]`; `&mut` lends that sub-slice for writing.
            // Why:
            //     Each subtransform owns one consecutive block of the output slice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rec(x, off + j1 * stride, stride * r, m, out.at(j1 * m));
            // ```
            self.rec(
                x,
                off + j1 * stride,
                stride * r,
                m,
                &mut out[j1 * m..(j1 + 1) * m],
            );
        }
        // What:
        //     `let step = self.n / n;` is the stride into the full `self.n` twiddle table for a
        //     stage of length `n`: `W_n^x = W_N^(x * step)`.
        // Why:
        //     The table holds roots of the plan's full size `N`; a subtransform of size `n` takes every `N/n`-th entry.
        let step = self.n / n; // W_n^x = W_N^(x·step)
        // What:
        //     `let mut t = [(0f64, 0f64); 5];` is a stack array of five complex slots,
        //     enough for the small radices 2, 3, 4 and 5;
        //     `let mut tmp = vec![(0f64, 0f64); if r > 5 { r } else { 0 }];` allocates a heap buffer
        //     only for a prime remainder larger than five, and stays an empty `Vec` (no allocation) otherwise.
        // Why:
        //     The combination loop needs one buffer of `r` twiddled branch values;
        //     the stack array avoids allocation on the common small radices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t: Complex[] = new Array(5); const tmp: Complex[] = r > 5 ? new Array(r) : [];
        // ```
        let mut t = [(0f64, 0f64); 5];
        let mut tmp = vec![(0f64, 0f64); if r > 5 { r } else { 0 }];
        // What:
        //     `for k1 in 0..m` walks each output index modulo `m`.
        // Why:
        //     Output `k1 + m * k2` combines the `r` subtransform outputs at `k1` with a small `r`-point DFT.
        for k1 in 0..m {
            // What:
            //     `let buf: &mut [(f64, f64)] = if r <= 5 { &mut t[..r] } else { &mut tmp[..] };`
            //     borrows the first `r` stack slots when the radix is at most five, else the heap buffer.
            //     Both arms have the type `&mut [(f64, f64)]` so the loops below can write either.
            // Why:
            //     One mutable slice holds the `r` twiddled branch values the small DFT reads back.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const buf = r <= 5 ? t.slice(0, r) : tmp;
            // ```
            let buf: &mut [(f64, f64)] = if r <= 5 { &mut t[..r] } else { &mut tmp[..] };
            // What:
            //     `for (j1, b) in buf.iter_mut().enumerate()` walks the buffer's slots with their indices;
            //     `b` is a mutable reference to one complex slot.
            // Why:
            //     Slot `j1` receives subtransform `j1`'s output at `k1`, multiplied by its twiddle.
            for (j1, b) in buf.iter_mut().enumerate() {
                // What:
                //     `(wr, wi) = self.w[(j1 * k1 * step) % self.n]` reads one twiddle root by value from the
                //     shared table; `% self.n` wraps the index.
                //     `(vr, vi) = out[j1 * m + k1]` reads subtransform `j1`'s output.
                // Why:
                //     Decimation in time multiplies branch `j1`'s output by `W_n^(j1 * k1)`.
                let (wr, wi) = self.w[(j1 * k1 * step) % self.n];
                let (vr, vi) = out[j1 * m + k1];
                // What:
                //     `*b = (vr * wr - vi * wi, vr * wi + vi * wr)` writes the complex product
                //     into slot `b` through the mutable reference.
                // Why:
                //     Complex multiply `(vr + i*vi) * (wr + i*wi)` gives the twiddled branch value.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // buf[j1] = [vr * wr - vi * wi, vr * wi + vi * wr];
                // ```
                *b = (vr * wr - vi * wi, vr * wi + vi * wr);
            }
            // What:
            //     `for k2 in 0..r` computes the `r` outputs whose small-DFT index is `k2`.
            // Why:
            //     Output `k1 + m * k2` is the `r`-point DFT of the twiddled branches at index `k2`.
            for k2 in 0..r {
                // What:
                //     `(mut sr, mut si) = (0f64, 0f64)` starts the real and imaginary running sums.
                // Why:
                //     The small complex DFT accumulates the `r` branches separately in real and imaginary parts.
                let (mut sr, mut si) = (0f64, 0f64);
                // What:
                //     `for (j1, &(br, bi)) in buf.iter().enumerate()` walks the twiddled branches by index;
                //     the `&(br, bi)` pattern copies each pair out of the shared borrow.
                // Why:
                //     The small `r`-point DFT multiplies every branch by `W_r^(j1 * k2)`.
                for (j1, &(br, bi)) in buf.iter().enumerate() {
                    // `(wr, wi)` is the root `e^{-2*pi*i*j1*k2/r}`, read from the full table at
                    // index `(j1 * k2 % r) * (N / r)`.
                    let (wr, wi) = self.w[((j1 * k2) % r) * (self.n / r)];
                    // `sr += ...; si += ...;` add this branch's rotated product into the two sums.
                    sr += br * wr - bi * wi;
                    si += br * wi + bi * wr;
                }
                // What:     `out[k1 + m * k2] = (sr, si);` stores the finished complex output.
                // Why:      Decimation in time puts output `k2` of the small DFT at `k1 + m * k2`.
                out[k1 + m * k2] = (sr, si);
            }
        }
    }

    /// What:
    ///     `MixedFft::forward` runs the plan on a borrowed slice `x` of `n` complex pairs
    ///     and returns a new owned `Vec<(f64, f64)>` of `n` frequency pairs.
    /// Why:
    ///     The DCT-IV core needs a fresh output buffer to unpack into;
    ///     allocating it here keeps `rec` free of output-length checks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function forward(x: Complex[]): Complex[] { const out = new Array(n); rec(x, 0, 1, n, out); return out; }
    /// ```
    fn forward(
        &self,
        x: &[(f64, f64)],
    ) -> Vec<(f64, f64)> {
        // What:
        //     `let mut out = vec![(0f64, 0f64); self.n];` allocates `n` zero complex slots.
        // Why:
        //     `rec` writes every slot of the output; the zero fill only supplies a valid value first.
        let mut out = vec![(0f64, 0f64); self.n];
        // What:
        //     `self.rec(x, 0, 1, self.n, &mut out);` starts the recursion at offset zero with stride
        //     one over the full size; `&mut out` lends the output slice for writing.
        // Why:
        //     A full forward transform reads `x` in index order and writes all `n` outputs.
        self.rec(x, 0, 1, self.n, &mut out);
        // What:     `return out;` hands the frequency pairs back to the caller.
        // Why:      The caller unpacks them into the DCT-IV output.
        return out;
    }
}

/// What:
///     `Dct4Plan` holds one mixed-radix DCT-IV plan of length `L`:
///     the pre-rotation pair table `pre`,
///     the post-rotation pair table `post`,
///     and the `L/2`-point complex FFT `fft` between them.
/// Why:
///     Every frame of a given length uses the same angles and FFT plan,
///     so one plan serves the whole stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Dct4Plan = { l: number; pre: Complex[]; post: Complex[]; fft: MixedFft };
/// ```
pub(super) struct Dct4Plan {
    /// What:
    ///     `l` is the DCT-IV length in coefficients,
    ///     a `usize` because it sizes the loops.
    /// Why:
    ///     The rotation loops,
    ///     the mirror index `l - 1 - 2p` and the caller's scaling all need `L`.
    l: usize,
    /// What:
    ///     `pre` holds `e^{i*theta_p}` for `p` in `0..L/2`,
    ///     with `theta_p = pi*(4p+1)/(4L)`.
    /// Why:
    ///     The pre-rotation multiplies each packed coefficient pair by the conjugate of this root.
    pre: Vec<(f64, f64)>,
    /// What:
    ///     `post` holds `e^{i*phi_p}` for `p` in `0..L/2`,
    ///     with `phi_p = pi*p/L`.
    /// Why:
    ///     The post-rotation multiplies each FFT output pair by this root before unpacking the two outputs.
    post: Vec<(f64, f64)>,
    /// What:
    ///     `fft` is the `L/2`-point mixed-radix complex FFT between the rotations.
    /// Why:
    ///     It maps the `L/2` packed pairs to the `L/2` frequency pairs the post-rotation unpacks.
    fft: MixedFft,
}

/// What:
///     `impl Dct4Plan` holds the constructor and the single `run` method that takes the
///     input samples through a closure.
/// Why:
///     The inverse transform reads coefficients in order and the forward MDCT reads a fold of the time samples;
///     taking `y: impl Fn(usize) -> f64` lets one body serve both without
///     materialising an `L`-value intermediate buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Dct4Plan { run(y: (i: number) => number): Float64Array { /* pre-rotate, FFT, post-rotate */ } }
/// ```
impl Dct4Plan {
    /// What:
    ///     `Dct4Plan::new(l)` builds the two `L/2`-entry rotation tables and the `L/2`-point
    ///     mixed-radix FFT for DCT-IV length `l`.
    /// Why:
    ///     The plan is built once per cached length and reused by every frame of that length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newDct4Plan(l: number): Dct4Plan {
    ///   return { l, pre: preTable(l), post: postTable(l), fft: new MixedFft(l / 2) };
    /// }
    /// ```
    fn new(l: usize) -> Self {
        // What:
        //     `let m = l / 2;` is the number of complex pairs and the FFT length.
        // Why:
        //     A DCT-IV of `L` values packs into `L/2` complex pairs.
        let m = l / 2;
        // What:
        //     `let mut pre: Vec<(f64, f64)> = Vec::with_capacity(m);` reserves the `m` pre-rotation roots;
        //     the `for p in 0..m` loop computes `th = PI * (4.0 * p as f64 + 1.0) / (4.0 * l as f64)`
        //     and pushes `(th.cos(), th.sin())`.
        // Why:
        //     One root per pair `p` in index order; the loop is the closure-free form with the same speed.
        //     The `4p + 1` term is the DCT-IV's half-bin offset folded into the packed pairs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pre: [number, number][] = [];
        // for (let p = 0; p < m; ++p) { const th = Math.PI * (4 * p + 1) / (4 * l); pre.push([Math.cos(th),
        // Math.sin(th)]); }
        // ```
        let mut pre: Vec<(f64, f64)> = Vec::with_capacity(m);
        for p in 0..m {
            // `th` is the pre-rotation angle of pair `p` in radians.
            let th = PI * (4.0 * p as f64 + 1.0) / (4.0 * l as f64);
            // Append `(cos, sin)` of the angle.
            pre.push((th.cos(), th.sin()));
        }
        // What:
        //     `let mut post: Vec<(f64, f64)> = Vec::with_capacity(m);` reserves the post-rotation roots;
        //     the `for p in 0..m` loop pushes `(ph.cos(), ph.sin())` with angle
        //     `ph = PI * p as f64 / l as f64`, one half-turn per pair spacing `L`.
        // Why:
        //     The unpacking after the FFT needs one root per pair `p`, in the same closure-free loop form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const post: [number, number][] = [];
        // for (let p = 0; p < m; ++p) { const ph = Math.PI * p / l; post.push([Math.cos(ph), Math.sin(ph)]); }
        // ```
        let mut post: Vec<(f64, f64)> = Vec::with_capacity(m);
        for p in 0..m {
            // `ph` is the post-rotation angle of pair `p` in radians.
            let ph = PI * p as f64 / l as f64;
            // Append `(cos, sin)` of the angle.
            post.push((ph.cos(), ph.sin()));
        }
        // What:
        //     `return Self { l, pre, post, fft: MixedFft::new(m) };` packs the length, both tables
        //     and the `m`-point FFT into the plan.
        // Why:
        //     The caller receives a complete plan whose `run` needs no further setup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { l, pre, post, fft: new MixedFft(m) };
        // ```
        return Self {
            l,
            pre,
            post,
            fft: MixedFft::new(m),
        };
    }

    /// What:
    ///     `Dct4Plan::run_samples` returns `2 * D * y`,
    ///     where `D` is the `L`-point DCT-IV,
    ///     for `L` time-domain samples `y` held as `f32`.
    ///     `y` is a borrowed slice;
    ///     the result is an owned `Vec<f64>` of `L` values.
    /// Why:
    ///     The IMDCT's coefficients are `f32` and enter the core in index order here.
    ///     The factor `2` is the core's normalisation;
    ///     the caller folds the spec's `2/N` into its scale.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runSamples(y: Float32Array): Float64Array {
    ///   const v = packPairs(y, this.pre); return this.postRotation(this.fft.forward(v));
    /// }
    /// ```
    pub(super) fn run_samples(
        &self,
        y: &[f32],
    ) -> Vec<f64> {
        // What:
        //     `let (l, m) = (self.l, self.l / 2);` are the transform length and the packed pair count.
        // Why:
        //     The packing loop reads indices `2p` and `l - 1 - 2p` and writes `m` pairs.
        let (l, m) = (self.l, self.l / 2);
        // What:
        //     `let mut v: Vec<(f64, f64)> = Vec::with_capacity(m);` reserves the packed complex input.
        // Why:
        //     One pair per `p` is pushed in the loop; the FFT takes this buffer as its input.
        let mut v: Vec<(f64, f64)> = Vec::with_capacity(m);
        // What:
        //     `for p in 0..m` walks each packed pair.
        // Why:
        //     Pair `p` combines input `2p` with its mirrored partner `l - 1 - 2p`.
        for p in 0..m {
            // What:
            //     `(yr, yi) = (f64::from(y[2 * p]), f64::from(y[l - 1 - 2 * p]))` reads the two
            //     samples and widens them to `f64`.
            // Why:
            //     The pair enters the packed FFT as one complex number's real and imaginary parts.
            let (yr, yi) = (f64::from(y[2 * p]), f64::from(y[l - 1 - 2 * p]));
            // `(c, s) = self.pre[p]` copies the pre-rotation root out of the table.
            let (c, s) = self.pre[p];
            // What:
            //     `v.push((yr * c + yi * s, yi * c - yr * s))` appends the conjugate-rotated pair.
            // Why:
            //     Multiplying `(yr + i*yi)` by `e^{-i*theta}` gives those two components.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // v.push([yr * c + yi * s, yi * c - yr * s]);
            // ```
            v.push((yr * c + yi * s, yi * c - yr * s));
        }
        // What:     `let f = self.fft.forward(&v);` runs the mixed-radix FFT on the packed pairs.
        // Why:      This is the O(L log L) core replacing the DCT-IV's direct sum.
        let f = self.fft.forward(&v);
        // What:     `return self.post_rotation(&f);` unpacks the FFT result into the `L` DCT-IV values.
        // Why:      Both input forms share that same unpacking step.
        return self.post_rotation(&f);
    }

    /// What:
    ///     `Dct4Plan::run_folded` returns `2 * D * y` for a time-domain block `x` of `2L` samples,
    ///     where `y` is the `L`-value TDAC fold of `x`.
    ///     The return is an owned `Vec<f64>` of `L` values.
    /// Why:
    ///     The forward MDCT's input is folded before the DCT-IV;
    ///     reading the fold directly avoids materialising the `L` intermediate values in memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runFolded(x: Float32Array): Float64Array {
    ///   const v = packPairsOfFold(x, this.l, this.pre); return this.postRotation(this.fft.forward(v));
    /// }
    /// ```
    pub(super) fn run_folded(
        &self,
        x: &[f32],
    ) -> Vec<f64> {
        // What:
        //     `(l, m) = (self.l, self.l / 2)` are the transform length and packed pair count;
        //     `(l2, l32) = (l / 2, 3 * l / 2)` are the fold's two quarter boundaries.
        // Why:
        //     The fold of `x` needs the same `N/4` and `3N/4` offsets as the power-of-two MDCT.
        let (l, m) = (self.l, self.l / 2);
        let (l2, l32) = (l / 2, 3 * l / 2);
        // What:
        //     `let mut v: Vec<(f64, f64)> = Vec::with_capacity(m);` reserves the packed pairs.
        // Why:
        //     One folded pair is pushed per `p` before the FFT reads them.
        let mut v: Vec<(f64, f64)> = Vec::with_capacity(m);
        // What:
        //     `for (p, &(c, s)) in self.pre.iter().enumerate()` walks each pair's index `p`
        //     together with its pre-rotation root `(c, s)` copied out of the shared borrow.
        // Why:
        //     Each iteration needs both `p` (for the fold positions) and the root for `p`.
        for (p, &(c, s)) in self.pre.iter().enumerate() {
            // What:
            //     `(yr, yi) = (mdct_fold(x, l2, l32, 2 * p), mdct_fold(x, l2, l32, l - 1 - 2 * p))`
            //     reads the two folded time samples that pair `p` packs.
            // Why:
            //     The fold is computed on the fly so no intermediate `L`-value buffer is allocated.
            let (yr, yi) = (
                mdct_fold(x, l2, l32, 2 * p),
                mdct_fold(x, l2, l32, l - 1 - 2 * p),
            );
            // `v.push(...)` appends the pre-rotated pair, as in `run_samples`.
            v.push((yr * c + yi * s, yi * c - yr * s));
        }
        // What:     `let f = self.fft.forward(&v);` runs the mixed-radix FFT on the packed pairs.
        // Why:      It is the same core `mdct_fast` uses at power-of-two lengths.
        let f = self.fft.forward(&v);
        // What:     `return self.post_rotation(&f);` unpacks the FFT result into the `L` values.
        // Why:      The post-rotation does not depend on how the input was read.
        return self.post_rotation(&f);
    }

    /// What:
    ///     `Dct4Plan::post_rotation` unpacks the `L/2` complex FFT outputs `f` into `L` real values,
    ///     multiplying by the `post` roots and the core's factor of two.
    /// Why:
    ///     Both `run_samples` and `run_folded` end with this same step,
    ///     so the definition lives once here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function postRotation(f: Complex[]): Float64Array {
    ///   const z = new Float64Array(this.l);
    ///   for (let p = 0; p < this.l / 2; ++p) {
    ///     z[2 * p] = 2 * (f[p][0] * c + f[p][1] * s);
    ///     z[this.l - 1 - 2 * p] = 2 * (f[p][0] * s - f[p][1] * c);
    ///   }
    ///   return z;
    /// }
    /// ```
    fn post_rotation(
        &self,
        f: &[(f64, f64)],
    ) -> Vec<f64> {
        // What: `(l, m) = (self.l, self.l / 2)` are the output length and the pair count.
        // Why: Each pair `p` writes the even slot `2p` and the odd mirror `l - 1 - 2p`.
        let (l, m) = (self.l, self.l / 2);
        // What:
        //     `let mut z = vec![0f64; l];` allocates the `L` zero-initialised output values.
        // Why:
        //     Every slot is written by the loop below, then returned to the caller.
        let mut z = vec![0f64; l];
        // What:
        //     `for p in 0..m` walks each FFT output pair.
        // Why:
        //     One complex pair unpacks into two mirrored real outputs.
        for p in 0..m {
            // `(vr, vi) = f[p]` copies the pair out of the shared slice; `(c, s) = self.post[p]` its root.
            let (vr, vi) = f[p];
            let (c, s) = self.post[p];
            // What:
            //     `z[2 * p] = 2.0 * (vr * c + vi * s);` writes the even output;
            //     `z[l - 1 - 2 * p] = 2.0 * (vr * s - vi * c);` writes the odd mirror.
            // Why:
            //     The two signs are the DCT-IV's mirror around `L/2`, and the factor two is the core's scale.
            z[2 * p] = 2.0 * (vr * c + vi * s);
            z[l - 1 - 2 * p] = 2.0 * (vr * s - vi * c);
        }
        // What: `return z;` hands the `L` unpacked values back.
        // Why: The caller either scales them for the IMDCT or casts them for the MDCT.
        return z;
    }
}

/// What:
///     `cached_dct4_plan(l)` answers the cached mixed-radix plan for a codec frame length,
///     or `None` for any other length:
///     `Option<&'static Dct4Plan>`.
/// Why:
///     The lengths the codec uses (960/120-sample frames,
///     480 for LD/ELD,
///     and their halves:
///     60,
///     120,
///     240,
///     480,
///     960, 1920) stay cached for the life of the process in a fixed table;
///     any other length is built by the caller and dropped afterwards.
///     A map of leaked plans keyed by any `l` would grow without bound if a caller ever fed it unbounded lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cachedDct4Plan(l: number): Dct4Plan | undefined {
///   return plans.get(l); // plans are built on first use per cached length
/// }
/// ```
pub(super) fn cached_dct4_plan(l: usize) -> Option<&'static Dct4Plan> {
    /// What:
    ///     `PLANS` holds one cached plan per codec frame length:
    ///     `60`,
    ///     `120`,
    ///     `240`,
    ///     `480`,
    ///     `960` and `1920`.
    /// Why:
    ///     Each slot is built on first use and shared by every frame of that length.
    static PLANS: [OnceLock<Dct4Plan>; 6] = [const { OnceLock::new() }; 6];
    // What:
    //     `match l` picks the slot for each cached length; every arm calls `get_or_init` with
    //     a const-generic named builder and wraps the shared reference in `Some`.
    // Why:
    //     A match on the six lengths is one O(1) jump, not a scan, and the named builders keep
    //     the closure check clean.
    match l {
        60 => return Some(PLANS[0].get_or_init(build_dct4_plan::<60>)),
        120 => return Some(PLANS[1].get_or_init(build_dct4_plan::<120>)),
        240 => return Some(PLANS[2].get_or_init(build_dct4_plan::<240>)),
        480 => return Some(PLANS[3].get_or_init(build_dct4_plan::<480>)),
        960 => return Some(PLANS[4].get_or_init(build_dct4_plan::<960>)),
        1920 => return Some(PLANS[5].get_or_init(build_dct4_plan::<1920>)),
        // In TS: `_ => return undefined;`. Any other length is built by the caller.
        _ => return None,
    }
}

/// What:
///     `build_dct4_plan::<L>()` builds the mixed-radix plan for the compile-time length `L`.
///     `const L: usize` is a compile-time constant that becomes the DCT-IV length.
/// Why:
///     `OnceLock::get_or_init` takes a named function where the closure check rejects a closure,
///     and the const generic gives each cached slot its own monomorphised builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildDct4Plan = (l: number) => () => new Dct4Plan(l);
/// ```
fn build_dct4_plan<const L: usize>() -> Dct4Plan {
    // What: `Dct4Plan::new(L)` builds the tables and FFT for length `L`.
    // Why: The cached slot's builder returns the finished plan.
    return Dct4Plan::new(L);
}

/// What:
///     `imdct_half` computes the middle `L` samples of the `2L`-sample spec IMDCT of `L` coefficients:
///     `out[k]` is sample `L/2 + k` of the full transform,
///     multiplied by `gain`.
///     `spec` is the borrowed coefficient slice;
///     `out` is a mutable borrowed slice of `L` samples;
///     `gain` is an `f64` scale (`1/32768` in the decoder's synthesis,
///     which lands in `[-1, 1]`).
/// Why:
///     The synthesis window reads only the middle `L` samples of a block,
///     because the outer quarters are supplied by the neighbouring blocks' overlap.
///     Computing only the middle half halves the work of the full IMDCT,
///     and this is the buffer the synthesis windows from (the outer quarters follow by TDAC symmetry).
///     Example:
///     for the long block `L = 1024`,
///     `out` holds samples `512..1535` of the 2048-sample transform.
///     Power-of-two lengths go to the allocation-free `Pow2Dct4` path;
///     other even lengths go to the mixed-radix `Dct4Plan`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdctHalf(spec: Float32Array, out: Float32Array, gain: number): void {
///   const l = spec.length;
///   const plan = pow2Dct4(l);
///   if (plan) { plan.imdctHalf(spec, out, gain); return; }
///   const z = withDct4Plan(l, p => p.run(i => spec[i]));
///   for (let k = 0; k < l; ++k) out[k] = -z[l - 1 - k] * (gain / (2 * l));
/// }
/// ```
pub fn imdct_half(
    spec: &[f32],
    out: &mut [f32],
    gain: f64,
) {
    // What:
    //     `let l = spec.len();` is the coefficient count and output sample count.
    // Why:
    //     Both paths need `L` to pick the plan and scale the samples.
    let l = spec.len();
    // What:
    //     `if let Some(plan) = super::pow2_dct4(l)` runs the power-of-two cache lookup and enters
    //     the block only on its `Some` arm; inside, `plan.imdct_half(spec, out, gain as f32)`
    //     runs the power-of-two plan and `return` ends the function.
    // Why:
    //     Power-of-two lengths (512, 1024, 2048) are the common AAC blocks,
    //     and the f32 `Pow2Dct4` path is faster and allocation-free.
    //     `if let` on `Option` is the pattern-match form of a null check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fast = pow2Dct4(l);
    // if (fast) { fast.imdctHalf(spec, out, gain); return; }
    // ```
    if let Some(plan) = super::pow2_dct4(l) {
        return plan.imdct_half(spec, out, gain as f32);
    }
    // What:
    //     `let owned: Dct4Plan;` declares a plan that may live on this stack frame;
    //     the `match` below borrows the cached plan for a codec length or builds a fresh plan into
    //     `owned` and borrows that.
    // Why:
    //     `cached_dct4_plan` returns `Option`, and the fresh plan must outlive the transform call.
    let owned: Dct4Plan;
    let plan: &Dct4Plan = match cached_dct4_plan(l) {
        Some(cached) => cached,
        None => {
            owned = Dct4Plan::new(l);
            &owned
        }
    };
    // What:
    //     `let z = plan.run_samples(spec);` runs the mixed-radix DCT-IV core on the coefficient
    //     slice in index order, getting `2 * D * X` as `L` `f64` values.
    // Why:
    //     Lengths without a power-of-two FFT run the general factorisation.
    let z = plan.run_samples(spec);
    // What:
    //     `let scale = gain / (2 * l) as f64;` folds the spec's `2/N` (with `N = 2L`) and `gain`
    //     into one factor, dividing by `2 * l` after widening it to `f64`.
    // Why:
    //     `z` carries the core's extra factor of two, so the total scale is `gain / (2L)`.
    //     The comment in the original code derives the middle-sample index `L - 1 - k` from the unfold.
    let scale = gain / (2 * l) as f64;
    // What:
    //     `for k in 0..l` walks each output sample index.
    // Why:
    //     `out[k]` is the negated, reversed core value `z[l - 1 - k]` scaled by `scale`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < l; ++k) out[k] = -z[l - 1 - k] * scale;
    // ```
    for k in 0..l {
        // What:
        //     `out[k] = (-z[l - 1 - k] * scale) as f32;` negates the mirrored core value,
        //     multiplies by the scale and narrows it into the caller's output slice.
        // Why:
        //     The minus sign and the reversal are the transpose of the pre-rotation's pair order.
        out[k] = (-z[l - 1 - k] * scale) as f32;
    }
}

/// What:
///     `mdct_any(x)` is the forward MDCT with the same normalisation as [`crate::dsp::mdct`] (`2 * sum`),
///     for any length whose half has prime factors 2,
///     3 and 5.
///     `x` is a borrowed slice of `N` time samples;
///     the answer is a new owned `Vec<f32>` of `N/2` coefficients.
/// Why:
///     The decoder's standard forward MDCT uses the power-of-two `mdct_fast`;
///     this general version covers 960/480-frame lengths and the tests that compare with the direct oracle.
///     It folds the input with the shared `mdct_fold` and runs the mixed-radix DCT-IV core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mdctAny(x: Float32Array): Float32Array {
///   const l = x.length / 2; const plan = cachedDct4Plan(l) ?? new Dct4Plan(l);
///   const z = plan.runFolded(x);
///   const out = new Float32Array(l);
///   for (let i = 0; i < l; ++i) out[i] = z[i];
///   return out;
/// }
/// ```
pub(super) fn mdct_any(x: &[f32]) -> Vec<f32> {
    // What:
    //     `let n = x.len();` is the input block length and `let l = n / 2;` the DCT-IV length.
    // Why:
    //     The fold and the plan both work on half the block length.
    let n = x.len();
    let l = n / 2;
    // What:
    //     `let owned: Dct4Plan;` declares a plan that may live on this stack frame;
    //     the `match` takes the cached plan when one exists or builds a fresh plan into `owned`.
    // Why:
    //     Both branches give a `&Dct4Plan` for the same transform, cached or one-off.
    let owned: Dct4Plan;
    let plan: &Dct4Plan = match cached_dct4_plan(l) {
        Some(cached) => cached,
        None => {
            owned = Dct4Plan::new(l);
            &owned
        }
    };
    // What:
    //     `let z = plan.run_folded(x);` folds `x` with `mdct_fold` and runs the mixed-radix core,
    //     returning `L` values as `f64`.
    // Why:
    //     The core performs the fold and the DCT-IV in one pass over the input.
    let z = plan.run_folded(x);
    // What:
    //     `let mut out: Vec<f32> = Vec::with_capacity(l);` reserves the `L` output slots.
    // Why:
    //     The loop below writes every one with a narrowed value.
    let mut out: Vec<f32> = Vec::with_capacity(l);
    // What:
    //     `for &v in &z` walks the `L` `f64` values by value through the shared borrow.
    // Why:
    //     Each value is narrowed to `f32` for the caller's `Vec<f32>` result.
    for &v in &z {
        // `out.push(v as f32)` narrows one value and appends it.
        out.push(v as f32);
    }
    // What:     `return out;` hands the `L` coefficients back to the caller.
    // Why:      `mdct_any_matches_direct` compares them with the direct `mdct` oracle.
    return out;
}

/// Declare the unit tests for the mixed-radix plans and the dispatchers.
/// What:
///     `dsp_mixed_radix_tests` holds `imdct_half_matches_middle_of_direct` and `mdct_any_matches_direct`;
///     the sidecar carries no rustdoc because the linter exempts `*_tests.rs`.
/// Why:
///     The tests compare the mixed-radix and dispatcher outputs with the direct `imdct`/`mdct` oracles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In the test runner: import './dsp_mixed_radix_tests.ts'; (only under test)
/// ```
#[cfg(test)]
#[path = "dsp_mixed_radix_tests.rs"]
mod tests;
