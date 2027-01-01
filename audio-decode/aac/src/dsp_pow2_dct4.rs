//! What:
//!     The DCT-IV core for power-of-two lengths in `f32`,
//!     allocation-free after its plan exists.
//!     A DCT-IV maps `L` real values to `L` real values by `out[m] = sum_k x[k] * cos(pi/L * (m + 1/2) * (k + 1/2))`;
//!     at `L = 4` and `x = [1, 0, 0, 0]` the output is `[0.9808, 0.8315, 0.5556, 0.1951]`.
//!     The plan runs it as a pre-rotation of `L/2` packed pairs,
//!     one `L/2`-point complex FFT,
//!     and a post-rotation that unpacks the result.
//! Why:
//!     The decoder's IMDCT for power-of-two blocks (512,
//!     1024,
//!     2048 coefficients) and both SBR QMF banks are this DCT-IV in the hot path,
//!     so it holds precomputed `f32` twiddles and SIMD twins for the two rotations.
//!     The scalar bodies stay in the tree as the oracles the tests compare the twins against bit for bit.
//!     A plan is built once per length and cached for the life of the process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Pow2Dct4 {
//!   constructor(readonly l: number) { /* pre and post twiddles, Radix2Fft of l/2 */ }
//!   dct4(x: Float32Array, out: Float32Array, scratch: Float32Array): void { /* rotate, FFT, rotate */ }
//!   imdctHalf(spec: Float32Array, out: Float32Array, gain: number): void { /* same core, scaled */ }
//! }
//! export function pow2Dct4(l: number): Pow2Dct4 | undefined { /* cache by power-of-two length */ }
//! ```

/// What:
///     `PI` is the circle constant `3.14159...`,
///     the ratio of a circle's circumference to its diameter.
///     Its siblings are `TAU` (`2*PI`) and `FRAC_PI_2` (`PI/2`).
/// Why:
///     The pre- and post-rotation angle tables are built from `PI` in radians.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Math.PI.
/// ```
use std::f64::consts::PI;
/// What:
///     `MaybeUninit<T>` is a memory slot that may hold a not-yet-valid `T`.
///     Its sibling `T` must always hold a valid value,
///     which a hot scratch buffer cannot afford to write first.
/// Why:
///     The pre-rotation overwrites every scratch entry before it is read,
///     so the scratch buffer is allocated without a zero fill and viewed as initialised only after the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Float32Array is always zero-initialised, so the equivalent is \`new Float32Array(m)\`.
/// ```
use std::mem::MaybeUninit;
/// What:
///     `OnceLock<T>` is a cell holding one value,
///     built on the first call and read afterwards.
///     Its siblings `Mutex<T>` and `RwLock<T>` add locking for values that change.
/// Why:
///     The plan for each power-of-two length is built once and read by every later call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level \`let cache: T | undefined\`.
/// ```
use std::sync::OnceLock;

/// Import the in-place complex FFT plan used between the rotations.
/// What:
///     `Radix2Fft` is the sibling module's `f32` radix-2 FFT over `[f32; 2]` complex pairs;
///     its `new` builds a plan of `L/2` points with the sign `-1` for a forward transform.
/// Why:
///     The DCT-IV factorisation's middle step is this FFT,
/// shared with the SBR QMF banks.
///     The sibling `Radix2Fft`'s scalar,
/// AVX and NEON paths are the same code the IMDCT uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Radix2Fft } from './dsp_radix2_fft.ts';
/// ```
use super::Radix2Fft;

/// The SIMD twins for the two rotations,
/// compiled only on x86-64 with the `simd` feature.
/// What:
///     The `sse` module adds `rotate_in_sse`,
/// `post_sse` and `dct4_post_sse` methods to `Pow2Dct4`.
/// Why:
///     The twins use `std::arch::x86_64` intrinsics behind `#[target_feature]`;
///     as a child module they can read this type's private tables without making them public.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './dsp_pow2_dct4_sse.ts'; (x86-64 only, adds the vectorised rotations)
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[path = "dsp_pow2_dct4_sse.rs"]
mod sse;

