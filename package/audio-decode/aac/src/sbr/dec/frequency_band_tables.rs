//! What:
//!     Building the SBR frequency band tables from the header's spectrum parameters:
//!     `lrintf` rounds a float to the nearest integer with ties to even,
//!     `make_bands` turns a start and stop QMF band into `num_bands` geometrically spaced widths,
//!     `make_f_master` builds the master border table `f_master` (and the three `k` borders)
//!     either linearly (`freq_scale == 0`) or logarithmically (with an optional second region),
//!     `make_f_derived` derives the high-resolution, low-resolution, noise and limiter tables
//!     and the crossover `kx` and high width `m` from the master table,
//!     and `sbr_reset` runs both builders and turns SBR off if either fails.
//!     A worked example in numbers:
//!     `make_bands(10, 40, 4)` computes the ratio `(40/10)^(1/4) = √2` and rounds the products
//!     10 → 14.14 → 20.0 → 28.28 to borders giving widths `[4, 6, 8, 12]`, which sum to the 30-band span;
//!     with `k2 = 26`, `k0 = 10`, `dk = 2` the linear branch sets `n_master = ((16 + 2) >> 2) << 1
//!     = 8`, fills eight widths of 2 and prefix-sums them into borders `10, 12, 14, ..., 26`;
//!     with `n[1] = 5` high bands the low-resolution table takes every second high border
//!     (`odd = 1`: borders 1, 3 and 5), giving `n[0] = 3` bands.
//! Why:
//!     Every coded envelope, noise and patch index in the payload counts bands of these tables;
//!     building them once per header from the start and stop frequency is what lets the per-frame
//!     payload stay only indices.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function lrintf(x: number): number;
//! function makeBands(start: number, stop: number, numBands: number): number[];
//! function makeFMaster(self: SbrChannelState): boolean;
//! function makeFDerived(self: SbrChannelState): boolean;
//! function sbrReset(self: SbrChannelState): void;
//! ```

/// What:
///     `SBR_OFFSET` is the standard's start-frequency offset table from `../tables/start_frequency_offsets.rs`:
///     six rows (one per sample-rate family) of start-band offsets indexed by the header's 4-bit `start_freq` code,
///     giving the master band where the high band starts.
///     Its siblings are the window table and Huffman books in `tables.rs`,
///     which hold numeric constants of other stages.
/// Why:
///     The header sends only a 4-bit code for the start frequency;
///     this table turns the code into a QMF band offset,
///     and different sample rates need different offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SBR_OFFSET } from '../tables/start_frequency_offsets.ts';
/// ```
use super::super::tables::SBR_OFFSET;

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose band tables these functions fill.
/// Why:
///     The tables live on the element state because both channels and every frame reuse them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `lrintf` rounds a 32-bit float to the nearest signed 32-bit integer with ties to even,
///     and returns it as `i32` (signed 32-bit integer,
///     siblings `i64`,
///     `usize`,
///     `u32`).
///     `f32` is a 32-bit float (siblings `f64`).
///     `x.round_ties_even()` rounds to the nearest whole float,
///     rounding a value exactly halfway between two integers toward the even one;
///     `as i32` narrows it to an integer.
/// Why:
///     The standard's formulas call C's `lrintf`,
///     whose round-half-to-even rule makes the band borders reproducible across platforms;
///     this function keeps the same rounding at every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lrintf(x: number): number {
///   return Math.round(x); // IEEE round-half-to-even, as Math.round is round-half-up in JS;
///                         // a real port would use the nearest-even rule explicitly
/// }
/// ```
fn lrintf(x: f32) -> i32 {
    // What:     Calls the float method `round_ties_even` and casts the whole float to `i32`.
    //           `x` is the float to round; `return` hands the integer back.
    // Why:      Band counts and borders are integers; the header arithmetic starts from floats.
    // Gotcha:   `as i32` truncates toward zero after rounding and can wrap for values outside
    //           the `i32` range (siblings `i64` and `f64` would hold wider values); the inputs are
    //           QMF band indices bounded by about 64, far inside `i32`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.round(x);
    // ```
    return x.round_ties_even() as i32;
}

