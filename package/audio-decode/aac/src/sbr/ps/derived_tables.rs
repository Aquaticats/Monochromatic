//! What:
//!     The precomputed Parametric Stereo tables and the code that derives them once per
//!     process from the standard's constants:
//!     the smoothed phase table (`pd_re_smooth`,
//!     `pd_im_smooth`),
//!     the two families of 2x2 mixing matrices (`ha` for ICC modes 0 to 2,
//!     `hb` for modes 3 to 5),
//!     the four hybrid subband filter banks (`f20_0_8`,
//!     `f34_0_12`,
//!     `f34_1_8`,
//!     `f34_2_4`)
//!     and the fractional-delay all-pass twiddles (`q_fract_allpass`,
//!     `phi_fract`).
//!     A worked example of the mixing table:
//!     one row is chosen by IID (an amplitude ratio `c` between the two channels) and one
//!     column by ICC (a coherence `rho` between -1 and +1,
//!     where 0 means unrelated sides and
//!     1 means identical sides).
//!     For IID 0 (`c = 1.0`) and ICC index 4 (`rho = 0.36764`),
//!     procedure R_A gives
//!     `alpha = 0.5 * acos(0.36764) = 0.597`,
//!     so the four gains are `cos(alpha) = 0.827` for both mono taps and
//!     `+0.562` / `-0.562` for the side taps:
//!     `left = 0.827 * mono + 0.562 * side` and `right = 0.827 * mono - 0.562 * side`,
//!     which makes two unit-power signals have correlation `0.827^2 - 0.562^2 = 0.368`,
//!     the asked-for coherence.
//!     For IID index 10 (`c = 2.2387`,
//!     left louder) and ICC index 0 (`rho = 1`),
//!     `c1 = sqrt(2) / sqrt(1 + c^2) = 0.577` and `c2 = c * c1 = 1.291`,
//!     so left and right mono gains are 1.291 and 0.577 (a 2.24 amplitude ratio) and their
//!     squared gains sum to 2,
//!     keeping the pair's total power equal to one mono channel's.
//! Why:
//!     The tables depend only on fixed standard constants and a handful of trigonometric
//!     formulas;
//!     computing them on first use and caching them means each decoded frame only
//!     indexes tables instead of running `cos`,
//!     `sin`,
//!     `atan2` and square roots per band.
//!     Keeping the derivation here also shows how each numeric gain relates to loudness and
//!     similarity a listener hears.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PsTables = {
//!   pdReSmooth: Float32Array; pdImSmooth: Float32Array;
//!   ha: number[][][]; hb: number[][][];
//!   f20_0_8: Cpx[][]; f34_0_12: Cpx[][]; f34_1_8: Cpx[][]; f34_2_4: Cpx[][];
//!   qFractAllpass: Cpx[][][]; phiFract: Cpx[][];
//! };
//! function tables(): PsTables; // cached once
//! ```

/// What:
///     `Cpx` is the parent module's complex-number type,
///     a two-element `f32` array holding
///     `[real, imaginary]`;
///     `f32` is used because the tables feed single-precision sample
///     arithmetic.
/// Why:
///     The hybrid filter coefficients and all-pass twiddles are complex factors,
///     and the rest
///     of the PS code multiplies them with `Cpx` values,
///     so they use the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cpx } from '../ps.ts';
/// ```
use super::Cpx;

/// What:
///     `std::f64::consts::PI` is pi in double precision (`f64`),
///     the angle unit for the
///     trigonometric tables built here;
///     its siblings `std::f32::consts::PI` and a rounded
///     literal differ in precision,
///     and the extra bits keep angles accurate before casting
///     results once to `f32`.
///     `SQRT_2` is the square root of two in `f64` for the same reason.
/// Why:
///     The filter phase angles are `2 * pi * ...` and the mixing gains use `sqrt(2)` factors;
///     computing angles in `f64` avoids visible rounding in the coefficients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PI = Math.PI;
/// const SQRT_2 = Math.SQRT2;
/// ```
use std::f64::consts::{
    PI,
    SQRT_2,
};

/// What:
///     `OnceLock` is a cell written once and then read by shared reference;
///     its siblings
///     `LazyLock` (closure-based) and a plain `static` (constant initializer only) differ in
///     how the value is created,
///     and `OnceLock::get_or_init` builds this table struct lazily.
/// Why:
///     The tables take trigonometry to build and are identical for every stream,
///     so the
///     first call builds them and every later frame borrows the same `'static` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cachedTables: PsTables | undefined;
/// function tables(): PsTables { return cachedTables ??= buildTables(); }
/// ```
use std::sync::OnceLock;