/// What:
///     `Pow2Dct4` is the precomputed plan for one power-of-two DCT-IV length `L`:
///     the pre-rotation pairs `pre`,
///     the post-rotation pairs `post`,
///     and the `L/2`-point FFT `fft`.
///     Each table is a `Vec<[f32; 2]>` of complex pairs stored as two `f32`s:
///     `[cos, sin]`,
///     the sibling of `(f32, f32)` tuples with the same two values.
/// Why:
///     One plan serves every IMDCT and QMF transform of its length,
///     so no transform calls `cos` or `sin`.
///     A flat two-element array lets the SSE twin load four `cos` or four `sin` at once with one shuffle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pow2Dct4 = { l: number; pre: Float32Array; post: Float32Array; fft: Radix2Fft };
/// ```
pub struct Pow2Dct4 {
    /// What:
    ///     `l` is the DCT-IV length in coefficients,
    ///     a `usize` because it sizes every loop.
    /// Why:
    ///     The rotations,
    ///     the FFT size `l/2` and the caller's scaling all need `L`.
    l: usize,
    /// What:
    ///     `pre` holds `L/2` complex roots `[cos(theta_p), sin(theta_p)]` with `theta_p = pi*(4p+1)/(4L)`.
    /// Why:
    ///     The pre-rotation multiplies each packed coefficient pair by the conjugate of this root.
    pre: Vec<[f32; 2]>,
    /// What:
    ///     `post` holds `L/2` complex roots `[cos(phi_p), sin(phi_p)]` with `phi_p = pi*p/L`.
    /// Why:
    ///     The post-rotation multiplies each FFT output pair by this root and unpacks the two mirrored outputs.
    post: Vec<[f32; 2]>,
    /// What:
    ///     `fft` is the `L/2`-point forward radix-2 FFT between the two rotations.
    /// Why:
    ///     It is the O(L log L) middle step of the DCT-IV factorisation.
    fft: Radix2Fft,
}

/// What:
///     `impl Pow2Dct4` holds the constructor,
///     the two pre-rotation forms,
///     the public DCT-IV and half-IMDCT entry points,
///     and their scalar post-rotation bodies.
///     An `impl` block is where Rust writes a type's methods.
/// Why:
///     All these methods share the plan's private tables and FFT.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Pow2Dct4 { /* methods below */ }
/// ```
impl Pow2Dct4 {
    /// What:
    ///     `Pow2Dct4::new(l)` builds the plan for DCT-IV length `l`:
    ///     both `l/2`-entry rotation tables and the `l/2`-point FFT with the forward sign `-1.0`.
    /// Why:
    ///     The plan is built once per cached length;
    ///     every later transform reuses its tables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newPow2Dct4(l: number): Pow2Dct4 {
    ///   return { l, pre: preTable(l), post: postTable(l), fft: new Radix2Fft(l / 2, -1) };
    /// }
    /// ```
    fn new(l: usize) -> Self {
        // What:
        //     `let m = l / 2;` is the number of packed pairs and the FFT length.
        // Why:
        //     A DCT-IV of `L` values packs into `L/2` complex pairs.
        let m = l / 2;
        // What:
        //     `let mut pre: Vec<[f32; 2]> = Vec::with_capacity(m);` reserves `m` pairs for the
        //     pre-rotation roots; `mut` lets the loop append them.
        // Why:
        //     One root per pair `p` is pushed in order before the plan is used;
        //     a loop keeps the repository's closure check clean without a slower form.
        let mut pre: Vec<[f32; 2]> = Vec::with_capacity(m);
        // What:
        //     `for p in 0..m` walks each pair index.
        // Why:
        //     The pre-rotation angle depends on the pair's position `p`.
        for p in 0..m {
            // What:
            //     `th = PI * (4.0 * p as f64 + 1.0) / (4.0 * l as f64)` is the angle in radians,
            //     computed in `f64` and narrowed when stored; `as f64` widens the integer counts.
            // Why:
            //     The `4p + 1` term is the DCT-IV's half-bin offset folded into the packed pairs.
            let th = PI * (4.0 * p as f64 + 1.0) / (4.0 * l as f64);
            // `pre.push([th.cos() as f32, th.sin() as f32]);` stores the root as `[cos, sin]`.
            pre.push([th.cos() as f32, th.sin() as f32]);
        }
        // What:
        //     `let mut post: Vec<[f32; 2]> = Vec::with_capacity(m);` reserves the post-rotation roots.
        // Why:
        //     The unpacking after the FFT needs one root per pair `p`.
        let mut post: Vec<[f32; 2]> = Vec::with_capacity(m);
        // What: `for p in 0..m` walks each post-rotation pair index.
        // Why: The post-rotation angle is `pi*p/L`, one half-turn per pair spacing.
        for p in 0..m {
            // `ph = PI * p as f64 / l as f64` is the post-rotation angle in radians.
            let ph = PI * p as f64 / l as f64;
            // `post.push([ph.cos() as f32, ph.sin() as f32]);` stores the root as `[cos, sin]`.
            post.push([ph.cos() as f32, ph.sin() as f32]);
        }
        // What:
        //     `return Self { l, pre, post, fft: Radix2Fft::new(m, -1.0) };` packs the length,
        //     both tables and the forward `m`-point FFT into the plan.
        // Why:
        //     The caller gets a complete plan ready for `dct4` and `imdct_half`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { l, pre, post, fft: new Radix2Fft(m, -1) };
        // ```
        return Self {
            l,
            pre,
            post,
            fft: Radix2Fft::new(m, -1.0),
        };
    }