/// What:
///     `make_bands` builds `num_bands` band widths from `start` to `stop`:
///     the ratio `base = (stop / start)^(1 / num_bands)` is the geometric step between band borders;
///     starting from `prod = start`,
///     each of the first `num_bands - 1` bands records the rounded border difference `present - previous`,
///     and the last band takes whatever remains to reach `stop`.
///     It returns a `Vec<i32>` (heap-allocated growable array of signed 32-bit integers;
///     siblings a fixed `[i32; N]` and a slice `&[i32]`) because the band count comes from the header and
///     is known only at run time.
/// Why:
///     The logarithmic band spacing of the standard makes narrow bands at low frequencies and
///     wide ones at high frequencies;
///     this helper builds one region's widths for the master table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeBands(start: number, stop: number, numBands: number): number[] {
///   const bands = new Array(numBands).fill(0);
///   const base = (stop / start) ** (1 / numBands);
///   let prod = start, previous = start;
///   for (let b = 0; b < numBands - 1; b++) {
///     prod *= base;
///     const present = lrintf(prod);
///     bands[b] = present - previous;
///     previous = present;
///   }
///   bands[numBands - 1] = stop - previous;
///   return bands;
/// }
/// ```
fn make_bands(
    start: i32,
    stop: i32,
    num_bands: usize,
) -> Vec<i32> {
    // What:     `bands` is a `Vec<i32>` of `num_bands` zeros made by `vec![0i32; num_bands]`;
    //           the loop below fills the first `num_bands - 1` entries and the last entry is set
    //           after the loop.
    // Why:      The caller receives each band's width, which it later sorts or prefix-sums.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bands = new Array(numBands).fill(0);
    // ```
    let mut bands = vec![0i32; num_bands];
    // What:     `base` is the geometric step `(stop / start)^(1 / num_bands)` as a float:
    //           `stop as f32 / start as f32` widens both integers to float for the division,
    //           and `.powf(1.0 / num_bands as f32)` raises to the reciprocal power.
    // Why:      Multiplying the running border by the same ratio places the bands evenly on a
    //           logarithmic frequency axis.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Math.pow(stop / start, 1 / numBands);
    // ```
    let base = (stop as f32 / start as f32).powf(1.0 / num_bands as f32);
    // What:     `prod` is the running float border, starting at `start`;
    //           `previous` is the last rounded integer border, also starting at `start`.
    //           Both are `f32`/`i32` locals.
    // Why:      The loop multiplies `prod` by `base` and rounds it to get the next integer border;
    //           `previous` supplies the width difference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let prod = start, previous = start;
    // ```
    let mut prod = start as f32;
    let mut previous = start;
    // What:     `bands.iter_mut().take(num_bands - 1)` walks every band width except the last with
    //           a mutable reference `b`; the last band is computed after the loop so the widths
    //           always add up to exactly `stop - start`.
    // Why:      Rounding the intermediate borders can leave a remainder; giving it to the last band
    //           keeps the table's total span exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < numBands - 1; index++) {
    // ```
    for b in bands.iter_mut().take(num_bands - 1) {
        // What:     `prod *= base` advances the float border by one geometric step.
        // Why:      Each band's end is the previous end times the constant ratio.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // prod *= base;
        // ```
        prod *= base;
        // What:     `present` is the rounded border of this band's far edge, from `lrintf(prod)`.
        // Why:      The band width is the difference between two successive rounded borders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const present = lrintf(prod);
        // ```
        let present = lrintf(prod);
        // What:     `*b = present - previous` writes the width into the band slot and
        //           `previous = present` makes this border the previous one for the next band.
        //           `*b` writes through the mutable reference from the iterator.
        // Why:      Each output value is a width, not an absolute border; callers prefix-sum widths
        //           into borders when needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bands[index] = present - previous;
        // previous = present;
        // ```
        *b = present - previous;
        previous = present;
    }
    // What:     `bands[num_bands - 1] = stop - previous` gives the last band all remaining width.
    // Why:      The widths then sum exactly to `stop - start` even after rounding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bands[numBands - 1] = stop - previous;
    // ```
    bands[num_bands - 1] = stop - previous;
    // What:     `return bands` hands the finished width vector to the caller.
    // Why:      The caller sorts it or prefix-sums it into a border table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bands;
    // ```
    return bands;
}