/// What:
///     `PsTables` is the record of every derived PS table:
///     `pd_re_smooth` and `pd_im_smooth` are 512-entry vectors of unit-length phase factors,
///     `ha` and `hb` are mixing matrices (46 IID rows by 8 ICC columns by 4 real `f32` gains),
///     `f20_0_8`,
///     `f34_0_12`,
///     `f34_1_8` and `f34_2_4` are hybrid filter banks (one vector of
///     8-tap complex filters per output band),
///     `q_fract_allpass` holds three complex twiddles per all-pass band for the 20-band and
///     34-band modes (`[0]` and `[1]`),
///     and `phi_fract` holds one complex pre-twiddle per band for each mode.
/// Why:
///     Every frame's decorrelation and hybrid analysis reads these same values,
///     so they are
///     built once and shared by all streams through a `'static` borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PsTables = {
///   pdReSmooth: Float32Array; pdImSmooth: Float32Array;
///   ha: number[][][]; hb: number[][][];
///   f20_0_8: Cpx[][]; f34_0_12: Cpx[][]; f34_1_8: Cpx[][]; f34_2_4: Cpx[][];
///   qFractAllpass: Cpx[][][]; phiFract: Cpx[][];
/// };
/// ```
pub(super) struct PsTables {
    /// What:
    ///     `pd_re_smooth` is the real part of the smoothed phase table:
    ///     512 entries indexed
    ///     by `oldest * 64 + middle * 8 + current`,
    ///     each holding a unit-length complex
    ///     factor's real part.
    /// Why:
    ///     The phase mixer combines the last three 8-step angle indices with weights 0.25,
    ///     0.5 and 1 and reads this entry's real part as the cosine of the smoothed angle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pdReSmooth: Float32Array; // 512 entries
    /// ```
    pub(super) pd_re_smooth: Vec<f32>,
    /// What:
    ///     `pd_im_smooth` is the imaginary part of the same 512-entry smoothed phase table.
    /// Why:
    ///     Along with `pd_re_smooth` it forms the unit complex number `[re, im]` that
    ///     multiplies the mixing gains when IPD/OPD are present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pdImSmooth: Float32Array;
    /// ```
    pub(super) pd_im_smooth: Vec<f32>,
    /// What:
    ///     `ha` is the R_A mixing table:
    ///     46 rows (one per IID table index) of 8 ICC columns,
    ///     each row/column holding four `f32` gains in the order the stereo mixer reads them
    ///     (left and right mono gains,
    ///     then left and right side gains).
    /// Why:
    ///     ICC modes 0 to 2 use `ha`;
    ///     its formula makes the mono and side gains reach the
    ///     requested coherence and IID directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ha: Array<Array<[number, number, number, number]>>; // [iid][icc][4]
    /// ```
    pub(super) ha: Vec<[[f32; 4]; 8]>,
    /// What:
    ///     `hb` is the R_B mixing table of the same 46-by-8-by-4 `f32` shape for ICC modes
    ///     3 to 5,
    ///     computed through the alternative alpha/gamma angle formulas.
    /// Why:
    ///     The two ICC procedures sound different on strongly asymmetric bands,
    ///     and the
    ///     stream's ICC mode selects which table the mixer reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hb: Array<Array<[number, number, number, number]>>; // [iid][icc][4]
    /// ```
    pub(super) hb: Vec<[[f32; 4]; 8]>,
    /// What:
    ///     `f20_0_8` is the 8-output hybrid filter set for the 20-band mode's single low-band
    ///     split:
    ///     8 filters of 8 complex taps each.
    ///     Its siblings `f34_0_12`,
    ///     `f34_1_8` and `f34_2_4` serve the 34-band mode's splits
    ///     into 12,
    ///     8 and 4 outputs;
    ///     the trailing numbers are the output band counts.
    /// Why:
    ///     Hybrid analysis convolves 13 QMF slots of a low band with these filters to produce
    ///     the finer sub-subband rows the stereo parameters use.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// f20_0_8: Cpx[][]; // [outputFilter][tap]
    /// ```
    pub(super) f20_0_8: Vec<[Cpx; 8]>,
    /// What:
    ///     `f34_0_12` is the 12-output hybrid filter set for the first 34-band split.
    /// Why:
    ///     In 34-band mode the lowest QMF band is split into 12 rows,
    ///     so this filter bank
    ///     gives the 12 complex filters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// f34_0_12: Cpx[][];
    /// ```
    pub(super) f34_0_12: Vec<[Cpx; 8]>,
    /// What:
    ///     `f34_1_8` is the 8-output hybrid filter set for the second 34-band split.
    /// Why:
    ///     The next QMF band in 34-band mode is split into 8 rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// f34_1_8: Cpx[][];
    /// ```
    pub(super) f34_1_8: Vec<[Cpx; 8]>,
    /// What:
    ///     `f34_2_4` is the 4-output hybrid filter set used for each of the three remaining
    ///     low-band splits in 34-band mode.
    /// Why:
    ///     Bands three,
    ///     four and five each split into 4 rows,
    ///     sharing this one filter set
    ///     because they use the same bandwidth ratio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// f34_2_4: Cpx[][];
    /// ```
    pub(super) f34_2_4: Vec<[Cpx; 8]>,
    /// What:
    ///     `q_fract_allpass` holds one vector per band mode (`[0]` 20-band,
    ///     `[1]` 34-band) of
    ///     three complex phase twiddles per all-pass band,
    ///     one per all-pass link.
    /// Why:
    ///     Each link rotates its band's phase by `-pi * link * f_center`,
    ///     giving the
    ///     frequency-dependent delay that spreads the mono signal into a diffuse side signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// qFractAllpass: [Cpx[][], Cpx[][]]; // [mode][band][link]
    /// ```
    pub(super) q_fract_allpass: [Vec<[Cpx; 3]>; 2],
    /// What:
    ///     `phi_fract` holds one vector per band mode of one complex pre-twiddle per all-pass
    ///     band,
    ///     built with the 0.39 `gain` factor.
    /// Why:
    ///     The decorrelator multiplies every mono input by this factor before the all-pass
    ///     chain,
    ///     setting the frequency-dependent phase offset of the diffuse output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// phiFract: [Cpx[], Cpx[]]; // [mode][band]
    /// ```
    pub(super) phi_fract: [Vec<Cpx>; 2],
}

