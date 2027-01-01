//! What:
//!     An in-place iterative radix-2 complex FFT in `f32`,
//!     with a runtime-selected AVX path on x86-64,
//!     a baseline NEON path on aarch64,
//!     and a scalar path that stays as the oracle and the fallback.
//!     For a buffer of `n` complex numbers (stored as two `f32`s),
//!     `sign = -1` computes the forward transform `sum_j x[j] * e^{-2*pi*i*j*k/n}`;
//!     `sign = +1` computes the unscaled inverse `sum_j x[j] * e^{+2*pi*i*j*k/n}`.
//!     A complex number is a `[f32; 2]` pair:
//!     index 0 is the real part and index 1 the imaginary part.
//! Why:
//!     It carries every IMDCT and both SBR QMF banks (about 46 percent of HE-AAC decode CPU in the original crate),
//!     so the butterfly stages have SIMD twins:
//!     AVX on x86-64 (runtime-detected,
//!     four butterflies per 256-bit operation) and NEON on aarch64 (baseline,
//!     two per operation).
//!     All three paths perform exactly the scalar products and sums,
//!     with separate multiply and add
//!     and never a fused multiply-add,
//!     so the tests can require them to be bit-identical.
//!     Byte order of the operations matters:
//!     every path is checked against the scalar oracle with `to_bits()`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Radix2Fft {
//!   constructor(readonly n: number, sign: number) { /* swaps, rev, per-stage twiddles, avx flag */ }
//!   run(buf: Float32Array): void { /* bit reversal, first stage, then stages */ }
//!   runBitrev(buf: Float32Array): void { /* same transform on pre-permuted input */ }
//!   bitrev(): Uint16Array { return this.rev; }
//! }
//! ```

/// What:
///     `PI` is the circle constant `3.14159...`,
///     half of a full turn in radians.
///     Its siblings are `TAU` (`2*PI`) and `FRAC_PI_2` (`PI/2`).
/// Why:
///     The twiddle table of the FFT is built from angles `sign * 2 * PI * t / n`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Math.PI.
/// ```
use std::f64::consts::PI;

/// Declare the processor-specific twins:
/// AVX on x86-64 and NEON on aarch64.
/// What:
///     `simd` is this file's child module `dsp_radix2_fft_simd`;
///     it adds `run_avx`,
/// `stages_avx` and `run_neon` to `Radix2Fft`,
/// each behind its set's `#[cfg]`.
/// Why:
///     The twins use `std::arch` intrinsics behind `#[target_feature]`,
///     and a child module can read this type's private fields and twiddle table without making them public.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './dsp_radix2_fft_simd.ts'; (x86-64 AVX and aarch64 NEON methods)
/// ```
#[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[path = "dsp_radix2_fft_simd.rs"]
mod simd;

/// What:
///     `Radix2Fft` is the precomputed plan for one transform size `n` and one direction `sign`.
///     A `struct` is a record of named fields;
///     this one stores the size,
///     the swap list,
///     the reversal table,
///     the flat per-stage twiddle table,
///     and (on x86-64 with SIMD) whether AVX is usable.
/// Why:
///     Every QMF block and every power-of-two IMDCT reuses the same plan,
///     so the bit reversal and trig values are computed once per size.
///     The type is shared with the SBR QMF code,
///     which names it as `crate::dsp::Radix2Fft`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Radix2Fft = { n: number; swaps: [number, number][]; rev: Int16Array; stw: Float32Array; avx: boolean };
/// ```
pub struct Radix2Fft {
    /// What:
    ///     `n` is the transform size in complex points,
    ///     a `usize` because it bounds every loop.
    /// Why:
    ///     The stages run from length 2 up to `n`,
    ///     and every buffer is re-sliced to this length.
    n: usize,
    /// What:
    ///     `swaps` holds the bit-reversal permutation as index pairs `(u16, u16)` where `i < rev(i)`.
    ///     `u16` is an unsigned 16-bit integer,
    ///     with siblings `u32`,
    ///     `usize` and `i16`;
    ///     it is chosen because a transform here has at most 1024 points and the list is walked on every call.
    /// Why:
    ///     Storing only the pairs that change means the permutation costs no compare per element.
    swaps: Vec<(u16, u16)>,
    /// What:
    ///     `rev[i]` is where input `i` sits after the bit-reversal permutation.
    /// Why:
    ///     A producer that writes its element `i` to `rev[i]` can hand `run_bitrev` an already permuted buffer,
    ///     so the swap pass becomes a pure data move that vanishes.
    rev: Vec<u16>,
    /// What:
    ///     `stw` holds the per-stage twiddles laid out contiguously:
    ///     the stage with half-length `h` (h = 2,
    ///     4, ...,
    ///     n/2) keeps `w[j * n / (2h)]` for `j < h` at offset `h - 2`,
    ///     each entry as `[cos, sin]`.
    /// Why:
    ///     A vector of butterflies loads its twiddles in one go from the flat table,
    ///     and the offset `h - 2` makes the first stage's twiddles fit the same address calculation.
    stw: Vec<[f32; 2]>,
    /// What:
    ///     `avx` is true when the processor reported AVX support,
    ///     checked once when the plan is built.
    ///     The attribute `#[cfg(...)]` includes the field only on x86-64 with the `simd` feature.
    /// Why:
    ///     The AVX twin needs AVX,
    ///     and runtime detection lets one binary run on processors with and without it.
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    avx: bool,
}