/// What:
///     `SbrChannelState` has three methods here:
///     `make_f_master`,
///     `make_f_derived` and `sbr_reset`,
///     the header-time builders of the band tables and the reset that runs them.
/// Why:
///     They form the SBR reset path:
///     a new or changed spectrum calls `sbr_reset`,
///     which asks these builders for valid tables or turns SBR off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with makeFMaster, makeFDerived, sbrReset
/// ```
impl SbrChannelState {
    /// What:
    ///     `make_f_master` builds `k[0]`,
    ///     `k[2]`,
    ///     optionally `k[1]`,
    ///     `f_master` and `n_master` from the header's `Spectrum` and the SBR sample rate:
    ///     it rejects rates not in its six-row table,
    ///     computes the minimum start and stop band counts `start_min` and `stop_min` from a frequency `temp` (3000,
    ///     4000 or 5000 Hz depending on rate),
    ///     adds the standard's start offset to get `k0`,
    ///     gets `k2` from `stop_freq` (a spacing table for codes 0 to 13,
    ///     `2*k0` for 14,
    ///     `3*k0`
    ///     for 15),
    ///     capped at 64,
    ///     checks the high span against the rate's maximum and that `k0` is positive,
    ///     then fills `f_master` either linearly or logarithmically.
    ///     It returns `false` when any header value is out of range (the caller then turns SBR off).
    ///     `&mut self` lets it write the tables.
    /// Why:
    ///     The master table is the border grid the high and low tables come from;
    ///     validating it once here means later stages can index bands without rechecking the header.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// makeFMaster(): boolean
    /// ```
    fn make_f_master(&mut self) -> bool {
        // What:     `sp` copies the six-field `Spectrum` value (`Copy`);
        //           `sr` copies the sample rate `u32` from `sample_rate`.
        // Why:      The whole builder reads these two values; copying them avoids borrowing `self`
        //           while the tables below are written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sp = self.spectrum;
        // const sr = self.sampleRate;
        // ```
        let sp = self.spectrum;
        let sr = self.sample_rate;
        // What:     `row` selects the row of `SBR_OFFSET` for this rate with a `match` expression
        //           over `sr`: 16000→0, 22050→1, 24000→2, 32000→3, 44100/48000/64000→4,
        //           88200/96000/128000/176400/192000→5, any other rate returns `false` from the
        //           function (`_ => return false`). `|` in a match arm lists several patterns.
        // Why:      The standard defines start offsets only for these sample-rate families;
        //           an unknown rate cannot have valid tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let row: number;
        // switch (sr) {
        //   case 16000: row = 0; break; case 22050: row = 1; break; case 24000: row = 2; break;
        //   case 32000: row = 3; break; case 44100: case 48000: case 64000: row = 4; break;
        //   case 88200: case 96000: case 128000: case 176400: case 192000: row = 5; break;
        //   default: return false;
        // }
        // ```
        let row = match sr {
            16000 => 0,
            22050 => 1,
            24000 => 2,
            32000 => 3,
            44100 | 48000 | 64000 => 4,
            88200 | 96000 | 128000 | 176400 | 192000 => 5,
            _ => return false,
        };
        // What:     `temp` is the frequency scale constant: 3000 for rates below 32000,
        //           4000 below 64000, else 5000. The `if ... else if ... else` chain assigns it;
        //           `u32` is the unsigned integer type used in the rate arithmetic below.
        // Why:      The standard's minimum band formula uses a constant whose value changes with the
        //           sample rate so the start frequency stays in a similar audible range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const temp = sr < 32000 ? 3000 : sr < 64000 ? 4000 : 5000;
        // ```
        let temp: u32 = if sr < 32000 {
            3000
        } else if sr < 64000 {
            4000
        } else {
            5000
        };
        // What:     `start_min` is `(temp * 128 + sr / 2) / sr`, rounded to nearest by adding half
        //           the divisor before the integer division; `temp << 7` is `temp * 128`.
        //           `stop_min` is the same with `temp * 256` (`temp << 8`).
        //           Both divisions are `u32` integer division, then narrowed to `i32` with `as i32`.
        // Why:      A frequency `temp` corresponds to `temp * 128 / sr` QMF bands at the doubled
        //           rate; the two values bound the start and stop of the high band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startMin = Math.trunc(((temp << 7) + (sr >> 1)) / sr);
        // const stopMin = Math.trunc(((temp << 8) + (sr >> 1)) / sr);
        // ```
        let start_min = (((temp << 7) + (sr >> 1)) / sr) as i32;
        let stop_min = (((temp << 8) + (sr >> 1)) / sr) as i32;
        // What:     `k0` is the first high source band: `start_min` plus the offset table entry
        //           for this rate row and header `start_freq` code, narrowed from `u8` to `i32`
        //           with `i32::from`.
        // Why:      The header's 4-bit start code picks where the high band begins within the
        //           rate's allowed range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const k0 = startMin + SBR_OFFSET[row][sp.startFreq];
        // ```
        let k0 = start_min + i32::from(SBR_OFFSET[row][sp.start_freq as usize]);
        // What:     `k2` is the last high band, chosen by a `match` on `stop_freq`:
        //           codes `0..=13` build a 13-step spacing from `stop_min` to 64 with `make_bands`,
        //           sort the widths ascending, and add the sum of the first `stop_freq` widths to
        //           `stop_min`;
        //           code 14 gives `2 * k0` and code 15 gives `3 * k0`;
        //           any other code returns `false`.
        //           The match's result is then capped at 64 by `.min(64)`.
        //           `dk[..sp.stop_freq as usize].iter().sum::<i32>()` sums a slice of the widths
        //           (`::<i32>` is a turbofish fixing the sum's type).
        // Why:      The header's 4-bit stop code chooses either a proportional continuation of the
        //           spacing (ambiguous high band end) or a multiple of the start band;
        //           capping at 64 keeps the last border inside the 64-band QMF range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let k2: number;
        // if (sp.stopFreq >= 0 && sp.stopFreq <= 13) {
        //   const dk = makeBands(stopMin, 64, 13).sort((a, b) => a - b);
        //   k2 = stopMin + dk.slice(0, sp.stopFreq).reduce((a, b) => a + b, 0);
        // } else if (sp.stopFreq === 14) k2 = 2 * k0;
        // else if (sp.stopFreq === 15) k2 = 3 * k0;
        // else return false;
        // k2 = Math.min(k2, 64);
        // ```
        let k2 = match sp.stop_freq {
            0..=13 => {
                let mut dk = make_bands(stop_min, 64, 13);
                dk.sort_unstable();
                stop_min + dk[..sp.stop_freq as usize].iter().sum::<i32>()
            }
            14 => 2 * k0,
            15 => 3 * k0,
            _ => return false,
        }
        .min(64);
        // What:     `max_qmf` is the largest allowed width of the high band for this rate:
        //           48 for rates at or below 32000, 35 for 44100, 32 otherwise.
        // Why:      The standard limits the high band's width differently per rate so the copy
        //           patches stay inside the QMF range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxQmf = sr <= 32000 ? 48 : sr === 44100 ? 35 : 32;
        // ```
        let max_qmf: i32 = if sr <= 32000 {
            48
        } else if sr == 44100 {
            35
        } else {
            32
        };
        // What:     The check rejects a high band wider than `max_qmf` or one starting at or below
        //           band 0 (`k0 <= 0`), returning `false`.
        // Why:      A zero-width start band would make the copy source empty and a too-wide band
        //           would exceed the 64 QMF bands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (k2 - k0 > maxQmf || k0 <= 0) return false;
        // ```
        if k2 - k0 > max_qmf || k0 <= 0 {
            return false;
        }
        // What:     Stores the first and last borders as `usize` in `k[0]` and `k[2]`.
        // Why:      Later table builders index arrays with these band counts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.k[0] = k0; self.k[2] = k2;
        // ```
        self.k[0] = k0 as usize;
        self.k[2] = k2 as usize;
        // What:     `if sp.freq_scale == 0` selects the linear-spacing branch; the `else` branch
        //           builds logarithmic spacing.
        // Why:      The header's `freq_scale` code chooses between a uniform-width master table
        //           (code 0) and two logarithmic variants.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sp.freqScale === 0) {
        // ```
        if sp.freq_scale == 0 {
            // What:     `dk` is the linear band width `alter_scale + 1` (1 or 2);
            //           `n_master` is the band count `((k2 - k0 + (dk & 2)) >> dk) << 1`:
            //           the span divided by `dk` with a rounding term, then doubled.
            //           Both are `i32` because the signed arithmetic may be negative on bad input.
            // Why:      This is the standard's formula for how many equal-width bands fit the span.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const dk = sp.alterScale + 1;
            // const nMaster = ((k2 - k0 + (dk & 2)) >> dk) << 1;
            // ```
            let dk = sp.alter_scale + 1;
            let n_master = ((k2 - k0 + (dk & 2)) >> dk) << 1;
            // What:     The check rejects a non-positive count, a crossover code beyond the table
            //           (`sp.xover_band >= n_master`), or more than 48 master bands.
            // Why:      A nonpositive count would index nothing, and `f_master` holds at most 49
            //           borders (`n_master + 1`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (nMaster <= 0 || sp.xoverBand >= nMaster || nMaster > 48) return false;
            // ```
            if n_master <= 0 || sp.xover_band >= n_master || n_master > 48 {
                return false;
            }
            // What:     `n_master_usize` narrows the count to `usize` for array indexing.
            // Why:      The loops below index `f_master` and need `usize`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const nMasterUsize = nMaster;
            // ```
            let n_master_usize = n_master as usize;
            // What:     `self.f_master.iter_mut().take(n_master_usize + 1).skip(1)` walks the master
            //           border slots 1 to `n_master_usize` and sets each to `dk`, the band width;
            //           `&mut` gives the loop assignable references via `iter_mut`.
            // Why:      The table first stores widths; the prefix sum below turns them into borders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let k = 1; k <= nMasterUsize; k++) self.fMaster[k] = dk;
            // ```
            for entry in self.f_master.iter_mut().take(n_master_usize + 1).skip(1) {
                *entry = dk;
            }
            // What:     `k2diff` is `k2 - k0 - n_master_usize * dk`, the width leftover or missing
            //           after filling `n_master` bands of `dk`.
            //           If negative, the width at index 1 shrinks by 1, and index 2 by 1 more only
            //           when the deficit is at most -2 (`i32::from(k2diff < -1)` is 1 then);
            //           if positive, the last band grows by 1.
            // Why:      Rounding in the count formula leaves up to two bands' worth of difference;
            //           the standard spreads it over the first two or the last band.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const k2diff = k2 - k0 - nMasterUsize * dk;
            // if (k2diff < 0) {
            //   self.fMaster[1] -= 1;
            //   self.fMaster[2] -= k2diff < -1 ? 1 : 0;
            // } else if (k2diff !== 0) self.fMaster[nMasterUsize] += 1;
            // ```
            let k2diff = k2 - k0 - n_master_usize as i32 * dk;
            if k2diff < 0 {
                self.f_master[1] -= 1;
                self.f_master[2] -= i32::from(k2diff < -1);
            } else if k2diff != 0 {
                self.f_master[n_master_usize] += 1;
            }
            // What:     `self.f_master[0] = k0` sets the first border, then the loop over
            //           `1..=n_master_usize` prefix-sums the widths in place:
            //           `f_master[k] += f_master[k - 1]`.
            // Why:      The builder filled widths; the rest of the decoder expects absolute band
            //           borders, so the prefix sum converts them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.fMaster[0] = k0;
            // for (let k = 1; k <= nMasterUsize; k++) self.fMaster[k] += self.fMaster[k - 1];
            // ```
            self.f_master[0] = k0;
            for k in 1..=n_master_usize {
                self.f_master[k] += self.f_master[k - 1];
            }
            // What:     Stores the master band count in `self.n_master`.
            // Why:      The derived-table builder reads it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.nMaster = nMasterUsize;
            // ```
            self.n_master = n_master_usize;
        } else {
            // What:     `half_bands` is `freq_scale`'s complementary code as a float: `7 - freq_scale`
            //           gives 6, 5 or 4 for codes 1, 2, 3.
            //           `two_regions` is true when `49 * k2 > 110 * k0` (roughly `k2 / k0 > 2.245`).
            //           `k1` is the region split: `2 * k0` for two regions, else `k2`; it is stored in
            //           `k[1]` as `usize`.
            // Why:      Logarithmic spacing is built in one or two regions; a wide high band is split
            //           at twice the start band so each region's spacing stays reasonable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const halfBands = 7 - sp.freqScale;
            // const twoRegions = 49 * k2 > 110 * k0;
            // const k1 = twoRegions ? 2 * k0 : k2;
            // self.k[1] = k1;
            // ```
            let half_bands = (7 - sp.freq_scale) as f32;
            let two_regions = 49 * k2 > 110 * k0;
            let k1 = if two_regions { 2 * k0 } else { k2 };
            self.k[1] = k1 as usize;
            // What:     `num_bands_0` is the first region's band count:
            //           `lrintf(half_bands * log2(k1 / k0)) * 2` — the logarithm of the region's
            //           frequency ratio times the scale constant, doubled to make it even.
            //           `(k1 as f32 / k0 as f32).log2()` is the base-2 logarithm of the ratio.
            // Why:      The number of bands grows with the ratio of the region's edges, and doubling
            //           gives the standard's even count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const numBands0 = lrintf(halfBands * Math.log2(k1 / k0)) * 2;
            // ```
            let num_bands_0 = lrintf(half_bands * (k1 as f32 / k0 as f32).log2()) * 2;
            // What:     The check rejects zero or more than 48 bands in the first region.
            // Why:      No bands would leave the table empty and more than 48 exceeds `f_master`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (numBands0 <= 0 || numBands0 > 48) return false;
            // ```
            if num_bands_0 <= 0 || num_bands_0 > 48 {
                return false;
            }
            // What:     `nb0` narrows the count to `usize`; `vk0` is `make_bands(k0, k1, nb0)`
            //           sorted ascending by `sort_unstable`; `vdk0_max` is its largest width
            //           (`vk0[nb0 - 1]`); `vk0c` is an owned `Vec<usize>` of `nb0 + 1` borders starting
            //           at `k0`, filled by prefix sums while checking each width is positive.
            // Why:      Sorting spreads the widening bands so the first region's widths increase; the
            //           prefix sum turns widths into borders and the positivity check rejects
            //           duplicate borders from rounding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const nb0 = numBands0;
            // const vk0 = makeBands(k0, k1, nb0).sort((a, b) => a - b);
            // const vdk0Max = vk0[nb0 - 1];
            // const vk0c = new Array(nb0 + 1).fill(k0);
            // for (let k = 1; k <= nb0; k++) {
            //   if (vk0[k - 1] <= 0) return false;
            //   vk0c[k] = vk0c[k - 1] + vk0[k - 1];
            // }
            // ```
            let nb0 = num_bands_0 as usize;
            let mut vk0 = make_bands(k0, k1, nb0);
            vk0.sort_unstable();
            let vdk0_max = vk0[nb0 - 1];
            let mut vk0c = vec![k0; nb0 + 1];
            for k in 1..=nb0 {
                if vk0[k - 1] <= 0 {
                    return false;
                }
                vk0c[k] = vk0c[k - 1] + vk0[k - 1];
            }
            // What:     `if two_regions` builds the second logarithmic region from `k1` to `k2`;
            //           the `else` uses the single first region as the whole master table.
            // Why:      Only a high band wider than the ratio threshold gets a second region.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (twoRegions) {
            // ```
            if two_regions {
                // What:     `invwarp` is the warp factor for the second region: `0.769_230_8` when
                //           `alter_scale` is nonzero, else 1.0. Both arms are `f32` values.
                // Why:      A nonzero `alter_scale` shrinks the second region's band count by this
                //           factor, bending the spacing toward lower frequencies.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const invwarp = sp.alterScale !== 0 ? 0.7692308 : 1.0;
                // ```
                let invwarp = if sp.alter_scale != 0 {
                    0.769_230_8_f32
                } else {
                    1.0
                };
                // What:     `num_bands_1` is the second region's band count:
                //           `lrintf(half_bands * invwarp * log2(k2 / k1)) * 2`, and the check rejects
                //           non-positive values.
                // Why:      Same formula as region 0 with the warp factor and the upper ratio.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const numBands1 = lrintf(halfBands * invwarp * Math.log2(k2 / k1)) * 2;
                // if (numBands1 <= 0) return false;
                // ```
                let num_bands_1 = lrintf(half_bands * invwarp * (k2 as f32 / k1 as f32).log2()) * 2;
                if num_bands_1 <= 0 {
                    return false;
                }
                // What:     `nb1` is the second count; `vk1` is `make_bands(k1, k2, nb1)` widths;
                //           `vdk1_min` is the smallest width, read through an iterator:
                //           `.iter().min()` returns `Option<&i32>` and `.expect("vk1 has entries")`
                //           unwraps it with a message, then `*` copies the value out.
                //           The comment states it cannot fail because `num_bands_1 > 0` was checked, so
                //           the vector has at least one entry.
                // Why:      The smallest width tells whether the second region is already as wide as
                //           the first region's narrowest-spread band or needs widening.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const nb1 = numBands1;
                // const vk1 = makeBands(k1, k2, nb1);
                // const vdk1Min = Math.min(...vk1);
                // ```
                let nb1 = num_bands_1 as usize;
                let mut vk1 = make_bands(k1, k2, nb1);
                // Cannot fail: `num_bands_1 > 0` was checked above, so `vk1` is non-empty.
                let vdk1_min = *vk1.iter().min().expect("vk1 has entries");
                // What:     When `vdk1_min < vdk0_max` the second region's narrowest band is below the
                //           first region's widest band: the code sorts `vk1`, computes
                //           `change = min(vdk0_max - vk1[0], (vk1[nb1 - 1] - vk1[0]) >> 1)`,
                //           adds `change` to the first width and subtracts it from the last width so the
                //           total span stays the same, then sorts `vk1` again.
                // Why:      Widening the narrowest band to at least the first region's widest keeps the
                //           two regions' spacings continuous and keeps the band count compatible with the
                //           standard's grid.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (vdk1Min < vdk0Max) {
                //   vk1.sort((a, b) => a - b);
                //   const change = Math.min(vdk0Max - vk1[0], (vk1[nb1 - 1] - vk1[0]) >> 1);
                //   vk1[0] += change; vk1[nb1 - 1] -= change;
                // }
                // vk1.sort((a, b) => a - b);
                // ```
                if vdk1_min < vdk0_max {
                    vk1.sort_unstable();
                    let change = (vdk0_max - vk1[0]).min((vk1[nb1 - 1] - vk1[0]) >> 1);
                    vk1[0] += change;
                    vk1[nb1 - 1] -= change;
                }
                vk1.sort_unstable();
                // What:     `vk1c` is the second region's absolute borders: `nb1 + 1` entries starting
                //           at `k1`, prefix-summed from `vk1` with the same positivity check as `vk0c`.
                // Why:      Joining the two border lists needs absolute positions.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const vk1c = new Array(nb1 + 1).fill(k1);
                // for (let k = 1; k <= nb1; k++) {
                //   if (vk1[k - 1] <= 0) return false;
                //   vk1c[k] = vk1c[k - 1] + vk1[k - 1];
                // }
                // ```
                let mut vk1c = vec![k1; nb1 + 1];
                for k in 1..=nb1 {
                    if vk1[k - 1] <= 0 {
                        return false;
                    }
                    vk1c[k] = vk1c[k - 1] + vk1[k - 1];
                }
                // What:     `n_master = nb0 + nb1`; the check rejects more than 48 bands or a crossover
                //           code at or past `n_master`.
                //           Then `self.f_master[..=nb0].copy_from_slice(&vk0c)` writes the first region
                //           and `self.f_master[nb0 + 1..=n_master].copy_from_slice(&vk1c[1..])` writes
                //           the second region's borders after the shared border `k1` (skipping
                //           `vk1c[0]`), and `self.n_master = n_master`.
                // Why:      Both regions' prefix lists carry their own starting border; skipping the
                //           duplicate `k1` avoids an extra zero-width band at the join.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const nMaster = nb0 + nb1;
                // if (nMaster > 48 || sp.xoverBand >= nMaster) return false;
                // self.fMaster.set(vk0c, 0);
                // self.fMaster.set(vk1c.slice(1), nb0 + 1);
                // self.nMaster = nMaster;
                // ```
                let n_master = nb0 + nb1;
                if n_master > 48 || sp.xover_band as usize >= n_master {
                    return false;
                }
                self.f_master[..=nb0].copy_from_slice(&vk0c);
                self.f_master[nb0 + 1..=n_master].copy_from_slice(&vk1c[1..]);
                self.n_master = n_master;
            } else {
                // What:     The single-region path checks `sp.xover_band >= nb0` and returns `false`
                //           if so, then copies `vk0c` into `self.f_master[..=nb0]` and stores
                //           `self.n_master = nb0`.
                // Why:      Without a second region the first border list is the whole master table.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (sp.xoverBand >= nb0) return false;
                // self.fMaster.set(vk0c, 0);
                // self.nMaster = nb0;
                // ```
                if sp.xover_band as usize >= nb0 {
                    return false;
                }
                self.f_master[..=nb0].copy_from_slice(&vk0c);
                self.n_master = nb0;
            }
        }
        // What:     `return true` reports a valid master table.
        // Why:      `sbr_reset` proceeds to `make_f_derived` only on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///     `make_f_derived` builds the derived band tables from `f_master` and the header's `xover_band`,
    ///     `noise_bands` and `start/stop` borders:
    ///     it slices the high-resolution table `f_tablehigh` from the crossover band,
    ///     sets `n[1]` and `n[0]` (high and low resolution band counts),
    ///     `m[1]` (high width) and `kx[1]` (crossover),
    ///     rejects a high top above 64,
    ///     a crossover above 32 or a zero crossover,
    ///     derives `f_tablelow` from every second high border (offset by `odd` when the high count is odd),
    ///     computes the noise band count `n_q` from `noise_bands * log2(k[2] / kx[1])`,
    ///     fills `f_tablenoise` by evenly distributing the low bands over the noise bands,
    ///     then calls `calc_patches` and `make_f_tablelim` and resets both channels' `f_indexnoise` to 0.
    ///     It returns `false` if any derived count exceeds its table limit or the patch builder fails.
    ///     A worked example:
    ///     with `f_tablehigh` borders `[16, 20, 24]` (`n[1] = 2`,
    ///     `n[0] = 1`,
    ///     `odd = 0`),
    ///     `f_tablelow` gets `[16, 24]`,
    ///     the crossover `kx[1] = 16`,
    ///     width `m[1] = 8`;
    ///     with `n[0] = 8` and `n_q = 3`,
    ///     the noise borders pick low bands at indices 0,
    ///     2,
    ///     5, 8.
    /// Why:
    ///     The payload's band indices and the gain loops use these derived tables every frame;
    ///     deriving them once on reset keeps per-frame work to lookups.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// makeFDerived(): boolean
    /// ```
    fn make_f_derived(&mut self) -> bool {
        // What:     `xover` is the header's `xover_band` code as a `usize` master band index.
        // Why:      The master table entries before it are dropped from the high band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const xover = self.spectrum.xoverBand;
        // ```
        let xover = self.spectrum.xover_band as usize;
        // What:     `self.n[1] = self.n_master - xover` is the high-resolution band count and
        //           `self.n[0] = (self.n[1] + 1) >> 1` the low-resolution count, rounded up to half
        //           (`>> 1` halves the integer).
        // Why:      The high table has one border per master band from the crossover up; the low
        //           table keeps about half as many bands by taking every second border.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.n[1] = self.nMaster - xover;
        // self.n[0] = (self.n[1] + 1) >> 1;
        // ```
        self.n[1] = self.n_master - xover;
        self.n[0] = (self.n[1] + 1) >> 1;
        // What:     The loop copies `n[1] + 1` master borders into `f_tablehigh`, converting each
        //           `i32` border to `usize` with `as usize`.
        // Why:      The high-resolution table is the master table from the crossover to its end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k <= self.n[1]; k++) self.fTablehigh[k] = self.fMaster[xover + k];
        // ```
        for k in 0..=self.n[1] {
            self.f_tablehigh[k] = self.f_master[xover + k] as usize;
        }
        // What:     `m[1]` is the high width `f_tablehigh[last] - f_tablehigh[0]` and `kx[1]` the
        //           crossover `f_tablehigh[0]`.
        // Why:      These two values place the high band in the 64-band QMF range and size the
        //           per-band loops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.m[1] = self.fTablehigh[self.n[1]] - self.fTablehigh[0];
        // self.kx[1] = self.fTablehigh[0];
        // ```
        self.m[1] = self.f_tablehigh[self.n[1]] - self.f_tablehigh[0];
        self.kx[1] = self.f_tablehigh[0];
        // What:     The check rejects `kx + m > 64` (high band past the 64 QMF bands), `kx > 32`
        //           (start beyond the low band count) or `kx == 0` (no low band).
        // Why:      The synthesis input has 64 bands and the copy sources come from below `kx`;
        //           these bounds keep every later band index valid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.kx[1] + self.m[1] > 64 || self.kx[1] > 32 || self.kx[1] === 0) return false;
        // ```
        if self.kx[1] + self.m[1] > 64 || self.kx[1] > 32 || self.kx[1] == 0 {
            return false;
        }
        // What:     `f_tablelow[0] = f_tablehigh[0]` shares the first border; `odd` is the high
        //           count's parity (`n[1] & 1`); the loop `for k in 1..=self.n[0]` sets each low
        //           border to `f_tablehigh[2 * k - odd]`: every second high border, starting at
        //           index 1 when the count is odd so the last border always lands on the high end.
        // Why:      The low-resolution table halves the band count by pairing high bands two at a
        //           time, with the odd case pairing the first band alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.fTablelow[0] = self.fTablehigh[0];
        // const odd = self.n[1] & 1;
        // for (let k = 1; k <= self.n[0]; k++) self.fTablelow[k] = self.fTablehigh[2 * k - odd];
        // ```
        self.f_tablelow[0] = self.f_tablehigh[0];
        let odd = self.n[1] & 1;
        for k in 1..=self.n[0] {
            self.f_tablelow[k] = self.f_tablehigh[2 * k - odd];
        }
        // What:     `nq` is the noise band count `lrintf(noise_bands * log2(k[2] / kx[1]))`,
        //           floored at 1 by `.max(1)`.
        //           `noise_bands` is the header's 2-bit code (0 to 3) as `f32`;
        //           `k[2]` and `kx[1]` are the top of the high band and the crossover, both `usize`
        //           widened to `f32` with `as f32`.
        // Why:      Noise levels are coded per noise band, and the count grows with the high band's
        //           frequency ratio while staying at least 1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nq = Math.max(lrintf(self.spectrum.noiseBands * Math.log2(self.k[2] / self.kx[1])), 1);
        // ```
        let nq = lrintf(
            self.spectrum.noise_bands as f32 * (self.k[2] as f32 / self.kx[1] as f32).log2(),
        )
        .max(1);
        // What:     The check rejects more than five noise bands, setting `self.n_q = 1` before
        //           returning `false` so the state is left still usable if a caller inspects it.
        // Why:      The noise tables hold at most five bands (`[f32; 5]`, `[usize; 6]` borders).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (nq > 5) { self.nQ = 1; return false; }
        // ```
        if nq > 5 {
            self.n_q = 1;
            return false;
        }
        // What:     `self.n_q = nq as usize` stores the noise band count; `f_tablenoise[0]` starts
        //           at `f_tablelow[0]`; `temp` is a running low-band index starting at 0.
        // Why:      The noise borders are picked from the low-resolution borders below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.nQ = nq;
        // self.fTablenoise[0] = self.fTablelow[0];
        // let temp = 0;
        // ```
        self.n_q = nq as usize;
        self.f_tablenoise[0] = self.f_tablelow[0];
        let mut temp = 0usize;
        // What:     The loop over noise bands `k` in `1..=self.n_q` advances `temp` by
        //           `(n[0] - temp) / (n_q + 1 - k)` (integer division), then sets
        //           `f_tablenoise[k] = f_tablelow[temp]`.
        //           For `n[0] = 8`, `n_q = 3`: `temp` becomes 2, then 5, then 8.
        // Why:      This spreads the noise bands evenly across the low-resolution bands without a
        //           floating-point division, ending exactly at the last low band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 1; k <= self.nQ; k++) {
        //   temp += Math.trunc((self.n[0] - temp) / (self.nQ + 1 - k));
        //   self.fTablenoise[k] = self.fTablelow[temp];
        // }
        // ```
        for k in 1..=self.n_q {
            temp += (self.n[0] - temp) / (self.n_q + 1 - k);
            self.f_tablenoise[k] = self.f_tablelow[temp];
        }
        // What:     Calls `calc_patches`; if it returns `false`, this method returns `false`.
        // Why:      The limiter table and the frame stages need a valid patch list; a failure turns
        //           SBR off through the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!self.calcPatches()) return false;
        // ```
        if !self.calc_patches() {
            return false;
        }
        // What:     Calls `make_f_tablelim` to build the limiter borders, then sets both channels'
        //           `f_indexnoise` to 0.
        // Why:      A header reset starts the noise sequence table at its first entry for both
        //           channels, matching a fresh decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.makeFTablelim();
        // self.data[0].fIndexNoise = 0;
        // self.data[1].fIndexNoise = 0;
        // ```
        self.make_f_tablelim();
        self.data[0].f_indexnoise = 0;
        self.data[1].f_indexnoise = 0;
        // What:     `return true` reports the derived tables are valid.
        // Why:      `sbr_reset` leaves SBR started only on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///     `sbr_reset` builds the master table with `make_f_master` and,
    ///     only if that succeeds,
    ///     the derived tables with `make_f_derived`;
    ///     if either returns `false` it calls `turnoff` to fall back to pure upsampling.
    ///     `&&` short-circuits,
    ///     so a failed master build skips the derived build;
    ///     the leading `!` negates the combined result.
    /// Why:
    ///     A header that changed the spectrum needs both tables rebuilt from scratch;
    ///     one invalid header should leave SBR safely off rather than half-configured.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbrReset(): void {
    ///   if (!(this.makeFMaster() && this.makeFDerived())) this.turnoff();
    /// }
    /// ```
    pub(super) fn sbr_reset(&mut self) {
        // What:     The condition calls `make_f_master` then `make_f_derived`; when the combined
        //           result is false it calls `self.turnoff()`.
        // Why:      Both builders mutate tables in place and report validity with a boolean; turning
        //           off on failure keeps the element in the safe pure-upsampling state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!(this.makeFMaster() && this.makeFDerived())) this.turnoff();
        // ```
        if !(self.make_f_master() && self.make_f_derived()) {
            self.turnoff();
        }
    }
}