/// What:
///     `filter_for_band` builds one 8-tap complex filter for output band `q` from the
///     7-entry real prototype slice `proto` and the `bands` count.
///     Its single argument is the tuple `(q, (proto, bands))` that zipping the band indices
///     with `std::iter::repeat((proto, bands))` produces,
///     so `.map(filter_for_band)` can hand
///     it to the iterator without a closure.
///     For each prototype tap index `n`,
///     it computes the phase angle
///     `theta = 2 * pi * (q + 0.5) * (n - 6) / bands` and stores the complex weight
///     `p * [cos(theta), -sin(theta)]` at tap `n`;
///     tap 7 stays zero.
/// Why:
///     This is one row of the hybrid analysis filterbank:
///     the standard's complex modulated
///     prototype filter for band `q`.
///     Passing captured state as a zipped argument and mapping
///     the named function keeps `.map(...).collect()` as fast as the closure form while
///     satisfying `rust/avoidable-closure`.
///     A worked example:
///     with `bands = 8` and `q = 0`,
///     the centre tap `n = 6` has `theta = 0`,
///     so
///     `f[6] = [p, 0]`;
///     tap `n = 5` has `theta = -pi / 8`,
///     so
///     `f[5] = [p * 0.924, p * 0.383]` (because `-sin(-pi/8) = +0.383`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filterForBand([q, [proto, bands]]: [number, [number[], number]]): Cpx[] {
///   const f: Cpx[] = [[0, 0], /* 7 more */];
///   for (let n = 0; n < proto.length; n++) {
///     const theta = 2 * Math.PI * (q + 0.5) * (n - 6) / bands;
///     f[n] = [proto[n] * Math.cos(theta), proto[n] * -Math.sin(theta)];
///   }
///   return f;
/// }
/// ```
fn filter_for_band(input: (usize, (&[f32; 7], usize))) -> [Cpx; 8] {
    // What:     the pattern `(q, (proto, bands))` destructures the single tuple argument into
    //           the output band index `q`, the borrowed prototype slice `proto` (`&` lends the
    //           7 `f32`s) and the band count `bands`.
    // Why:      `Iterator::map` passes one argument, so the extra captured values travel inside
    //           this tuple while the function stays a named path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [q, [proto, bands]] = input;
    // ```
    let (q, (proto, bands)) = input;
    // What:     `f` is an 8-element array of zeroed complex taps `[f32; 2]`; the prototype
    //           fills taps 0 to 6 while tap 7 remains zero.
    // Why:      The hybrid filter reads 8 taps but only 7 prototype coefficients exist, so the
    //           eighth is a zero term.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const f: Cpx[] = Array.from({length: 8}, () => [0, 0]);
    // ```
    let mut f = [[0f32; 2]; 8];
    // What:     `proto.iter().enumerate()` yields `(n, &p)` pairs: `n` is the tap index and
    //           `&p` is a shared borrow of the `f32` prototype coefficient.
    // Why:      Each tap's phase and weight are computed from its index and coefficient.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let n = 0; n < proto.length; n++) {
    //   const p = proto[n];
    // ```
    for (n, &p) in proto.iter().enumerate() {
        // What:     `theta` is the tap's phase angle in radians:
        //           `2 * PI * (q as f64 + 0.5) * (n as f64 - 6.0) / bands as f64`.
        //           `as f64` widens each integer to double precision before the angle math;
        //           `PI` is the imported double-precision pi.
        // Why:      The standard's modulated filterbank for band `q` rotates tap `n` by this
        //           angle; the `- 6.0` centres the phase about the middle tap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const theta = 2 * PI * (q + 0.5) * (n - 6) / bands;
        // ```
        let theta = 2.0 * PI * (q as f64 + 0.5) * (n as f64 - 6.0) / bands as f64;
        // What:     `f[n]` is assigned `[real, imaginary]`:
        //           `(f64::from(p) * theta.cos()) as f32` and
        //           `(f64::from(p) * -theta.sin()) as f32`.
        //           `f64::from(p)` widens the `f32` coefficient to `f64`, `theta.cos()` and
        //           `theta.sin()` return `f64`, and `as f32` narrows the finished product
        //           once. The minus sign on the sine makes the complex weight
        //           `p * e^{-i theta}`.
        // Why:      That is one tap of the complex phase-rotated prototype filter the hybrid
        //           analysis applies.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // f[n] = [p * Math.cos(theta), p * -Math.sin(theta)];
        // ```
        f[n] = [
            (f64::from(p) * theta.cos()) as f32,
            (f64::from(p) * -theta.sin()) as f32,
        ];
    }
    // What:     `return f;` returns the built 8-tap filter from the function.
    // Why:      `map` collects one such array per output band into the filter vector, and this
    //           crate's `implicit_return` lint requires the explicit `return`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return f;
    // ```
    return f;
}

/// What:
///     `filters_from_proto` builds `bands` complex 8-tap filters from a 7-entry real prototype
///     slice `proto` by mapping `filter_for_band` over the band indices zipped with the
///     captured `(proto, bands)` tuple and collecting the results in band order.
/// Why:
///     The hybrid filterbank multiplies a low QMF band by these complex modulated prototype
///     filters to split it into `bands` narrower sub-subbands.
///     Mapping a named function and
///     collecting keeps the bulk conversion in the iterator form the compiler can unroll and
///     vectorize;
///     a capacity-reserved push loop was measured slower for bulk number work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filtersFromProto(proto: number[], bands: number): Cpx[][] {
///   return [...Array(bands).keys()]
///     .map(q => filterForBand([q, [proto, bands]]));
/// }
/// ```
fn filters_from_proto(
    proto: &[f32; 7],
    bands: usize,
) -> Vec<[Cpx; 8]> {
    // What:     this expression maps `0..bands` zipped with `std::iter::repeat((proto, bands))`
    //           through the named function `filter_for_band` and collects the results into a
    //           `Vec<[Cpx; 8]>`. `zip` stops at the shorter iterator (`0..bands`), `repeat`
    //           hands the same borrowed prototype and band count to every tuple, and `collect`
    //           allocates the exact-length vector itself from the iterator's size hint.
    // Why:      The named path replaces a closure with no captured-state plumbing in the hot
    //           path and keeps `.map(...).collect()` as fast as the closure form; the vector's
    //           order matches the band indices that hybrid analysis reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...Array(bands).keys()].zip(repeat([proto, bands]))
    //   .map(filterForBand).collect();
    // ```
    return (0..bands)
        .zip(std::iter::repeat((proto, bands)))
        .map(filter_for_band)
        .collect();
}

/// What:
///     `tables` returns the process-wide `PsTables` value,
///     building it on first call.
/// Why:
///     Every decoded frame reads the mixing,
///     phase,
///     hybrid and all-pass tables;
///     caching them
///     avoids repeating the trigonometric setup per stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tables(): PsTables { return cache ??= buildTables(); }
/// ```
pub(super) fn tables() -> &'static PsTables {
    // What:     `static T: OnceLock<PsTables>` is the one cell holding the tables; `OnceLock`
    //           allows safe lazy initialization of a value shared for the program's life.
    // Why:      All streams share one immutable table set rather than each allocating a copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // static const T: OnceLock<PsTables> = new OnceLock();
    // ```
    static T: OnceLock<PsTables> = OnceLock::new();
    // What:     `T.get_or_init(build_tables)` builds the tables by calling the named function
    //           if the cell is empty and returns a shared `&'static PsTables` borrow.
    // Why:      A named function instead of a closure satisfies `rust/avoidable-closure` and
    //           keeps the initialization block at module level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T.getOrInit(buildTables);
    // ```
    return T.get_or_init(build_tables);
}