/// What:
///     `impl Radix2Fft` holds the constructor,
///     the entry points (`run`,
///     `run_bitrev`,
///     `bitrev`),
///     the dispatch in `run_from`,
///     and the scalar permutation and butterfly stages.
///     The AVX and NEON twins are methods of the same type in child modules.
/// Why:
///     All paths share the same tables and the same scalar oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Radix2Fft { /* methods below */ }
/// ```
impl Radix2Fft {
    /// What:
    ///     `Radix2Fft::new(n, sign)` builds the plan for an `n`-point transform with direction `sign`.
    ///     `sign` is `-1.0` for a forward transform and `+1.0` for the unscaled inverse.
    ///     `n` must be a power of two of at least 2;
    ///     the `assert!` panics otherwise.
    /// Why:
    ///     The SBR QMF banks call `Radix2Fft::new(64, 1.0)` and the DCT-IV plan builds one of
    ///     `L/2` points with `-1.0`;
    ///     each plan computes its swaps,
    ///     reversal and twiddles once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(n: number, sign: number) {
    ///   if (!(isPowerOfTwo(n) && n >= 2)) throw new Error('n must be a power of two >= 2');
    ///   this.rev = reverseTable(n); this.swaps = swapList(this.rev); this.stw = stageTwiddles(n, sign);
    ///   this.avx = cpuHasAvx();
    /// }
    /// ```
    pub(crate) fn new(
        n: usize,
        sign: f64,
    ) -> Self {
        // What:
        //     `assert!(n.is_power_of_two() && n >= 2);` stops the program if `n` is not a power
        //     of two of at least two points. `is_power_of_two` is a method on integers.
        // Why:
        //     The radix-2 stage loop assumes each length halves evenly down to one point.
        assert!(n.is_power_of_two() && n >= 2);
        // What:
        //     `let bits = n.trailing_zeros();` is `log2(n)` for a power of two.
        // Why:
        //     The reversal shifts out the unused high bits by `32 - bits`.
        let bits = n.trailing_zeros();
        // What:
        //     `let mut rev: Vec<u16> = Vec::with_capacity(n);` reserves the reversal table;
        //     `for i in 0..n { rev.push(((i as u32).reverse_bits() >> (32 - bits)) as u16); }`
        //     fills entry `i` with the `bits`-bit reversal of `i`.
        //     `as u32` widens `i` before `reverse_bits`; `>> (32 - bits)` shifts the needed bits down;
        //     `as u16` narrows the result, which fits because `n <= 1024` in every caller.
        // Why:
        //     The in-place FFT reads its input in bit-reversed order, so every plan needs the table.
        //     A named loop replaces the closure the linter reports as avoidable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rev = Array.from({ length: n }, (_, i) => reverseBits(i, bits));
        // ```
        let mut rev: Vec<u16> = Vec::with_capacity(n);
        for i in 0..n {
            rev.push(((i as u32).reverse_bits() >> (32 - bits)) as u16);
        }
        // What:
        //     `let mut swaps: Vec<(u16, u16)> = Vec::new();` collects the index pairs whose
        //     reversal is larger than the index. The loop reads each `rev[i]` by value
        //     through `rev.iter().enumerate()` and pushes `(i as u16, j as u16)` when `i < j`.
        // Why:
        //     Storing only `i < j` halves the list and lets the swap loop swap unconditionally.
        let mut swaps: Vec<(u16, u16)> = Vec::new();
        for (i, &reversed) in rev.iter().enumerate() {
            // `j` is the reversed index widened to `usize` for the comparison.
            let j = reversed as usize;
            // `if i < j` records each unordered pair once.
            if i < j {
                swaps.push((i as u16, j as u16));
            }
        }
        // What:
        //     `let mut tw: Vec<[f32; 2]> = Vec::with_capacity(n / 2);` reserves the full-circle
        //     twiddle table; the `for t in 0..n / 2` loop pushes `[cos, sin]` of angle
        //     `sign * 2.0 * PI * t / n`, with `as f64` widening the counts and `as f32` narrowing the values.
        // Why:
        //     Every stage's twiddles are entries of this table; computing the full half circle once
        //     avoids trig calls during the stages.
        let mut tw: Vec<[f32; 2]> = Vec::with_capacity(n / 2);
        for t in 0..n / 2 {
            // `a` is the angle of entry `t` in radians.
            let a = sign * 2.0 * PI * t as f64 / n as f64;
            // `tw.push([a.cos() as f32, a.sin() as f32]);` stores the root as `[cos, sin]`.
            tw.push([a.cos() as f32, a.sin() as f32]);
        }
        // What:
        //     `let mut stw = Vec::with_capacity(n.saturating_sub(2));` reserves the flat stage
        //     table; `.saturating_sub(2)` yields zero for `n = 2` instead of underflowing.
        //     The `while half < n` loop starts at `half = 2` (the stage of half-length 2),
        //     computes `step = n / (2 * half)` and pushes `tw[j * step]` for each `j < half`,
        //     then doubles `half`.
        // Why:
        //     The butterfly of stage `half` multiplies its `half` second halves by those roots;
        //     flattening the stages makes each stage's twiddles one contiguous slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stw: Complex[] = [];
        // for (let half = 2; half < n; half *= 2) for (let j = 0; j < half; ++j) stw.push(tw[j * (n / (2 * half))]);
        // ```
        let mut stw = Vec::with_capacity(n.saturating_sub(2));
        let mut half = 2;
        while half < n {
            let step = n / (2 * half);
            for j in 0..half {
                stw.push(tw[j * step]);
            }
            half *= 2;
        }
        // What:
        //     `return Self { n, swaps, rev, stw, avx: std::is_x86_feature_detected!("avx") };`
        //     builds the plan; the `avx` field initialiser is compiled only on x86-64 with SIMD.
        //     `std::is_x86_feature_detected!` is a standard-library macro that checks the processor
        //     once and caches the answer.
        // Why:
        //     The plan owns all its tables, and the AVX flag is detected once here so later calls
        //     only read a boolean.
        return Self {
            n,
            swaps,
            rev,
            stw,
            #[cfg(all(feature = "simd", target_arch = "x86_64"))]
            avx: std::is_x86_feature_detected!("avx"),
        };
    }