    /// What:
    ///     `Pow2Dct4::rotate_in` pre-rotates a borrowed slice `x` of `L` values into a
    ///     mutable borrowed slice `v` of `L/2` complex pairs:
    ///     `v[p] = (x[2p] + i*x[L-1-2p]) * e^{-i*theta_p}`.
    ///     `&self` reads the plan's `pre` table;
    ///     `&[f32]` borrows the input read-only;
    ///     `&mut [[f32; 2]]` borrows the output for writing.
    /// Why:
    ///     This is the first step of both the DCT-IV and the half IMDCT;
    ///     the paired reads from the front and the mirrored back use `chunks`/`rchunks`
    ///     so the compiler can vectorise them without per-element bounds checks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (let p = 0; p < l / 2; ++p) {
    ///   const yr = x[2 * p], yi = x[l - 1 - 2 * p], [c, s] = pre[p];
    ///   v[p] = [yr * c + yi * s, yi * c - yr * s];
    /// }
    /// ```
    #[inline(always)]
    fn rotate_in(
        &self,
        x: &[f32],
        v: &mut [[f32; 2]],
    ) {
        // What:
        //     `let x_slice = &x[..self.l];` borrows exactly the plan's `L` input values
        //     of the caller's longer slice. `&x[..self.l]` is a shared sub-slice view.
        // Why:
        //     Every paired read below is proven in bounds by the slice's length `L`.
        let x_slice = &x[..self.l];
        // What:
        //     The `for ...
        // in v.iter_mut().zip(x_slice.as_chunks::<2>().0).zip(x_slice.rchunks_exact(2)).zip(&self.pre)`
        //     loop walks four sequences at once:
        //     each output pair `vp` (mutable reference to one `[f32; 2]`),
        //     a front chunk `a` of two x values (their indices `2p`, `2p+1`),
        //     a back chunk `b` of two x values read from the end (indices `L-2-2p`, `L-1-2p`),
        //     and the pre-rotation root `[c, s]`; `&[c, s]` copies the two `f32`s out of the shared borrow.
        //     `zip` chains stop at the shortest sequence, which is `L/2` pairs on every side.
        // Why:
        //     `a[0]` is `x[2p]` and `b[1]` is `x[L-1-2p]`, so the body needs no index arithmetic.
        //     `as_chunks::<2>()` returns the slice's chunks plus a remainder (`.0`); the remainder is
        //     empty because `L` is even by construction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [vp, a, b, [c, s]] of zip(v, chunksOf2(x), rchunksOf2(x), pre)) {
        //   const yr = a[0], yi = b[1]; vp[0] = yr * c + yi * s; vp[1] = yi * c - yr * s;
        // }
        // ```
        for (((vp, a), b), &[c, s]) in v
            .iter_mut()
            .zip(x_slice.as_chunks::<2>().0)
            .zip(x_slice.rchunks_exact(2))
            .zip(&self.pre)
        {
            // What:
            //     `let (yr, yi) = (a[0], b[1]);` takes the even input value from the front chunk
            //     and the mirrored odd input value from the back chunk.
            // Why:
            //     The DCT-IV's packing pairs `x[2p]` with `x[L-1-2p]`.
            let (yr, yi) = (a[0], b[1]);
            // What:
            //     `*vp = [yr * c + yi * s, yi * c - yr * s];` stores the conjugate-rotated pair
            //     into the output slot through the mutable reference `vp`.
            // Why:
            //     `(yr + i*yi) * (c - i*s)` has real part `yr*c + yi*s` and imaginary part `yi*c - yr*s`.
            *vp = [yr * c + yi * s, yi * c - yr * s];
        }
    }