/// What:
///     `build_tables` computes every entry of `PsTables`:
///     the smoothed phase factors,
///     both
///     mixing-matrix families from the IID and ICC constants,
///     the fractional all-pass and
///     pre-twiddle factors per band,
///     and the four hybrid filter banks from their prototypes.
/// Why:
///     `tables` calls this once through `OnceLock`;
///     keeping the derivation in a named function
///     separates table construction from the cache lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildTables(): PsTables { /* ... returns the record ... */ }
/// ```
fn build_tables() -> PsTables {
    // What:     `r` is `1 / sqrt(2)` (about 0.7071), the cosine and sine of 45 degrees, used
    //           to build the eight-step circle below.
    // Why:      Angle indices 1 and 3 are quarter steps (45 degrees), whose cosine and sine are
    //           both `1 / sqrt(2)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = Math.SQRT1_2;
    // ```
    let r = std::f32::consts::FRAC_1_SQRT_2;
    // What:     `ipdopd_sin` and `ipdopd_cos` are the sine and cosine of the eight phase steps
    //           0, 45, 90, 135, 180, 225, 270 and 315 degrees; step 2 is 90 degrees (`sin=1`,
    //           `cos=0`), and the negative steps mirror around the circle.
    // Why:      The bitstream stores a phase angle as a 3-bit index 0 to 7; these arrays turn
    //           that index into its unit-circle coordinates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ipdopdSin = [0, r, 1, r, 0, -r, -1, -r];
    // const ipdopdCos = [1, r, 0, -r, -1, -r, 0, r];
    // ```
    let ipdopd_sin = [0.0, r, 1.0, r, 0.0, -r, -1.0, -r];
    let ipdopd_cos = [1.0, r, 0.0, -r, -1.0, -r, 0.0, r];
    // What:     `pd_re_smooth` and `pd_im_smooth` are zeroed 512-entry `Vec<f32>` buffers that
    //           the triple loop below fills; `vec![0f32; 512]` creates a growable vector of
    //           512 zeroed 32-bit floats.
    // Why:      Each combination of three 8-step indices gets one normalized complex factor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pdReSmooth = new Float32Array(512);
    // const pdImSmooth = new Float32Array(512);
    // ```
    let mut pd_re_smooth = vec![0f32; 512];
    let mut pd_im_smooth = vec![0f32; 512];
    // What:     the three nested `for` loops run `pd0`, `pd1` and `pd2` over the eight phase
    //           steps, visiting every combination of the oldest, middle and current angle.
    // Why:      The smoothing history has three weighted angles; all 8 * 8 * 8 = 512
    //           combinations are tabulated so a frame lookup is one array index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let pd0 = 0; pd0 < 8; pd0++)
    //   for (let pd1 = 0; pd1 < 8; pd1++)
    //     for (let pd2 = 0; pd2 < 8; pd2++) {
    // ```
    for pd0 in 0..8 {
        for pd1 in 0..8 {
            for pd2 in 0..8 {
                // What:     `re` is the weighted real sum `0.25 * cos(pd0) + 0.5 * cos(pd1) +
                //           cos(pd2)`; the weights 0.25, 0.5 and 1 favour the current angle
                //           (pd2) and remember two older angles more faintly. `im` is the same
                //           weighted sum of the sines.
                // Why:      Averaging three unit vectors and re-normalizing gives a smoothed
                //           angle that moves smoothly toward each new parameter instead of
                //           jumping.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const re = 0.25 * ipdopdCos[pd0] + 0.5 * ipdopdCos[pd1] + ipdopdCos[pd2];
                // const im = 0.25 * ipdopdSin[pd0] + 0.5 * ipdopdSin[pd1] + ipdopdSin[pd2];
                // ```
                let re: f32 = 0.25 * ipdopd_cos[pd0] + 0.5 * ipdopd_cos[pd1] + ipdopd_cos[pd2];
                let im: f32 = 0.25 * ipdopd_sin[pd0] + 0.5 * ipdopd_sin[pd1] + ipdopd_sin[pd2];
                // What:     `mag` is `1.0 / hypot(im, re)` in double precision: `hypot` returns
                //           the vector length `sqrt(re^2 + im^2)` without overflow, and the
                //           reciprocal scales the vector back to unit length.
                // Why:      Weighted sums shorten the vector; dividing by its length preserves
                //           the smoothed phase while keeping the rotation's gain exactly one.
                //     A worked example:
                //     pd0 = 0, pd1 = 0 and pd2 = 2 give
                //     `re = 0.25*1 + 0.5*1 + 1*0 = 0.75`, `im = 0.25*0 + 0.5*0 + 1*1 = 1`,
                //     `mag = 1 / 1.25 = 0.8`, so the table stores
                //     `re * mag = 0.6` and `im * mag = 0.8`, the unit vector at 53.13 degrees.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const mag = 1 / Math.hypot(im, re);
                // ```
                let mag = 1.0 / f64::from(im).hypot(f64::from(re));
                // What:     the two assignments store the normalized real and imaginary parts at
                //           index `pd0 * 64 + pd1 * 8 + pd2`, packing three 3-bit indices into
                //           one base-8 number. `f64::from` widens for the multiply and `as f32`
                //           narrows each stored result.
                // Why:      The stereo mixer combines its two stored history values with the new
                //           angle to form exactly this three-index number and reads this entry.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pdReSmooth[pd0 * 64 + pd1 * 8 + pd2] = re * mag;
                // pdImSmooth[pd0 * 64 + pd1 * 8 + pd2] = im * mag;
                // ```
                pd_re_smooth[pd0 * 64 + pd1 * 8 + pd2] = (f64::from(re) * mag) as f32;
                pd_im_smooth[pd0 * 64 + pd1 * 8 + pd2] = (f64::from(im) * mag) as f32;
            }
        }
    }
    // What:     `iid_par_dequant` is the 46-entry table of amplitude gains `c` for every IID
    //           table row: entries 0 to 14 belong to the coarse quantization (c from 0.0562 to
    //           17.78), entries 15 to 45 to the fine quantization (c from 0.00316 to 316.23).
    //           `f32` matches the precision of the mixing arithmetic and the standard's printed
    //           values; its sibling `f64` would double the table and change the rounded gains.
    // Why:
    //     The bitstream sends an IID index; this table turns it into the amplitude ratio `c`
    //     between left and right that the mixing formulas use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const iidParDequant: number[] = [0.056234132, /* ... */, 316.22775];
    // ```
    let iid_par_dequant: [f32; 46] = [
        0.056_234_132,
        0.125_892_53,
        0.199_526_24,
        0.316_227_76,
        0.446_683_6,
        0.630_957_37,
        0.794_328_2,
        1.0,
        1.258_925_4,
        1.584_893_2,
        2.238_721_1,
        3.162_277_7,
        5.011_872_3,
        7.943_282,
        17.782_795,
        0.003_162_277_6,
        0.005_623_413_2,
        0.01,
        0.017_782_794,
        0.031_622_775,
        0.056_234_132,
        0.079_432_82,
        0.112_201_85,
        0.158_489_32,
        0.223_872_11,
        0.316_227_76,
        0.398_107_17,
        0.501_187_2,
        0.630_957_37,
        0.794_328_2,
        1.0,
        1.258_925_4,
        1.584_893_2,
        1.995_262_3,
        2.511_886_4,
        3.162_277_7,
        4.466_836,
        6.309_573_7,
        8.912_509,
        12.589_254,
        17.782_795,
        31.622_776,
        56.234_13,
        100.0,
        177.827_94,
        316.227_75,
    ];
    // What:     `icc_invq` is the eight coherence values `rho` for ICC indices 0 to 7:
    //           1.0 (identical), 0.937, 0.84118, 0.60092, 0.36764, 0.0 (unrelated),
    //           -0.589 and -1.0 (anti-phase); `f32` holds the standard's values.
    // Why:
    //     The mixing matrices need the coherence each ICC index stands for; negative values
    //     describe sides that move opposite to each other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const iccInvq = [1, 0.937, 0.84118, 0.60092, 0.36764, 0, -0.589, -1];
    // ```
    let icc_invq: [f32; 8] = [1.0, 0.937, 0.84118, 0.60092, 0.36764, 0.0, -0.589, -1.0];
    // What:     `acos_icc_invq` is the arccosine of each `icc_invq` value in radians, indexed
    //           the same way: index 4 gives `acos(0.36764) = 1.1943263`, index 5 gives
    //           `pi / 2` because `acos(0) = pi/2`, and index 7 gives `pi` because
    //           `acos(-1) = pi`.
    // Why:
    //     Procedure R_A takes half of this angle to build the 45-degree-spread mixing gains;
    //     storing the arccosines saves eight calls per table construction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acosIccInvq = [0, 0.35685527, 0.57133466, 0.9261447, 1.1943263,
    //   Math.PI / 2, 2.200617, Math.PI];
    // ```
    let acos_icc_invq: [f32; 8] = [
        0.0,
        0.35685527,
        0.57133466,
        0.926_144_7,
        1.1943263,
        std::f32::consts::FRAC_PI_2,
        2.200_617,
        std::f32::consts::PI,
    ];
    // What:     `ha` and `hb` are the zeroed mixing tables: 46 rows, each 8 columns, each
    //           column four `f32` gains. `vec![[[0f32; 4]; 8]; 46]` repeats a fixed 8-by-4
    //           array 46 times into a growable vector.
    // Why:      The two loops below fill every IID/ICC cell with its computed matrix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ha = zeroMixTable(46, 8, 4);
    // const hb = zeroMixTable(46, 8, 4);
    // ```
    let mut ha = vec![[[0f32; 4]; 8]; 46];
    let mut hb = vec![[[0f32; 4]; 8]; 46];
    // What:     `for iid in 0..46` walks every IID table row; `for icc in 0..8` inside walks
    //           every coherence column.
    // Why:      Each pair of indices gets its four gains in both mixing procedures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let iid = 0; iid < 46; iid++) {
    //   for (let icc = 0; icc < 8; icc++) {
    // ```
    for iid in 0..46 {
        // What:     `c` is the amplitude ratio for this IID row, read from the dequant table.
        // Why:      Both procedures scale their gains by `c` so one side is louder by that ratio.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const c = iidParDequant[iid];
        // ```
        let c = iid_par_dequant[iid];
        // What:     `c1` and `c2` are the base power-normalized gains:
        //           `c1 = sqrt(2) / sqrt(1 + c * c)` and `c2 = c * c1`.
        //           Squaring them gives `c1^2 + c2^2 = 2`, so the pair's squared gains sum to 2,
        //           the same total power as the one mono channel before splitting.
        //           `SQRT_2` is the imported double-precision square root of 2; the arithmetic
        //           runs in `f32` and the result is an `f32`.
        // Why:
        //     These are the two channel gains for equal-coherence mixing; `c` sets their ratio
        //     and the normalization keeps total power constant.
        //     A worked example:
        //     for `c = 1` (IID 0), `c1 = sqrt(2) / sqrt(2) = 1` and `c2 = 1`;
        //     for `c = 2.2387`, `c1 = 0.5768` and `c2 = 1.2912`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const c1 = Math.SQRT2 / Math.sqrt(1 + c * c);
        // const c2 = c * c1;
        // ```
        let c1 = std::f32::consts::SQRT_2 / (1.0 + c * c).sqrt();
        let c2 = c * c1;
        // What:     `for icc in 0..8` walks the eight coherence columns of the current IID row.
        // Why:      The cell `[iid][icc]` holds the four gains the mixer uses when a band has
        //           that IID and ICC index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let icc = 0; icc < 8; icc++) {
        // ```
        for icc in 0..8 {
            // What:     `alpha` is half the arccosine of the coherence: `0.5 * acos_icc_invq[icc]`.
            //           For ICC 0 (`rho = 1`) `alpha = 0`; for ICC 7 (`rho = -1`) `alpha = pi/2`.
            // Why:
            //     Procedure R_A spreads the mono and side gains by this angle so their squared
            //     difference equals the coherence and their sum stays one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Mixing procedure R_A (ICC modes 0-2).
            // const alpha = 0.5 * acosIccInvq[icc];
            // ```
            let alpha = 0.5f32 * acos_icc_invq[icc];
            // What:     `beta` tilts the two channels' angles by
            //           `alpha * (c1 - c2) * (1 / sqrt(2))`: zero when the channels are equally
            //           loud (`c1 == c2`), and nonzero when IID makes one side louder.
            // Why:
            //     With unequal loudness the coherence target needs the mono and side taps rotated
            //     slightly so the louder side gets the right amount of similarity.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const beta = alpha * (c1 - c2) * Math.SQRT1_2;
            // ```
            let beta = alpha * (c1 - c2) * std::f32::consts::FRAC_1_SQRT_2;
            // What:     `ha[iid][icc]` stores the four R_A gains in the order the mixer reads:
            //           `c2 * cos(beta + alpha)` (left mono), `c1 * cos(beta - alpha)`
            //           (right mono), `c2 * sin(beta + alpha)` (left side) and
            //           `c1 * sin(beta - alpha)` (right side).
            // Why:      Those four numbers are the 2x2 matrix that produces the asked-for
            //           loudness difference and coherence from the mono and decorrelated side
            //           inputs; for `c = 1` (`beta = 0`) they reduce to
            //           `[cos(alpha), cos(alpha), sin(alpha), -sin(alpha)]`, and at
            //           `alpha = pi/2` (`rho = -1`) to `[0, 0, 1, -1]`, two opposite sides.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ha[iid][icc] = [
            //   c2 * Math.cos(beta + alpha), c1 * Math.cos(beta - alpha),
            //   c2 * Math.sin(beta + alpha), c1 * Math.sin(beta - alpha),
            // ];
            // ```
            ha[iid][icc] = [
                c2 * (beta + alpha).cos(),
                c1 * (beta - alpha).cos(),
                c2 * (beta + alpha).sin(),
                c1 * (beta - alpha).sin(),
            ];
            // What:     `rho` is the coherence for this ICC column, floored at 0.05 by `.max` so
            //           the R_B square roots and divisions below cannot see zero or a negative
            //           value. `icc_invq[icc].max(0.05)` is `f32::max`.
            // Why:      Procedure R_B's intermediate `mu` and `gamma` are undefined for
            //           non-positive coherence, so the standard clamps the input there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Mixing procedure R_B (ICC modes 3-5).
            // const rho = Math.max(iccInvq[icc], 0.05);
            // ```
            let rho = icc_invq[icc].max(0.05);
            // What:     `alpha_b` is `0.5 * atan2(2 * c * rho, c * c - 1)`, the angle of the
            //           R_B channel rotation; `atan2(y, x)` takes the two components separately
            //           so it gives the full quadrant.
            // Why:      R_B's matrix rotates the mono/side pair by this angle to meet the
            //           coherence and loudness targets through a different parametrization from
            //           R_A. The `mut` allows the negative-angle fix below to reassign it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let alphaB = 0.5 * Math.atan2(2 * c * rho, c * c - 1);
            // ```
            let mut alpha_b = 0.5f32 * (2.0 * c * rho).atan2(c * c - 1.0);
            // What:     `mu_base` is `c + 1 / c`, the sum of the amplitude ratio and its
            //           reciprocal.
            // Why:
            //     It appears squared in the next formula, normalizing the coherence deficit
            //     `4 * rho^2 - 4` by the loudness asymmetry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const muBase = c + 1 / c;
            // ```
            let mu_base = c + 1.0 / c;
            // What:     `mu` is `sqrt(1 + (4 * rho * rho - 4) / (mu_base * mu_base))`: one when
            //           `rho = 1`, smaller for less coherent sides.
            // Why:
            //     `mu` is the magnitude ratio R_B uses to derive its second rotation `gamma`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const mu = Math.sqrt(1 + (4 * rho * rho - 4) / (muBase * muBase));
            // ```
            let mu = (1.0 + (4.0 * rho * rho - 4.0) / (mu_base * mu_base)).sqrt();
            // What:     `gamma` is `atan(sqrt((1 - mu) / (1 + mu)))`, an angle from 0 (`mu = 1`)
            //           toward `pi/4` as `mu` falls toward 0.
            // Why:
            //     `gamma` sets how much of R_B's output is the side signal versus the mono
            //     signal; the `atan` of the square root keeps the result in the first quadrant.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const gamma = Math.atan(Math.sqrt((1 - mu) / (1 + mu)));
            // ```
            let gamma = ((1.0 - mu) / (1.0 + mu)).sqrt().atan();
            // What:     the `if alpha_b < 0.0` branch adds `PI / 2.0` to a negative angle,
            //           widening it to `f64` for the addition and narrowing back to `f32` with
            //           `as`. Rust's `f32::atan2` can return a negative angle for a negative
            //           x-component, and the standard moves that angle into the positive range.
            // Why:      The cosine and sine below need the non-negative quadrant angle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (alphaB < 0) alphaB = alphaB + Math.PI / 2;
            // ```
            if alpha_b < 0.0 {
                alpha_b = (f64::from(alpha_b) + PI / 2.0) as f32;
            }
            // What:     `ac`, `as_`, `gc` and `gs` are the double-precision cosine and sine of
            //           `alpha_b` and `gamma`. The names follow the code's own abbreviations:
            //           `a` for alpha_b and `g` for gamma, `c` for cosine and `s` for sine.
            //           `f64::from` widens the `f32` angles before the calls and the tuple
            //           destructuring binds four names at once.
            // Why:      The R_B matrix is a product of the two rotations; computing the four
            //           trigonometric values in `f64` once avoids repeated calls in the array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ac = Math.cos(alphaB), as = Math.sin(alphaB);
            // const gc = Math.cos(gamma), gs = Math.sin(gamma);
            // ```
            let (ac, as_, gc, gs) = (
                f64::from(alpha_b.cos()),
                f64::from(alpha_b.sin()),
                f64::from(gamma.cos()),
                f64::from(gamma.sin()),
            );
            // What:     `hb[iid][icc]` stores the four R_B gains:
            //           `sqrt(2) * ac * gc`, `sqrt(2) * as_ * gc`, `-sqrt(2) * as_ * gs` and
            //           `sqrt(2) * ac * gs`, each narrowed to `f32`.
            // Why:      The product of the alpha_b and gamma rotations gives the alternative
            //           2x2 matrix for ICC modes 3 to 5; `SQRT_2` normalizes total power the same
            //           way the R_A gains sum to 2.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hb[iid][icc] = [
            //   Math.SQRT2 * ac * gc, Math.SQRT2 * as * gc,
            //   -Math.SQRT2 * as * gs, Math.SQRT2 * ac * gs,
            // ];
            // ```
            hb[iid][icc] = [
                (SQRT_2 * ac * gc) as f32,
                (SQRT_2 * as_ * gc) as f32,
                (-SQRT_2 * as_ * gs) as f32,
                (SQRT_2 * ac * gs) as f32,
            ];
        }
    }
    // What:     `f_center_20` lists the centre-frequency numerators for the 30 all-pass bands
    //           of the 20-band mode: 10 values in the array, multiplied later by 0.125 to give
    //           centres from -0.375 to 2.75; the remaining 20 bands use the fallback formula.
    //           `f_center_34` lists 32 numerators for the 50 all-pass bands of the 34-band
    //           mode, divided later by 24.0. Both arrays are `i8` because the values fit in a
    //           signed byte (sibling `f32` would be larger for no gain).
    // Why:
    //     Each all-pass band's delay depends on its centre frequency; these tables give the
    //     standard's centre values for the low bands, with the fallback covering the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fCenter20: number[] = [-3, -1, 1, 3, 5, 7, 10, 14, 18, 22];
    // const fCenter34: number[] = [2, 6, 10, 14, /* ... 28 more */];
    // ```
    let f_center_20: [i8; 10] = [-3, -1, 1, 3, 5, 7, 10, 14, 18, 22];
    let f_center_34: [i8; 32] = [
        2, 6, 10, 14, 18, 22, 26, 30, 34, -10, -6, -2, 51, 57, 15, 21, 27, 33, 39, 45, 54, 66, 78,
        42, 102, 66, 78, 90, 102, 114, 126, 90,
    ];
    // What:     `links` holds the three all-pass chain coefficients 0.43, 0.75 and 0.347, one
    //           per filter link, and `gain` is the 0.39 pre-twiddle factor.
    //           Both are `f32` because they multiply the `f32` signal path.
    // Why:
    //     Each link's coefficient sets the phase slope across frequency, so together the three
    //     links make a frequency-dependent delay that spreads the side signal; `gain` sets the
    //     pre-rotation's steepness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const links: number[] = [0.43, 0.75, 0.347];
    // const gain = 0.39;
    // ```
    let links: [f32; 3] = [0.43, 0.75, 0.347];
    let gain = 0.39f32;
    // What:     `q_fract_allpass` and `phi_fract` are pairs of initially empty vectors, one
    //           for each band mode (20 and 34). `[Vec::new(), Vec::new()]` creates two empty
    //           growable vectors; `Vec::new()` is the empty constructor with no allocation.
    // Why:
    //     The loops below push one entry per band into each mode's vector; starting empty lets
    //     the vector grow to the exact standard band count (30 or 50).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const qFractAllpass = [[], []];
    // const phiFract = [[], []];
    // ```
    let mut q_fract_allpass = [Vec::new(), Vec::new()];
    let mut phi_fract = [Vec::new(), Vec::new()];
    // What:     the outer loop walks `(is34, (n, base))` pairs:
    //           mode index 0 gets 30 bands with base 6.5, mode index 1 gets 50 bands with base
    //           26.5. `into_iter()` turns the two-pair array into an iterator, `.enumerate()`
    //           yields `(mode, pair)` where `mode` is 0 or 1 and `pair` is destructured into
    //           `n` and `base`.
    // Why:
    //     The two band modes share the same per-band formula but differ in band count and the
    //     fallback centre offset; looping over both keeps the twiddles identical in form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [is34, [n, base]] of [[30, 6.5], [50, 26.5]].entries()) {
    // ```
    for (is34, (n, base)) in [(30usize, 6.5f32), (50, 26.5)].into_iter().enumerate() {
        // What:     `for k in 0..n` visits each all-pass band index of the mode.
        // Why:      Each band has its own centre frequency and therefore its own twiddles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < n; k++) {
        // ```
        for k in 0..n {
            // What:     `f_center` is the band's centre frequency in the standard's unit:
            //           in 20-band mode it comes from `f_center_20[k] * 0.125` when present,
            //           in 34-band mode from `f_center_34[k] / 24.0` when present, and beyond
            //           the table it is `k - base` (a linear continuation).
            //           The `if is34 == 0` chooses the table; the two `match` expressions turn
            //           `Option<&i8>` into a number without a closure, using `Some(&v)` to copy
            //           the borrowed value out and `None` for the linear fallback.
            // Why:
            //     Centre frequency sets how much phase each all-pass link turns at this band;
            //     the low bands use the standard's hand-chosen centres and the higher ones a
            //     uniform spacing.
            //     A worked example:
            //     in 20-band mode k = 0 has `f_center_20[0] = -3`, so `f_center = -3 * 0.125 =
            //     -0.375`; in 34-band mode k = 0 gives `2 / 24 = 0.0833`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fCenter = is34 === 0
            //   ? (fCenter20[k] !== undefined ? fCenter20[k] * 0.125 : k - base)
            //   : (fCenter34[k] !== undefined ? fCenter34[k] / 24 : k - base);
            // ```
            let f_center = if is34 == 0 {
                match f_center_20.get(k) {
                    Some(&v) => f64::from(v) * 0.125,
                    None => k as f64 - f64::from(base),
                }
            } else {
                match f_center_34.get(k) {
                    Some(&v) => f64::from(v) / 24.0,
                    None => k as f64 - f64::from(base),
                }
            };
            // What:     `q` is a 3-element array of zeroed complex numbers, one twiddle per
            //           all-pass link.
            // Why:      The decorrelator reads one twiddle per link to rotate the feedback.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const q: Cpx[] = Array.from({length: 3}, () => [0, 0]);
            // ```
            let mut q = [[0f32; 2]; 3];
            // What:     `links.iter().enumerate()` yields `(m, &l)`: `m` is the link index and
            //           `&l` borrows its coefficient.
            // Why:      Each link has its own coefficient and thus its own phase angle per band.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let m = 0; m < links.length; m++) {
            //   const l = links[m];
            // ```
            for (m, &l) in links.iter().enumerate() {
                // What:     `theta` is `-PI * l * f_center`, the negative phase angle for this
                //           link at this band's centre frequency; `PI` is the double-precision
                //           pi and `f64::from` widens the `f32` inputs.
                // Why:      Multiplying by `f_center` makes the delay frequency-dependent, which
                //           is what turns a plain delay into a decorrelating all-pass filter.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const theta = -PI * l * fCenter;
                // ```
                let theta = -PI * f64::from(l) * f_center;
                // What:     `q[m]` stores the complex unit twiddle `[cos(theta), sin(theta)]`,
                //           each parsed to `f32` with `as f32`.
                // Why:      The all-pass chain multiplies its feedback by this unit vector to
                //           rotate phase without changing magnitude.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // q[m] = [Math.cos(theta), Math.sin(theta)];
                // ```
                q[m] = [theta.cos() as f32, theta.sin() as f32];
            }
            // What:     `q_fract_allpass[is34].push(q)` appends this band's three-link twiddle
            //           array to the current mode's list.
            // Why:      Bands are indexed by their position in this list when decorrelation runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // qFractAllpass[is34].push(q);
            // ```
            q_fract_allpass[is34].push(q);
            // What:     `theta` is recomputed as `-PI * gain * f_center` for the pre-twiddle,
            //           widening `gain` to `f64` for the product.
            // Why:      The decorrelator multiplies every input by this factor before the
            //           all-pass links, adding a gentler frequency-dependent phase rotation
            //           (`gain` 0.39 is smaller than every link coefficient).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const theta = -PI * gain * fCenter;
            // ```
            let theta = -PI * f64::from(gain) * f_center;
            // What:     `phi_fract[is34].push([cos(theta), sin(theta)])` appends the band's
            //           pre-twiddle as an `f32` complex pair.
            // Why:      The decorrelator reads one pre-twiddle per band before the link chain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // phiFract[is34].push([Math.cos(theta), Math.sin(theta)]);
            // ```
            phi_fract[is34].push([theta.cos() as f32, theta.sin() as f32]);
        }
    }
    // What:     `return PsTables { ... }` builds the finished table record, passing the two
    //           phase vectors and the two matrix tables by name, and calling
    //           `filters_from_proto` with each of the four prototype coefficient arrays and its
    //           output band count.
    // Why:      The caller receives one value holding every precomputed table, ready behind the
    //           shared cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   pdReSmooth, pdImSmooth, ha, hb,
    //   f20_0_8: filtersFromProto([...], 8),
    //   f34_0_12: filtersFromProto([...], 12),
    //   f34_1_8: filtersFromProto([...], 8),
    //   f34_2_4: filtersFromProto([...], 4),
    //   qFractAllpass, phiFract,
    // };
    // ```
    return PsTables {
        // What:     `pd_re_smooth` and `pd_im_smooth` pass the two smoothed phase vectors
        //           computed above into the record.
        // Why:      The stereo mixer reads them when IPD/OPD are on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pdReSmooth, pdImSmooth,
        // ```
        pd_re_smooth,
        pd_im_smooth,
        // What:     `ha` and `hb` pass the two mixing matrix tables into the record.
        // Why:      The mixer chooses one by the stream's ICC mode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ha, hb,
        // ```
        ha,
        hb,
        // What:     `f20_0_8` builds the 8-filter hybrid bank for 20-band mode from its seven
        //           prototype weights (values from 0.00746 to 0.125).
        // Why:      The 20-band mode's single low-band split uses this bank.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // f20_0_8: filtersFromProto([0.0074608293, /* ... 5 more */, 0.125], 8),
        // ```
        f20_0_8: filters_from_proto(
            &[
                0.007_460_829_3,
                0.022_704_21,
                0.045_468_66,
                0.072_661_14,
                0.098_851_085,
                0.117_937_1,
                0.125,
            ],
            8,
        ),
        // What:     `f34_0_12` builds the 12-filter hybrid bank for the first 34-band split
        //           from its seven prototype weights (0.0408 to 0.0833).
        // Why:      The lowest 34-band QMF band splits into 12 rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // f34_0_12: filtersFromProto([0.0408118, /* ... 5 more */, 0.083333336], 12),
        // ```
        f34_0_12: filters_from_proto(
            &[
                0.040_811_8,
                0.038_128_11,
                0.051_449_083,
                0.063_998_31,
                0.074_283_14,
                0.081_003_48,
                0.083_333_336,
            ],
            12,
        ),
        // What:     `f34_1_8` builds the 8-filter hybrid bank for the second 34-band split
        //           from its seven prototype weights (0.0157 to 0.125).
        // Why:      The second 34-band QMF band splits into 8 rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // f34_1_8: filtersFromProto([0.015656756, /* ... 5 more */, 0.125], 8),
        // ```
        f34_1_8: filters_from_proto(
            &[
                0.015_656_756,
                0.037_527_163,
                0.054_178_912,
                0.084_170_44,
                0.103_073_44,
                0.122_224_525,
                0.125,
            ],
            8,
        ),
        // What:     `f34_2_4` builds the 4-filter hybrid bank shared by the last three 34-band
        //           splits from its seven prototype weights (-0.0591 to 0.25).
        // Why:      Each of those three bands splits into 4 rows using the same filter shapes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // f34_2_4: filtersFromProto([-0.059082113, /* ... 5 more */, 0.25], 4),
        // ```
        f34_2_4: filters_from_proto(
            &[
                -0.059_082_113,
                -0.048_714_984,
                0.0,
                0.077_787_24,
                0.164_863_04,
                0.232_798_56,
                0.25,
            ],
            4,
        ),
        // What:     `q_fract_allpass` and `phi_fract` pass the per-mode all-pass twiddle lists
        //           into the record.
        // Why:      The decorrelator reads them per band per mode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // qFractAllpass, phiFract,
        // ```
        q_fract_allpass,
        phi_fract,
    };
}