    /// What:
    ///     `Radix2Fft::run` transforms a mutable borrowed buffer `buf` of `n` complex pairs in place,
    ///     starting with the bit-reversal permutation.
    /// Why:
    ///     The QMF banks and the DCT-IV core hand an arbitrary-order buffer to this entry point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(buf: Float32Array): void { this.runFrom(buf, false); }
    /// ```
    pub(crate) fn run(
        &self,
        buf: &mut [[f32; 2]],
    ) {
        // `self.run_from(buf, false)` runs the transform with the permutation pass enabled.
        self.run_from(buf, false);
    }

    /// What:
    ///     `Radix2Fft::run_bitrev` is [`Self::run`] on input already in bit-reversed order
    ///     (element `i` sits at `bitrev()[i]`):
    ///     the same transform without the permutation pass.
    /// Why:
    ///     The SBR QMF analysis writes its input straight into bit-reversed positions,
    ///     so paying for a swap pass there would be pure waste.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runBitrev(buf: Float32Array): void { this.runFrom(buf, true); }
    /// ```
    pub(crate) fn run_bitrev(
        &self,
        buf: &mut [[f32; 2]],
    ) {
        // What: `self.run_from(buf, true)` runs the transform with the permutation pass skipped.
        // Why: The caller already placed element `i` at `bitrev()[i]`.
        self.run_from(buf, true);
    }

    /// What:
    ///     `Radix2Fft::bitrev` returns the plan's reversal table as a borrowed slice and is
    ///     marked `#[inline]` so small callers avoid a call.
    /// Why:
    ///     The SBR QMF analysis reads `bitrev()[i]` to place each input element in its permuted slot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitrev(): Int16Array { return this.rev; }
    /// ```
    #[inline]
    pub(crate) fn bitrev(&self) -> &[u16] {
        // What: `&self.rev` borrows the plan's reversal table read-only.
        // Why: The caller only reads the table and must not copy it on every call.
        return &self.rev;
    }