    /// What:
    ///     `Pow2Dct4::rotate_in_uninit` is [`Self::rotate_in`] writing into scratch that need
    ///     not be initialised first:
    ///     it writes all `L/2` pairs of `v` and returns them as an initialised borrowed slice.
    ///     `v` is a mutable borrowed slice of `MaybeUninit<[f32; 2]>`;
    ///     the returned `&mut [[f32; 2]]` borrows the same memory as initialised values.
    /// Why:
    ///     Callers skip the zero fill of the scratch buffer,
    ///     which every transform would overwrite.
    ///     `MaybeUninit` is the only way to have a slice of uninitialised `[f32; 2]` in safe Rust.
    ///     It is a separate body on purpose:
    ///     routing the QMF `dct4` path through this form measured slower
    ///     on HE v1 and v2 (+1.66M and +0.84M instructions in the original crate) while saving on LC,
    ///     so `dct4` keeps the initialised form and the IMDCT uses this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rotateInUninit(x: Float32Array, v: Float32Array): Float32Array { rotateInto(x, v); return v; }
    /// ```
    #[inline(always)]
    fn rotate_in_uninit<'a>(
        &self,
        x: &[f32],
        v: &'a mut [MaybeUninit<[f32; 2]>],
    ) -> &'a mut [[f32; 2]] {
        // What:
        //     `let m = self.l / 2;` is the number of pairs and `v_slice` and `x_slice`
        //     are re-borrowed to exactly `m` and `self.l` entries.
        //     Their types carry explicit lifetimes `'a`: the returned reference lives as long as `v`.
        // Why:
        //     The contract of the SSE twin and the scalar body is in terms of these exact lengths.
        let m = self.l / 2;
        let v_slice = &mut v[..m];
        let x_slice = &x[..self.l];
        // What:
        //     `#[cfg(all(feature = "simd", target_arch = "x86_64"))] if m % 4 == 0` compiles
        //     the SSE twin branch only on x86-64 with SIMD on, and takes it only when four pairs divide evenly.
        // Why:
        //     The SSE kernel handles four pairs per trip, so it needs `m % 4 == 0`;
        //     SSE is baseline on x86-64, so no runtime feature check is needed.
        #[cfg(all(feature = "simd", target_arch = "x86_64"))]
        if m % 4 == 0 {
            // SAFETY: SSE is baseline on x86-64; `x_slice` is exactly `l = 2m`
            // long, `v_slice` and `pre` exactly `m`, and `m` is a multiple of 4
            // (see `rotate_in_sse`). The loop writes every element of `v_slice`.
            // What:     The `unsafe` block calls the SSE twin, which uses unchecked vector loads.
            // Why:      The lengths listed in the SAFETY comment are proven by the slices just above.
            // In TS you'd write (pseudocode): `rotateInSse(xSlice, vSlice);`
            unsafe {
                // `self.rotate_in_sse(x_slice, v_slice);` runs the four-per-trip vector pre-rotation.
                self.rotate_in_sse(x_slice, v_slice);
                // What:     `return &mut *(std::ptr::from_mut::<[MaybeUninit<[f32; 2]>]>(v_slice) as *mut [[f32; 2]]);`
                //           casts the mutable slice of uninitialised slots to a slice of initialised pairs.
                //           `from_mut` makes a mutable pointer; `as *mut` re-types it; `*` re-borrows it.
                // Why:      The SSE loop wrote all `m` pairs, so the memory now holds valid values.
                // Gotcha:   Casting uninitialised memory to initialised is sound only because every slot was written;
                //           the SAFETY comment above states that reason.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return vSlice as Float32Array;
                // ```
                return &mut *(std::ptr::from_mut::<[MaybeUninit<[f32; 2]>]>(v_slice)
                    as *mut [[f32; 2]]);
            }
        }
        // What:
        //     `return self.rotate_in_uninit_scalar(x_slice, v_slice);` takes the scalar path
        //     when the SSE branch is not compiled or `m` is not a multiple of four.
        // Why:
        //     Every other processor and every other length still needs the same pre-rotation.
        return self.rotate_in_uninit_scalar(x_slice, v_slice);
    }

    /// What:
    ///     `Pow2Dct4::rotate_in_uninit_scalar` is the scalar pre-rotation into uninitialised scratch,
    ///     and the scalar oracle the SSE twin is compared with.
    ///     It writes `m` pairs and returns the same buffer as a mutable borrowed slice of initialised pairs.
    /// Why:
    ///     Target processors without SSE and lengths not divisible by four take this body,
    ///     and the oracle test checks the vector path bit for bit against it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const [vp, a, b, [c, s]] of zip(v, chunksOf2(x), rchunksOf2(x), pre)) {
    ///   const yr = a[0], yi = b[1]; vp.write([yr * c + yi * s, yi * c - yr * s]);
    /// }
    /// return v;
    /// ```
    #[inline(always)]
    fn rotate_in_uninit_scalar<'a>(
        &self,
        x: &[f32],
        v: &'a mut [MaybeUninit<[f32; 2]>],
    ) -> &'a mut [[f32; 2]] {
        // What:
        //     `let m = self.l / 2;` and the two sub-slices re-bound `v` to `m` entries
        //     and `x` to `self.l` entries, as in `rotate_in_uninit`.
        // Why:
        //     The zip loop below is proven to cover every one of those `m` slots.
        let m = self.l / 2;
        let v_slice = &mut v[..m];
        let x_slice = &x[..self.l];
        // What:
        //     The `for` loop walks the `m` output slots `vp`, the front chunk `a = x[2p..2p+2]`,
        //     the back chunk `b = x[L-2-2p..L-2p]`, and the root `[c, s]`, exactly as `rotate_in`.
        // Why:
        //     The paired chunk iterators keep the body free of index arithmetic and bounds checks.
        for (((vp, a), b), &[c, s]) in v_slice
            .iter_mut()
            .zip(x_slice.as_chunks::<2>().0)
            .zip(x_slice.rchunks_exact(2))
            .zip(&self.pre)
        {
            // `(yr, yi) = (a[0],
            // b[1])` picks the even input from the front chunk and the mirrored odd one from the back.
            let (yr, yi) = (a[0], b[1]);
            // What:
            //     `vp.write([yr * c + yi * s, yi * c - yr * s]);` writes the rotated pair into the
            //     uninitialised slot `vp`; `.write(value)` stores a value without reading the old bytes.
            // Why:
            //     The slot starts uninitialised, so ordinary assignment is impossible here.
            vp.write([yr * c + yi * s, yi * c - yr * s]);
        }
        // SAFETY: `pre` has `m` entries and `x_slice` gives `m` pairs, so the
        // loop wrote every element of `v_slice`.
        // What:     The `unsafe` block re-types the fully written `v_slice` from uninitialised slots
        //           to `&mut [[f32; 2]]` and returns it.
        // Why:      Every element was written by the loop above, so reading it as initialised is sound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return vSlice as Float32Array;
        // ```
        unsafe {
            // `std::ptr::from_mut` borrows `v_slice` as a pointer, `as *mut` re-types it,
            // and `*` re-borrows the memory for lifetime `'a`.
            return &mut *(std::ptr::from_mut::<[MaybeUninit<[f32; 2]>]>(v_slice)
                as *mut [[f32; 2]]);
        }
    }

    /// What:
    ///     `Pow2Dct4::dct4` computes the unscaled DCT-IV of a borrowed slice `x` of `L` values
    ///     into a mutable borrowed slice `out` of `L` values,
    ///     using the mutable borrowed scratch slice `scratch` of at least `L/2` complex pairs for the FFT.
    ///     The formula is `out[m] = sum_k x[k] * cos(pi/L * (m + 1/2) * (k + 1/2))`.
    /// Why:
    ///     The SBR QMF synthesis calls this twice per slot (about 243,000 calls on HE v1),
    ///     so on x86-64 it takes the SSE pre- and post-rotation twins when `m % 4 == 0`.
    ///     The scalar path is the oracle on other processors and for other lengths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dct4(x: Float32Array, out: Float32Array, scratch: Float32Array): void {
    ///   const m = l / 2, v = scratch.subarray(0, m);
    ///   rotateIn(x, v); fft.run(v); dct4Post(v, out);
    /// }
    /// ```
    pub(crate) fn dct4(
        &self,
        x: &[f32],
        out: &mut [f32],
        scratch: &mut [[f32; 2]],
    ) {
        // What:
        //     `let m = self.l / 2;` and `let v = &mut scratch[..m];` take the FFT-sized
        //     mutable sub-slice of the caller's scratch buffer.
        // Why:
        //     The FFT and both rotations work on exactly `m` complex pairs.
        let m = self.l / 2;
        let v = &mut scratch[..m];
        // What:
        //     `#[cfg(all(feature = "simd", target_arch = "x86_64"))] if m % 4 == 0` selects the SSE
        //     rotations on x86-64 when four pairs divide evenly; the comment beside it records the call count.
        // Why:
        //     The QMF synthesis runs this transform twice per slot, so the vector twins matter here.
        #[cfg(all(feature = "simd", target_arch = "x86_64"))]
        if m % 4 == 0 {
            // `let (x_slice, out_slice) = (&x[..self.l], &mut out[..self.l]);` borrows the exact input
            // and output lengths `L = 2m` for the twins.
            let (x_slice, out_slice) = (&x[..self.l], &mut out[..self.l]);
            // SAFETY: SSE is baseline on x86-64. `x_slice` is exactly `l = 2m`
            // long, `v` and `pre` exactly `m`, `m % 4 == 0` (`rotate_in_sse`'s
            // contract); viewing the initialised `v` as `MaybeUninit` only lets
            // the twin overwrite it, which it does for every element.
            // What:     The `unsafe` block views `v` as uninitialised slots and calls the SSE pre-rotation.
            // Why:      The twin writes every slot, so overwriting an initialised buffer through a
            //           `MaybeUninit` view is sound and saves the scalar path's copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rotateInSse(xSlice, v as unknown as Float32Array);
            // ```
            unsafe {
                // `std::ptr::from_mut::<[[f32; 2]]>(v) as *mut [MaybeUninit<[f32; 2]>]` makes the view;
                // `&mut *` re-borrows it for this call.
                let vu =
                    &mut *(std::ptr::from_mut::<[[f32; 2]]>(v) as *mut [MaybeUninit<[f32; 2]>]);
                // `self.rotate_in_sse(x_slice, vu);` runs the vector pre-rotation into `v`.
                self.rotate_in_sse(x_slice, vu);
            }
            // What:     `self.fft.run(v);` runs the `m`-point complex FFT in place on the packed pairs.
            // Why:      The FFT is the shared middle step for every rotation path.
            self.fft.run(v);
            // SAFETY: SSE is baseline; `v` and `post` hold `m` entries,
            // `out_slice` exactly `2m`, `m % 4 == 0` (`dct4_post_sse`'s contract).
            // What:     The `unsafe` block calls the SSE post-rotation to unpack `v` into `out_slice`.
            // Why:      The twin works four pairs per trip under the bounds just listed.
            //
            // In TS you'd write (pseudocode): `dct4PostSse(v, outSlice);`
            unsafe { self.dct4_post_sse(v, out_slice) };
            // `return;` ends the SSE path; the scalar path below is skipped.
            return;
        }
        // What:
        //     `self.rotate_in(x, v);` runs the scalar pre-rotation into the initialised scratch;
        //     `self.fft.run(v);` runs the FFT; `self.dct4_post_scalar(v, out);` unpacks the result.
        // Why:
        //     Other targets and lengths not divisible by four use these scalar bodies,
        //     which are also the oracles the SSE twins are tested against.
        self.rotate_in(x, v);
        self.fft.run(v);
        self.dct4_post_scalar(v, out);
    }

    /// What:
    ///     `Pow2Dct4::dct4_post_scalar` is the scalar post-rotation of [`Self::dct4`]:
    ///     it turns the `L/2` complex FFT pairs `v` into `L` real values in `out`,
    ///     pairing output `2q` with `v[q]` and output `2q+1` with `v[m-1-q]`.
    /// Why:
    ///     It is the scalar oracle for the SSE twin and the path on other processors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (let q = 0; q < l / 2; ++q) {
    ///   out[2 * q] = v[q][0] * post[q][0] + v[q][1] * post[q][1];
    ///   out[2 * q + 1] = v[m - 1 - q][0] * post[m - 1 - q][1] - v[m - 1 - q][1] * post[m - 1 - q][0];
    /// }
    /// ```
    #[inline(always)]
    fn dct4_post_scalar(
        &self,
        v: &[[f32; 2]],
        out: &mut [f32],
    ) {
        // What:
        //     `let post = v.iter().zip(&self.post);` pairs each FFT output pair with its post-rotation root.
        // Why:
        //     The first element of each output pair of samples comes straight from `v[q]` and `post[q]`,
        //     and the second mirrors from the back of both sequences with `post.rev()`.
        let post = v.iter().zip(&self.post);
        // What:
        //     The `for` loop walks output chunks `o` of `[f32; 2]` (two consecutive output samples),
        //     forward `(vr, vi)` with root `(c, s)`, and the reversed mirror `(ur, ui)` with root `(uc, us)`.
        //     `post.clone()` re-creates the forward zipped iterator for each outer element,
        //     `post.rev()` walks the same zip backwards.
        // Why:
        //     `out[2q]` and `out[2q+1]` depend on pairs `q` and `m-1-q`; walking both ends gives
        //     both outputs without a second loop or index arithmetic.
        for ((o, (&[vr, vi], &[c, s])), (&[ur, ui], &[uc, us])) in out[..self.l]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(post.clone())
            .zip(post.rev())
        {
            // What:
            //     `o[0] = vr * c + vi * s;` writes the even output from the forward pair and its root.
            // Why:
            //     The even output is the rotated pair's real term `vr*c + vi*s` with the stored root `(c, s)`.
            o[0] = vr * c + vi * s;
            // What:
            //     `o[1] = ur * us - ui * uc;` writes the odd output from the mirrored pair and its root.
            // Why:
            //     The odd output is the reversed partner's imaginary cross term.
            o[1] = ur * us - ui * uc;
        }
    }

    /// What:
    ///     `Pow2Dct4::imdct_half` runs the half IMDCT on `L` coefficients `spec` into `out`,
    ///     scaled by `gain`:
    ///     `out[k] = -(D*X)[L-1-k] * gain/L`.
    ///     `spec` is the borrowed coefficient slice;
    ///     `out` is the mutable borrowed output of `L` samples;
    ///     `gain` is the single `f32` scale (the decoder passes `1/32768`).
    /// Why:
    ///     The decoder's synthesis window reads only the middle `L` samples of the `2L`-sample IMDCT;
    ///     this plan produces them without allocating its scratch buffer.
    ///     `imdct_half` allocates the stack scratch once here and passes it to the inline body.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// imdctHalf(spec: Float32Array, out: Float32Array, gain: number): void {
    ///   const buf = new Float32Array(2 * 1024); // stack scratch of Complex pairs
    ///   this.imdctHalfIn(spec, out, gain, buf);
    /// }
    /// ```
    pub(super) fn imdct_half(
        &self,
        spec: &[f32],
        out: &mut [f32],
        gain: f32,
    ) {
        // What:
        //     `let mut buf = [MaybeUninit::<[f32; 2]>::uninit(); 1024];` allocates `1024` uninitialised
        //     complex-pair slots on the stack. `1024` covers `L/2` for every plan `pow2_dct4` builds
        //     (`L <= 2048`); a longer plan would panic on the slice bound below, not read past it.
        // Why:
        //     `rotate_in_uninit` overwrites every slot before reading, so a zero fill was wasted work;
        //     the original crate measured about 4K instructions per call on the zero fill alone.
        //     The sibling heap buffer `Vec<MaybeUninit<_>>` would allocate on every IMDCT call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buf = new Float32Array(2048); // covers every plan up to l = 2048
        // ```
        let mut buf = [MaybeUninit::<[f32; 2]>::uninit(); 1024];
        // What:
        //     `self.imdct_half_in(spec, out, gain, &mut buf);` runs the transform using the stack scratch;
        //     `&mut buf` lends the array as a mutable slice.
        // Why:
        //     The body is shared with a caller that supplies its own scratch, so the local buffer
        //     is only created here.
        self.imdct_half_in(spec, out, gain, &mut buf);
    }

    /// What:
    ///     `Pow2Dct4::imdct_half_in` is the body of [`Self::imdct_half`] with the scratch buffer supplied:
    ///     it pre-rotates `spec` into `buf`,
    ///     runs the FFT,
    ///     and post-rotates and scales into `out`.
    /// Why:
    ///     Splitting the scratch allocation from the transform lets a caller reuse one scratch buffer
    ///     and keeps the hot code free of stack-array initialisation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function imdctHalfIn(spec: Float32Array, out: Float32Array, gain: number, buf: Float32Array): void {
    ///   const v = rotateInUninit(spec, buf); fft.run(v); post(v, out.subarray(0, l), gain / l);
    /// }
    /// ```
    #[inline(always)]
    fn imdct_half_in(
        &self,
        spec: &[f32],
        out: &mut [f32],
        gain: f32,
        buf: &mut [MaybeUninit<[f32; 2]>],
    ) {
        // What:
        //     `let v = self.rotate_in_uninit(spec, buf);` writes the `L/2` pre-rotated pairs
        //     into the scratch and gets back an initialised mutable slice.
        // Why:
        //     The pre-rotation is the first step of the same factorisation `dct4` uses.
        let v = self.rotate_in_uninit(spec, buf);
        // What:     `self.fft.run(v);` runs the `L/2`-point forward FFT in place on those pairs.
        // Why:      This is the O(L log L) core, with AVX or NEON twins when available.
        self.fft.run(v);
        // What:
        //     `let scale = gain / self.l as f32;` folds the spec's `2/N` (with `N = 2L`) and the
        //     caller's gain into one `f32` factor; `self.l as f32` widens the length.
        // Why:
        //     One multiply at the end avoids a division per sample.
        let scale = gain / self.l as f32;
        // What:
        //     `#[cfg(all(feature = "simd", target_arch = "x86_64"))] if (self.l / 2) % 4 == 0`
        //     takes the SSE post-rotation when four pairs divide evenly on x86-64.
        // Why:
        //     The post-rotation is four pairs per trip in the twin, matching `post_sse`'s contract.
        #[cfg(all(feature = "simd", target_arch = "x86_64"))]
        if (self.l / 2) % 4 == 0 {
            // SAFETY: SSE is baseline on x86-64; `v` and `post` hold `m`
            // entries, `out` at least `l = 2m`, `m % 4 == 0` (see `post_sse`).
            // What:     The `unsafe` block calls the SSE post-rotation and scale into `out[..l]`.
            // Why:      The bounds listed in the SAFETY comment hold by the slices and the guard above.
            //
            // In TS you'd write (pseudocode): `postSse(v, out.subarray(0, l), scale);`
            unsafe { self.post_sse(v, &mut out[..self.l], scale) };
            // `return;` ends the SSE path.
            return;
        }
        // What:     `self.post_scalar(v, out, scale);` runs the scalar post-rotation and scale.
        // Why:      Other targets and lengths not divisible by four use the scalar body.
        self.post_scalar(v, out, scale);
    }

    /// What:
    ///     `Pow2Dct4::post_scalar` is the scalar post-rotation and scale of [`Self::imdct_half_in`]:
    ///     it turns the `L/2` FFT pairs `v` into `L` samples in `out`,
    ///     negating the mirrored value
    ///     and multiplying by `scale`.
    /// Why:
    ///     It is the scalar oracle for the SSE twin and the path on other processors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (let q = 0; q < l / 2; ++q) {
    ///   out[2 * q] = -(v[q][0] * post[q][1] - v[q][1] * post[q][0]) * scale;
    ///   out[2 * q + 1] = -(v[m - 1 - q][0] * post[m - 1 - q][0] + v[m - 1 - q][1] * post[m - 1 - q][1]) * scale;
    /// }
    /// ```
    #[inline(always)]
    fn post_scalar(
        &self,
        v: &[[f32; 2]],
        out: &mut [f32],
        scale: f32,
    ) {
        // `let post = v.iter().zip(&self.post);` pairs each FFT output pair with its root.
        let post = v.iter().zip(&self.post);
        // What:
        //     The `for` loop walks output chunks `o` of two consecutive samples,
        //     the forward pair `(vr, vi)` with root `(c, s)`, and the reversed mirror `(ur, ui)` with root `(uc, us)`.
        // Why:
        //     The even output uses the forward pair's cross term and the odd output the mirrored pair's sum.
        for ((o, (&[vr, vi], &[c, s])), (&[ur, ui], &[uc, us])) in out[..self.l]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(post.clone())
            .zip(post.rev())
        {
            // What:
            //     `o[0] = -(vr * s - vi * c) * scale;` writes the even output as the negated
            //     cross term `vr*s - vi*c` times the scale.
            // Why:
            //     The IMDCT's unfold negates the mirrored DCT-IV value, and this is its even slot.
            o[0] = -(vr * s - vi * c) * scale;
            // What:
            //     `o[1] = -(ur * uc + ui * us) * scale;` writes the odd output as the negated
            //     mirrored sum times the scale.
            // Why:
            //     The odd slot takes the reversed partner `m-1-q` and negates it like the even slot.
            o[1] = -(ur * uc + ui * us) * scale;
        }
    }
}