    /// What:
    ///     `Radix2Fft::run_from` re-bounds the buffer to `n` elements and dispatches to the AVX twin,
    ///     the NEON twin,
    ///     or the scalar path,
    ///     counting the selected kernel for the optional profiler.
    ///     `permuted` says whether the bit reversal has already been done.
    /// Why:
    ///     One dispatch point keeps the three paths behind one selection:
    ///     the runtime AVX flag on x86-64,
    ///     baseline NEON on aarch64,
    ///     and the scalar fallback everywhere else.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runFrom(buf: Float32Array, permuted: boolean): void {
    ///   const slice = buf.subarray(0, this.n);
    ///   if (this.avx) { runAvx(slice, permuted); return; }
    ///   runScalarFrom(slice, permuted);
    /// }
    /// ```
    #[inline]
    fn run_from(
        &self,
        buf: &mut [[f32; 2]],
        permuted: bool,
    ) {
        // What:
        //     `let buf_slice = &mut buf[..self.n];` re-borrows exactly the plan's `n` complex
        //     entries of the caller's buffer as a mutable sub-slice.
        // Why:
        //     Every twin's `# Safety` contract requires a buffer of exactly `n` elements.
        let buf_slice = &mut buf[..self.n];
        // What:
        //     `#[cfg(all(feature = "simd", target_arch = "x86_64"))] if self.avx { ... }` compiles
        //     the AVX branch only on x86-64 with SIMD and takes it when AVX was detected.
        // Why:
        //     AVX processes four butterflies per 256-bit operation on the machines that support it.
        #[cfg(all(feature = "simd", target_arch = "x86_64"))]
        if self.avx {
            // SAFETY: AVX detected at construction; `buf_slice` is exactly `n` long and
            // `stw` holds every stage's twiddles (see `run_avx`).
            // What:     The `unsafe` block calls the AVX twin, whose pointer loops rely on the
            //           buffer length and twiddle table size named in the SAFETY comment.
            // Why:      AVX intrinsics are unsafe functions; the plan and the re-slicing above prove their bounds.
            //
            // In TS you'd write (pseudocode): `runAvx(bufSlice, permuted); return;`
            unsafe { self.run_avx(buf_slice, permuted) };
            // `return;` ends the AVX path so the scalar fallback below does not run twice.
            return;
        }
        // What:
        //     `#[cfg(all(feature = "simd", target_arch = "aarch64"))] { ... }` compiles the NEON branch
        //     only on aarch64 with SIMD. NEON is baseline there, so no runtime check is needed.
        //     It calls `run_neon` inside `unsafe`, then returns.
        // Why:
        //     AArch64 processors all have NEON, and the twin processes two butterflies per 128-bit operation.
        #[cfg(all(feature = "simd", target_arch = "aarch64"))]
        {
            // SAFETY: NEON is baseline on aarch64; same bounds as `run_avx`.
            // What:     The `unsafe` block calls the NEON twin under the same length bounds.
            // Why:      NEON intrinsics are unsafe functions; the re-sliced buffer proves the bounds.
            unsafe { self.run_neon(buf_slice, permuted) };
            // `return;` ends the NEON path.
            return;
        }
        // What:
        //     `#[allow(unreachable_code)] { ... }` wraps the scalar fallback: on SIMD targets
        //     the twin above always returns first, so the compiler would warn that this block
        //     is unreachable. Inside it `self.run_scalar_from(buf_slice, permuted)` runs the oracle path.
        // Why:
        //     Processors without AVX (on x86-64) and all other architectures need this path,
        //     and the tests call it directly as the reference.
        #[allow(unreachable_code)]
        {
            // What: `self.run_scalar_from(buf_slice, permuted);` runs the scalar stages in place.
            // Why: It is the fallback and the bit-exact oracle the twins are compared with.
            self.run_scalar_from(buf_slice, permuted);
        }
    }

    /// What:
    ///     `Radix2Fft::permute_and_first_stage` applies the bit-reversal swap list unless `permuted` is already true,
    ///     then runs the twiddle-free first stage (half-length 2) on every pair of consecutive complex values.
    /// Why:
    ///     Every one of the three paths (scalar,
    ///     AVX for small sizes,
    ///     NEON) shares this opening,
    ///     and the first stage needs no twiddle multiply because its twiddle is `1`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (!permuted) for (const [i, j] of swaps) swap(buf, i, j);
    /// for (let p = 0; p < n; p += 2) {
    ///   const [a0, a1] = [buf[p], buf[p + 1]];
    ///   buf[p] = [a0[0] + a1[0], a0[1] + a1[1]];
    ///   buf[p + 1] = [a0[0] - a1[0], a0[1] - a1[1]];
    /// }
    /// ```
    #[inline(always)]
    fn permute_and_first_stage(
        &self,
        buf: &mut [[f32; 2]],
        permuted: bool,
    ) {
        // What:
        //     `if !permuted { for &(i, j) in &self.swaps { buf.swap(i as usize, j as usize); } }`
        //     swaps every pair from the precomputed list when the input is not yet in bit-reversed order.
        //     The pattern `&(i, j)` copies each index pair out of the borrowed list, and
        //     `buf.swap(...)` trades the two entries.
        // Why:
        //     Decimation in time expects the permuted order; the swap list touches only changed pairs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!permuted) for (const [i, j] of this.swaps) { const t = buf[i]; buf[i] = buf[j]; buf[j] = t; }
        // ```
        if !permuted {
            for &(i, j) in &self.swaps {
                buf.swap(i as usize, j as usize);
            }
        }
        // What:
        //     `for pair in buf.as_chunks_mut::<2>().0` walks the buffer as mutable chunks of two
        //     complex values; `let (a, b) = (pair[0], pair[1]);` copies both pairs out.
        //     `pair[0] = [a[0] + b[0], a[1] + b[1]];` writes their sum as real and imaginary parts,
        //     and `pair[1] = [a[0] - b[0], a[1] - b[1]];` writes their difference.
        // Why:
        //     The first radix-2 butterfly adds and subtracts each pair of points with twiddle `1`.
        //     Chunks prove `pair[0]` and `pair[1]` exist, so no bounds check remains in the loop.
        for pair in buf.as_chunks_mut::<2>().0 {
            let (a, b) = (pair[0], pair[1]);
            pair[0] = [a[0] + b[0], a[1] + b[1]];
            pair[1] = [a[0] - b[0], a[1] - b[1]];
        }
    }

    /// What:
    ///     `Radix2Fft::stage_scalar` runs one radix-2 stage of half-length `half` over the
    ///     whole buffer in scalar arithmetic.
    ///     For every block of `2 * half` complex values,
    ///     each of the first `half` pairs with the second `half`'s matching value,
    ///     multiplied by the stage twiddle.
    /// Why:
    ///     The scalar paths of `run_scalar_from` and the tests call this stage body,
    ///     and it defines the exact arithmetic the SIMD twins reproduce bit for bit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const twiddles = this.stw.subarray(half - 2, 2 * half - 2);
    /// for (let s = 0; s < n; s += 2 * half) for (let j = 0; j < half; ++j) {
    ///   const [w0, w1] = twiddles[j], b = buf[s + j + half], a = buf[s + j];
    ///   const t = [b[0] * w0 - b[1] * w1, b[0] * w1 + b[1] * w0];
    ///   buf[s + j] = [a[0] + t[0], a[1] + t[1]]; buf[s + j + half] = [a[0] - t[0], a[1] - t[1]];
    /// }
    /// ```
    #[inline(always)]
    fn stage_scalar(
        &self,
        buf: &mut [[f32; 2]],
        half: usize,
    ) {
        // What:
        //     `let twiddles = &self.stw[half - 2..2 * half - 2];` borrows exactly the `half` twiddle
        //     pairs of this stage from the flat table; `half - 2` is the stage's stored offset.
        // Why:
        //     The inner loop reads twiddle `j` for pair `j` from this short slice.
        let twiddles = &self.stw[half - 2..2 * half - 2];
        // What:
        //     `for block in buf.chunks_exact_mut(2 * half)` splits the buffer into consecutive stage
        //     blocks of `2 * half` values; `let (lo, hi) = block.split_at_mut(half);` splits each
        //     block into its lower and upper halves so both can be written at once.
        // Why:
        //     A butterfly pairs element `j` of `lo` with element `j` of `hi`, and splitting proves
        //     to the borrow checker that the two mutable halves do not overlap.
        for block in buf.chunks_exact_mut(2 * half) {
            let (lo, hi) = block.split_at_mut(half);
            // What:
            //     `for ((a, b), twiddle) in lo.iter_mut().zip(hi.iter_mut()).zip(twiddles)` walks
            //     each lower pair `a`, its matching upper pair `b`, and the stage's twiddle pair.
            // Why:
            //     One trip of this loop is exactly one scalar butterfly.
            for ((a, b), twiddle) in lo.iter_mut().zip(hi.iter_mut()).zip(twiddles) {
                // What:
                //     `let t = [b[0] * twiddle[0] - b[1] * twiddle[1], b[0] * twiddle[1] + b[1] * twiddle[0]];`
                //     multiplies the upper complex value `b` by the twiddle `(cos, sin)`
                //     into the temporary complex value `t`: real part `b0*w0 - b1*w1`, imaginary part `b0*w1 + b1*w0`.
                // Why:
                //     The twiddle rotation is the only complex multiply in the butterfly.
                let t = [
                    b[0] * twiddle[0] - b[1] * twiddle[1],
                    b[0] * twiddle[1] + b[1] * twiddle[0],
                ];
                // `let x = *a;` copies the lower complex pair out before it is overwritten.
                let x = *a;
                // What:
                //     `*a = [x[0] + t[0], x[1] + t[1]];` writes the sum into the lower slot;
                //     `*b = [x[0] - t[0], x[1] - t[1]];` writes the difference into the upper slot.
                // Why:
                //     These two sums are the radix-2 butterfly's outputs.
                *a = [x[0] + t[0], x[1] + t[1]];
                *b = [x[0] - t[0], x[1] - t[1]];
            }
        }
    }