/// What:
///     `pow2_dct4` returns the cached plan for a power-of-two DCT-IV length `l` in `16..=2048`,
///     or `None` for any other length.
///     `Option<&'static Pow2Dct4>` is a shared reference to a plan that lives for the whole program,
///     or nothing;
///     its sibling `Result<&'static Pow2Dct4, Error>` would treat an unsuitable length as an error,
///     while callers simply fall back to another path.
/// Why:
///     The IMDCT and the SBR QMF banks call a few power-of-two lengths repeatedly,
///     so each plan is built at most once per process and every later call shares it.
///     Lengths outside the range have no cached slot and return `None` so `imdct_half` can use the mixed-radix plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pow2Dct4(l: number): Pow2Dct4 | undefined {
///   if (!Number.isInteger(Math.log2(l)) || l < 16 || l > 2048) return undefined;
///   return planCache[l] ??= new Pow2Dct4(l);
/// }
/// ```
pub fn pow2_dct4(l: usize) -> Option<&'static Pow2Dct4> {
    /// What:
    ///     `PLANS` holds one cached plan per power-of-two length,
    ///     at the slot of `l.trailing_zeros()`:
    ///     slot 4 is `l = 16`,
    ///     slot 11 is `l = 2048`.
    /// Why:
    ///     Indexing by the exponent of two gives one slot per length with no lookup search,
    ///     and slots 0 to 3 are never filled because lengths below 16 are not cached.
    static PLANS: [OnceLock<Pow2Dct4>; 12] = [const { OnceLock::new() }; 12];
    // What:
    //     `if !l.is_power_of_two() || !(16..=2048).contains(&l) { return None; }` rejects
    //     lengths that are not a power of two or lie outside the cached range.
    // Why:
    //     The plan's radix-2 FFT and its SSE rotations assume a power-of-two length in this range.
    if !l.is_power_of_two() || !(16..=2048).contains(&l) {
        return None;
    }
    // What:
    //     `match l` picks the slot for each of the eight power-of-two lengths;
    //     each arm calls `get_or_init` with a const-generic named builder and wraps the
    //     shared reference in `Some`.
    // Why:
    //     The match covers every length in the range, and each slot builds its own plan only once;
    //     a closure cannot pass `l` into `get_or_init` without being a closure the lint rejects.
    match l {
        16 => return Some(PLANS[4].get_or_init(build_pow2_dct4::<16>)),
        32 => return Some(PLANS[5].get_or_init(build_pow2_dct4::<32>)),
        64 => return Some(PLANS[6].get_or_init(build_pow2_dct4::<64>)),
        128 => return Some(PLANS[7].get_or_init(build_pow2_dct4::<128>)),
        256 => return Some(PLANS[8].get_or_init(build_pow2_dct4::<256>)),
        512 => return Some(PLANS[9].get_or_init(build_pow2_dct4::<512>)),
        1024 => return Some(PLANS[10].get_or_init(build_pow2_dct4::<1024>)),
        2048 => return Some(PLANS[11].get_or_init(build_pow2_dct4::<2048>)),
        // In TS: `_ => return undefined;`. The range check above already excluded other lengths.
        _ => return None,
    }
}

/// What:
///     `build_pow2_dct4::<L>()` builds the power-of-two plan for compile-time length `L`.
///     `const L: usize` is a compile-time constant that becomes the DCT-IV length.
/// Why:
///     `OnceLock::get_or_init` takes a named function where the closure check rejects a closure,
///     and the const generic gives each cached slot its own monomorphised builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildPow2Dct4 = (l: number) => () => new Pow2Dct4(l);
/// ```
fn build_pow2_dct4<const L: usize>() -> Pow2Dct4 {
    // What: `Pow2Dct4::new(L)` builds the tables and FFT for length `L`.
    // Why: The cached slot's builder returns the finished plan.
    return Pow2Dct4::new(L);
}

/// Declare the unit tests that need this module's private tables and scalar oracle methods.
/// What:
///     `dsp_pow2_dct4_tests` holds `dct4_and_imdct_half_match_reference`
///     and `imdct_rotations_sse_match_scalar`;
///     the sidecar carries no rustdoc because the linter exempts `*_tests.rs`.
/// Why:
///     The oracle tests call private methods (`rotate_in_uninit_scalar`,
/// `post_scalar`,
/// the SSE twins) and need the `#[cfg(test)]` reference bodies;
/// as a child module they can reach them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In the test runner: import './dsp_pow2_dct4_tests.ts'; (only under test)
/// ```
#[cfg(test)]
#[path = "dsp_pow2_dct4_tests.rs"]
mod tests;