    /// What:
    ///     `Radix2Fft::run_scalar` transforms a mutable borrowed buffer `buf` with the scalar path only,
    ///     including the bit-reversal permutation.
    /// Why:
    ///     The tests call the scalar path directly as the oracle the AVX and NEON twins must match bit for bit;
    ///     `dct4_reference` also runs it to compare the restructured rotations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runScalar(buf: Float32Array): void { this.runScalarFrom(buf, false); }
    /// ```
    pub(crate) fn run_scalar(
        &self,
        buf: &mut [[f32; 2]],
    ) {
        // `self.run_scalar_from(buf, false)` runs every scalar stage with the permutation pass enabled.
        self.run_scalar_from(buf, false);
    }

    /// What:
    ///     `Radix2Fft::run_scalar_from` is the scalar transform body:
    ///     it calls `permute_and_first_stage` and then `stage_scalar` with `half` doubling from 2 to `n/2`.
    ///     `permuted` says whether the input is already in bit-reversed order.
    /// Why:
    ///     It is both the fallback for processors without a twin and the reference the tests compare against.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runScalarFrom(buf: Float32Array, permuted: boolean): void {
    ///   const slice = buf.subarray(0, this.n);
    ///   this.permuteAndFirstStage(slice, permuted);
    ///   for (let half = 2; half < this.n; half *= 2) this.stageScalar(slice, half);
    /// }
    /// ```
    fn run_scalar_from(
        &self,
        buf: &mut [[f32; 2]],
        permuted: bool,
    ) {
        // What:
        //     `let buf_slice = &mut buf[..self.n];` re-borrows exactly the plan's `n` values.
        // Why:
        //     The stage loops assume the buffer length is the plan's size.
        let buf_slice = &mut buf[..self.n];
        // `self.permute_and_first_stage(buf_slice, permuted);` runs the optional permutation and stage one.
        self.permute_and_first_stage(buf_slice, permuted);
        // `let mut half = 2;` is the half-length of the next stage to run; `while half < self.n` runs
        // stages 2, 4, 8, ... up to half of `n` (the first stage already ran).
        let mut half = 2;
        while half < self.n {
            // `self.stage_scalar(buf_slice, half);` runs one scalar stage of this half-length.
            self.stage_scalar(buf_slice, half);
            // `half *= 2;` doubles the next stage's half-length.
            half *= 2;
        }
    }
}

/// Declare the unit tests for the scalar FFT and its twins.
/// What:
///     `dsp_radix2_fft_tests` holds `fft_simd_matches_scalar` and `run_bitrev_matches_run`;
///     the sidecar carries no rustdoc because the linter exempts `*_tests.rs`.
/// Why:
///     The tests call the plan's public(crate) entry points (`run`,
/// `run_bitrev`,
/// `bitrev`,
///     `run_scalar`) and compare the bit patterns of every sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In the test runner: import './dsp_radix2_fft_tests.ts'; (only under test)
/// ```
#[cfg(test)]
#[path = "dsp_radix2_fft_tests.rs"]
mod tests;
