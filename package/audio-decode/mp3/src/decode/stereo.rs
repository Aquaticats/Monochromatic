//! Joint-stereo reconstruction:
//! undoing mid/side coding and intensity stereo to recover the two speakers' spectra.
//!
//! What:
//!     A joint-stereo frame stores two coded channels that are not always left and right.
//!     When the header enables mid/side (MS) stereo,
//!     each pair `(M, S)` becomes `L = (M + S) / sqrt(2)` and `R = (M - S) / sqrt(2)`.
//!     Example:
//!     `M = 1`,
//!     `S = 0` gives `L = R = 0.707` (the same signal in both speakers),
//!     while `M = 1`,
//!     `S = 1` gives `L = 1.414`,
//!     `R = 0` (sound only on the left).
//!     When the header enables intensity stereo,
//!     bands above a boundary have no independent right-channel spectrum:
//!     the right channel is reconstructed from the left by multiplying it with two per-band panning gains.
//!     In MPEG-1 the gains come from `is_pos` 0 through 6 through `tan(is_pos * pi / 12)`;
//!     position 3 is centre (0.5 and 0.5),
//!     and position 6 puts everything on the left (1 and 0).
//!     In MPEG-2/2.5 the right channel's scalefactor fields double as `is_pos` values up to 31,
//!     and each position attenuates one channel by steps of `2^(-1/4)` or `2^(-1/2)`.
//!     Example:
//!     with the finer step,
//!     position 1 attenuates the left channel to `2^(-1/4) = 0.841` while the right stays 1,
//!     and position 2 keeps the left at 1 while attenuating the right to 0.841.
//!     Bands at or below the intensity boundary are ordinary left/right or still MS-coded,
//!     so this stage walks down from the top band and switches from panning to MS or plain stereo at the first nonzero right channel line.
//! Why:
//!     Undoing joint stereo restores independent left and right spectra before alias reduction and the IMDCT,
//!     so the two speakers get the stereo image the encoder intended.
//! Gotcha:
//!     Intensity stereo is recognized by an all-zero right channel in a band,
//!     not by a separate flag per band.
//!     In MPEG-2 a scalefactor equal to the all-ones value of its field width (`2^slen - 1`) means "not intensity",
//!     and the top band has no position of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function process(header: FrameHeader, gi: [GranuleSideInfo, GranuleSideInfo],
//!   sfRight: ScaleFactors, spectrum: GranuleSpectrum): void;
//! ```

/// What:
///     `OnceLock` is a cell written once and then only read,
///     safe to keep in a `static` shared across threads.
///     Its siblings `LazyLock` (also safe but initialized through a closure) and a plain `static` (which needs a
///     constant initializer and cannot call sin/cos) differ in when and how they are built.
/// Why:
///     The MPEG-1 and MPEG-2 panning tables call trigonometry or build a 32-entry table once;
///     a `OnceLock` builds each table on first use and every later frame borrows the same values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let tables: Float32Array | undefined;
/// function table(): Float32Array { return tables ??= buildTable(); }
/// ```
use std::sync::OnceLock;

/// What:
///     `BlockType` names the window sequence,
///     `ChannelMode` says whether the channel mode is joint stereo and which modes are on,
///     `GRANULE_LINES` is the fixed spectrum length,
///     `GranuleSideInfo` holds the window shape,
///     scalefac_compress and mixed-block flag,
///     and `GranuleSpectrum` owns the two channels' line arrays plus their nonzero counts.
/// Why:
///     This stage reads the channel mode and per-channel side information,
///     and rewrites both channels' line arrays in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type BlockType, type ChannelMode, GRANULE_LINES, type GranuleSideInfo, type GranuleSpectrum } from '../frame.ts';
/// ```
use crate::frame::{
    BlockType,
    ChannelMode,
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
};
/// What:
///     `FrameHeader` supplies version and channel mode,
///     and `MpegVersion` distinguishes MPEG-1 intensity tables from MPEG-2/2.5 ones.
/// Why:
///     The two intensity rules have different position ranges and different panning tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type FrameHeader, type MpegVersion } from '../header.ts';
/// ```
use crate::header::{
    FrameHeader,
    MpegVersion,
};
/// What:
///     `tables` holds the long and short scalefactor-band offsets.
/// Why:
///     Intensity stereo walks bands from the top down and needs each band's line range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tables from '../tables.ts';
/// ```
use crate::tables;

/// What:
///     `ScaleFactors` holds the right channel's scalefactor values,
///     which under intensity stereo are panning positions,
///     and `lsf_intensity_illegal` builds the per-band illegal-position table for MPEG-2.
/// Why:
///     The panning stage reads positions from the scalefactor arrays and needs the illegal sentinel per band.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type ScaleFactors, lsfIntensityIllegal } from './scalefactors.ts';
/// ```
use super::scalefactors::ScaleFactors;
/// What:
///     `Det` supplies the `dsin` and `dcos` methods that the MPEG-1 panning table uses.
/// Why:
///     The table's angles need double-precision sine and cosine to match the reference decoder's rounded gains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type Det } from '../dmath/mod.ts';
/// ```
use crate::dmath::Det;

/// `1 / sqrt(2)`,
/// the factor that divides both `M + S` and `M - S` when undoing mid/side stereo.
///
/// What:
///     `const INV_SQRT2: f32` is the constant 0.70710677 in single precision.
///     Its sibling `f64` would force a conversion per sample;
///     the spectrum lines are `f32`,
///     so the factor stays in that type and matches the reference arithmetic.
/// Why:
///     Undoing MS multiplies every line pair by this constant;
///     naming it once avoids recomputing a square root and shows the formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INV_SQRT2 = Math.fround(1 / Math.sqrt(2));
/// ```
const INV_SQRT2: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// MPEG-1 intensity panning:
/// for `is_pos` p in 0..=6,
/// `L = x·f/(1+f)` and `R = x/(1+f)` with `f = tan(p·π/12)` (ISO 11172-3 2.4.3.4.9.3).
///
/// What:
///     `fn is_table_v1() -> &'static [[f32; 7]; 2]` returns the 2-by-7 panning table for MPEG-1 intensity stereo:
///     row 0 is the left gain and row 1 is the right gain for positions 0 through 6.
///     The table is `f32` because it multiplies `f32` spectrum lines;
///     the values are computed in `f64` first and narrowed once,
///     as FFmpeg's float decoder does.
///     Example:
///     p = 3 gives `f = tan(pi/4) = 1`,
///     so left = right = `1 / (1 + 1) = 0.5`;
///     p = 6 is special-cased to left 1 and right 0.
/// Why:
///     The gains depend only on position and never on the audio,
///     so building them once per process replaces trigonometry on every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTableV1(): Float32Array[] {
///   const t = [new Float32Array(7), new Float32Array(7)];
///   for (let i = 0; i <= 6; i++) {
///     const v = i === 6 ? 1 : (() => { const a = i * Math.PI / 12; const f = Math.sin(a) / Math.cos(a); return f / (1 + f); })();
///     t[0][i] = v; t[1][6 - i] = v;
///   }
///   return t;
/// }
/// ```
fn is_table_v1() -> &'static [[f32; 7]; 2] {
    /// What:
    ///     Hold the built table once in a process-wide cell.
    /// Why:
    ///     Building it once avoids repeated transcendental calls and keeps one shared table.
    static T: OnceLock<[[f32; 7]; 2]> = OnceLock::new();
    // What: return the already-built table, or build it on the first call.
    // Why: `get_or_init` runs the builder only once even if two threads arrive together.
    return T.get_or_init(build_is_table_v1);
}

/// Build the MPEG-1 intensity panning table once for [`is_table_v1`].
///
/// What:
///     `fn build_is_table_v1() -> [[f32; 7]; 2]` returns the two rows of seven panning gains.
///     Its sibling `is_table_lsf` builds the MPEG-2/2.5 table;
///     this one covers MPEG-1's seven positions.
/// Why:
///     `OnceLock::get_or_init` takes a plain function path instead of a closure,
///     so the construction code sits in a named function that explains itself at its own declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildIsTableV1(): Float32Array[] { return buildTable(); }
/// ```
fn build_is_table_v1() -> [[f32; 7]; 2] {
    // What: start every entry of both rows at zero.
    // Why: the loop fills both rows; the fixed array needs an initial value.
    let mut t = [[0f32; 7]; 2];
    // What: walk the seven legal MPEG-1 intensity positions.
    // Why: each position sets one left gain and the mirrored right gain.
    for i in 0..7 {
        // What: compute the left gain for position i, special-casing position 6 to 1.0.
        // Why: position 6 is `tan(pi/2)` which has no finite value,
        // and its meaning is "all left, nothing right".
        let v = if i == 6 {
            // What: use full left gain at position 6.
            // Why: the limiting ratio f/(1+f) approaches 1 there.
            1.0
        } else {
            // What: form the angle `i * pi / 12` in double precision.
            // Why: the tangent comes from sine over cosine,
            // and double precision keeps the rounded gain matching the reference.
            let angle = i as f64 * std::f64::consts::PI / 12.0;
            // What: compute `f = sin(angle) / cos(angle)`, the tangent.
            // Why: the ISO panning formula uses `tan(p * pi / 12)`.
            let f = angle.dsin() / angle.dcos();
            // What: narrow `f / (1 + f)` from double to single precision.
            // Why: the table is stored as `f32` to multiply `f32` spectrum lines.
            (f / (1.0 + f)) as f32
        };
        // What: store the left gain for position i.
        // Why: row 0 is the left channel's multiplier.
        t[0][i] = v;
        // What: store the same gain as the right channel at mirrored position `6 - i`.
        // Why: `L(i) = R(6 - i)`,
        // so one loop fills both rows.
        t[1][6 - i] = v;
    }
    // What: return the filled table as the cell's value.
    // Why: `OnceLock` needs the built value to hand to every caller.
    return t;
}

/// MPEG-2 intensity panning (ISO 13818-3 2.4.3.2):
/// `intensity_scale` (the low bit of the right channel's `scalefac_compress`) picks a step of 2^-1/4 or 2^-1/2;
/// an odd `is_pos` attenuates the LEFT channel,
/// an even one the RIGHT,
/// by `step^((is_pos+1)/2)`.
///
/// What:
///     `fn is_table_lsf() -> &'static [[[f32; 32]; 2]; 2]` returns a table indexed
///     `[scale][0 for left or 1 for right][position]`,
///     giving the two panning gains for every MPEG-2/2.5 position.
///     The sibling type `[[f32; 16]; ...]` would stop at 16 positions,
///     but the right channel's position fields can be 5 bits wide (`int_scalefac_compress < 180` gives slen 4/5/5),
///     so positions up to 30 are legal and 32 slots hold them.
///     Example:
///     with scale 0,
///     position 1 (odd) sets left to `2^(-1/4) = 0.841` and right to 1;
///     position 2 (even) sets left to 1 and right to `2^(-1/4) = 0.841`.
///     With scale 1 the same positions use `2^(-1/2) = 0.707`.
/// Why:
///     Building the 2-by-32-by-2 table once replaces a power calculation per band;
///     keeping 32 positions handles legal MPEG-2 streams that FFmpeg's 16-entry table treats as not intensity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTableLsf(): Float32Array[][][] {
///   const t = [[[new Float32Array(32), new Float32Array(32)],
///               [new Float32Array(32), new Float32Array(32)]]]; // [scale][channel][position]
///   // fill from 2^(-(scale + 1) * ceil((i + 1) / 2) / 4)
///   return t;
/// }
/// ```
fn is_table_lsf() -> &'static [[[f32; 32]; 2]; 2] {
    /// What:
    ///     Hold the built MPEG-2 panning table once per process.
    /// Why:
    ///     Its 128 entries are shared by every frame and never change.
    static T: OnceLock<[[[f32; 32]; 2]; 2]> = OnceLock::new();
    // What: return the built table, building it on first use.
    // Why: `OnceLock::get_or_init` keeps the initialization single and thread-safe.
    return T.get_or_init(build_is_table_lsf);
}

/// Build the MPEG-2/2.5 intensity panning table once for [`is_table_lsf`].
///
/// What:
///     `fn build_is_table_lsf() -> [[[f32; 32]; 2]; 2]` returns the 2-by-2-by-32 table indexed by step row,
///     channel and position.
///     Its sibling `build_is_table_v1` builds the seven-position MPEG-1 table;
///     this one covers MPEG-2's 32 possible position codes.
/// Why:
///     `OnceLock::get_or_init` takes a plain function path instead of a closure,
///     so the construction loop lives in a named function with its own explanation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildIsTableLsf(): Float32Array[][][] { return buildTable(); }
/// ```
fn build_is_table_lsf() -> [[[f32; 32]; 2]; 2] {
    // What: start the 2-by-2-by-32 table all zero.
    // Why: the loop below fills every position and channel slot.
    let mut t = [[[0f32; 32]; 2]; 2];
    // What: walk all 32 possible position values.
    // Why: each position has a pair of gains under each of the two step sizes.
    for i in 0..32 {
        // What: walk the two `intensity_scale` rows, index j = 0 or 1.
        // Why: the two rows differ only in the step exponent: `2^(-1/4)` versus `2^(-1/2)`.
        for (j, tj) in t.iter_mut().enumerate() {
            // What: compute the negative exponent `-(j + 1) * ((i + 1) / 2)`.
            // Why: the attenuation grows by one step every two positions,
            // and the step size is one quarter or one half in the exponent.
            // Gotcha: the integer division on `(i + 1) >> 1` performs the format's ceil-like pairing of positions.
            let e = -((j as i32 + 1) * ((i as i32 + 1) >> 1));
            // What: turn that exponent into `2^(e/4)` using the sixteenth-power helper.
            // Why: `exp2_16(4 * e)` is `2^(e/4)`, and casting narrows it once to `f32`.
            let f = crate::powers::exp2_16(4 * e) as f32;
            // What: test whether position i is odd.
            // Why: an odd position attenuates the left channel and an even position attenuates the right.
            let k = i & 1;
            // What: store the attenuated gain in the channel that is attenuated for this parity.
            // Why: odd k = 1 attenuates channel 0 (left), so `k ^ 1` selects 0 when k = 1 and 1 when k = 0.
            tj[k ^ 1][i] = f;
            // What: store full gain 1.0 in the other channel.
            // Why: only one channel is attenuated at each position in MPEG-2 intensity stereo.
            tj[k][i] = 1.0;
        }
    }
    // What: return the filled table as the cell's value.
    // Why: every later caller borrows this shared table.
    return t;
}

/// Undo M/S on `idx` lines (no-op unless `ms`).
///
/// What:
///     `fn ms_lines(l, r, idx, ms)` turns each selected pair of lines from mid/side into left/right:
///     `L = (M + S) * INV_SQRT2` and `R = (M - S) * INV_SQRT2`.
///     The `idx` parameter is an iterator of line indices so callers can pass either a full range or a band's lines.
///     `l` and `r` are mutable borrows of the two channel arrays;
///     this function only changes those lines in place.
/// Why:
///     Both the plain stereo path and the below-intensity-bound bands need the same rotation;
///     one helper keeps the arithmetic in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function msLines(l: Float32Array, r: Float32Array, idx: Iterable<number>, ms: boolean): void {
///   if (!ms) return;
///   for (const i of idx) { const m = l[i], s = r[i]; l[i] = (m + s) * INV_SQRT2; r[i] = (m - s) * INV_SQRT2; }
/// }
/// ```
#[inline]
fn ms_lines(
    l: &mut [f32; GRANULE_LINES],
    r: &mut [f32; GRANULE_LINES],
    idx: impl Iterator<Item = usize>,
    ms: bool,
) {
    // What: do nothing when mid/side stereo is off.
    // Why: the caller still needs to walk the bands for intensity checks but must leave plain stereo lines untouched.
    if !ms {
        return;
    }
    // What: visit each selected line index.
    // Why: each pair is rotated independently with the same constant.
    for i in idx {
        // What: save the mid and side values before overwriting either line.
        // Why: both outputs use both inputs,
        // so the second assignment must not read an already rotated value.
        let (m, s) = (l[i], r[i]);
        // What: write the left channel as `(M + S) / sqrt(2)`.
        // Why: this is the inverse of the encoder's `M = (L + R) / sqrt(2)`.
        l[i] = (m + s) * INV_SQRT2;
        // What: write the right channel as `(M - S) / sqrt(2)`.
        // Why: this is the inverse of the encoder's `S = (L - R) / sqrt(2)`.
        r[i] = (m - s) * INV_SQRT2;
    }
}

/// Map one stored intensity position and its band's illegal value to a pair of panning gains.
///
/// What:
///     `fn pan(lsf, scalefac_compress, sf, illegal) -> Option<(f32, f32)>` returns the left and right gains
///     for position `sf` in the table the frame's version and `scalefac_compress` low bit select,
///     or `None` when the position means "not intensity".
///     `lsf` is true for MPEG-2/2.5,
///     `scalefac_compress` is the right channel's 9-bit field whose low bit selects the MPEG-2 step,
///     `sf` is the stored scalefactor value,
///     and `illegal` is that band's all-ones field value.
/// Why:
///     Both the short and long band walks need the same version-dependent table lookup;
///     a named function lets both pass their state in arguments instead of capturing it in a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pan(lsf: boolean, scalefacCompress: number, sf: number, illegal: number): [number, number] | undefined {
///   if (lsf) { const t = isTableLsf()[scalefacCompress & 1]; return sf < 32 && sf !== illegal ? [t[0][sf], t[1][sf]] : undefined; }
///   const t = isTableV1(); return sf < 7 ? [t[0][sf], t[1][sf]] : undefined;
/// }
/// ```
fn pan(
    lsf: bool,
    scalefac_compress: u16,
    sf: u8,
    illegal: u8,
) -> Option<(f32, f32)> {
    // What: use the MPEG-2/2.5 rule when the frame is low-sample-rate.
    // Why: its positions reach 31 and its table is selected by the low bit of scalefac_compress.
    if lsf {
        // What: pick the MPEG-2 table row for the intensity scale bit, low bit of the right channel's scalefac_compress.
        // Why: that bit chooses the `2^(-1/4)` or `2^(-1/2)` step size.
        let t = &is_table_lsf()[(scalefac_compress & 1) as usize];
        // What: return the gain pair only when the position fits the table and is not the band's illegal all-ones value.
        // Why: an out-of-range or all-ones value means this band is not intensity-coded.
        if sf < 32 && sf != illegal {
            // What: return the left and right gains for this legal position.
            // Why: row 0 is left and row 1 is right.
            return Some((t[0][sf as usize], t[1][sf as usize]));
        }
        // What: return the absent variant for an illegal or out-of-range position.
        // Why: the caller then leaves the band as ordinary stereo or MS.
        return None;
    } else {
        // What: take the MPEG-1 panning table.
        // Why: MPEG-1 positions 0 through 6 come from its `tan(is_pos * pi / 12)` formula.
        let t = is_table_v1();
        // What: return the gain pair only for positions below 7.
        // Why: MPEG-1 position 7 is the illegal "not intensity" value.
        if sf < 7 {
            // What: return the left and right gains for this legal position.
            // Why: row 0 is left and row 1 is right.
            return Some((t[0][sf as usize], t[1][sf as usize]));
        }
        // What: return the absent variant for the illegal value 7 or higher.
        // Why: the caller then leaves the band as ordinary stereo or MS.
        return None;
    }
}

/// Whether any line in a borrowed slice is nonzero.
///
/// What:
///     `fn any_nonzero(values: &[f32]) -> bool` scans a slice of spectrum lines and returns true at the first value
///     not equal to 0.0.
/// Why:
///     The long-band intensity walk checks right-channel line ranges for the first nonzero line;
///     a plain loop takes no closure and short-circuits at the first hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyNonzero(values: Float32Array): boolean { return values.some((v) => v !== 0); }
/// ```
fn any_nonzero(values: &[f32]) -> bool {
    // What: visit each line in the borrowed slice.
    // Why: any nonzero line marks the boundary band.
    for &value in values {
        // What: return true at the first nonzero value.
        // Why: one nonzero line is enough to make this band the intensity boundary.
        if value != 0.0 {
            return true;
        }
    }
    // What: return false when every value was zero.
    // Why: an all-zero right band is intensity-coded (or above the boundary).
    return false;
}

/// Whether any line selected by an index iterator is nonzero in the right channel.
///
/// What:
///     `fn any_right_nonzero(r, lines) -> bool` visits the given line indices in the right channel array
///     and returns true at the first nonzero value.
///     `r` is a borrowed channel array and `lines` is an iterator of indices;
///     both are passed in so the helper captures nothing.
/// Why:
///     Short-block intensity checks use a strided index sequence over one band and window;
///     this loop short-circuits without building an intermediate collection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyRightNonzero(r: Float32Array, lines: Iterable<number>): boolean {
///   for (const j of lines) if (r[j] !== 0) return true; return false;
/// }
/// ```
fn any_right_nonzero(
    r: &[f32; GRANULE_LINES],
    lines: impl Iterator<Item = usize>,
) -> bool {
    // What: visit each selected line index in the right channel.
    // Why: the short reorder makes a band's lines a stride-3 sequence.
    for j in lines {
        // What: return true at the first nonzero right-channel line.
        // Why: that line marks the intensity boundary for this window.
        if r[j] != 0.0 {
            return true;
        }
    }
    // What: return false when every selected right line was zero.
    // Why: an all-zero right band in this window is intensity-coded.
    return false;
}

/// Convert the two coded channels in place from the joint representation back to independent left/right.
///
/// What:
///     `fn process(header, gi, sf_right, spectrum)` inspects the header's channel mode and does nothing
///     for plain stereo,
///     dual mono or mono.
///     For joint stereo with only MS enabled it rotates all 576 lines.
///     For joint stereo with intensity enabled it walks bands from the top down,
///     panning intensity-coded bands from the left channel and applying MS to ordinary bands below the boundary.
///     `sf_right` is the right channel's scalefactors,
///     which under intensity stereo carry the per-band panning positions.
/// Why:
///     The alias-reduction and IMDCT stages expect two independent left and right spectra;
///     this stage is where the joint-stereo representation is undone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function process(header: FrameHeader, gi: [GranuleSideInfo, GranuleSideInfo],
///   sfRight: ScaleFactors, spectrum: GranuleSpectrum): void
/// ```
pub fn process(
    header: &FrameHeader,
    gi: &[GranuleSideInfo; 2],
    sf_right: &ScaleFactors,
    spectrum: &mut GranuleSpectrum,
) {
    // What: match the header's channel mode for joint stereo with its two enable bits; return for every other mode.
    // Why: plain stereo, dual mono and mono already hold independent channel spectra and need no undo.
    let ChannelMode::JointStereo {
        ms_stereo: ms,
        intensity_stereo: intensity,
    } = header.channel_mode
    else {
        return; // plain stereo / mono: nothing to undo
    };
    // What: split the two-channel array into mutable borrows of the left and right channel rows.
    // Why: Rust needs one mutable borrow per row to let this stage change both channels in place.
    let (a, b) = spectrum.lines.split_at_mut(1);
    // What: name the first row `l` and the second `r`.
    // Why: the rotation formulas and panning code read more clearly with left/right names.
    let (l, r) = (&mut a[0], &mut b[0]);
    // What: when intensity stereo is off, rotate the whole spectrum if MS is on and return.
    // Why: with only MS there are no band boundaries to find;
    // every line is mid/side.
    if !intensity {
        ms_lines(l, r, 0..GRANULE_LINES, ms);
        return;
    }

    // Intensity stereo. Walking DOWN from the top band, every band whose right
    // channel is all zero is intensity-coded: the left channel carries the sum and
    // the right channel's scalefactor is the panning position. The first band with
    // a non-zero right line is the intensity BOUND; it and everything below are
    // ordinary L/R (or M/S). Short blocks keep one bound PER WINDOW. The shape is
    // FFmpeg's `compute_stereo`, which the ISO vectors gate.
    // What: take the right channel's side information, which carries window shape and scalefac_compress.
    // Why: the granule-level intensity walk depends on the right channel's window switching, block type and mixed flag.
    let g1 = &gi[1];
    // What: decide whether this is an MPEG-2/2.5 low-sample-rate frame.
    // Why: the low-sample-rate rules use the MPEG-2 panning table and illegal-position meaning.
    let lsf = header.version != MpegVersion::V1;
    // What: recognize whether the right channel is a short block.
    // Why: short blocks keep one intensity boundary per window and use the short band offsets.
    let short = g1.window_switching && g1.block_type == BlockType::Short;
    // What: choose the long-band limit and the first short band for the walk.
    // Why: a long block walks 22 long bands and no short bands;
    // an all-short block walks all 12 short bands and no long bands;
    // a mixed block walks its long part (6 bands in LSF or 8 in MPEG-1) and its short bands from band 3.
    let (long_end, short_start) = match (short, g1.mixed_block) {
        (false, _) => (22, 13),
        (true, false) => (0, 0),
        (true, true) => (if lsf { 6 } else { 8 }, 3),
    };
    // Two MPEG-2 rules, each measured load-bearing on ISO l3-test45 / l3-test46
    // (both PASS at 1 LSB only with BOTH; drop the illegal-position rule and they
    // read 25.4 / 14.1 dB, drop the top-band rule and 37.7 / 35.4 dB):
    //
    //  * ILLEGAL positions: the largest value a band's position field can hold,
    //    2^slen - 1, means "not intensity" (ISO 13818-3; minimp3). FFmpeg does
    //    not apply this.
    //  * the TOP band (no position of its own) takes the band below's position
    //    only if that band is itself intensity-coded; otherwise the default
    //    centre position (3 for MPEG-1, 0 for MPEG-2) -- minimp3's rule. FFmpeg
    //    always copies band 20 / 11.
    // What: build the per-band illegal-position table for the version.
    // Why: MPEG-2 needs each band's all-ones value to recognize "not intensity",
    // while MPEG-1's position check is simply `sf < 7` and every stored sentinel is 0xFF.
    let lim = if lsf {
        super::scalefactors::lsf_intensity_illegal(g1)
    } else {
        // What: fill both arrays with 0xFF as the "no illegal value" sentinel for MPEG-1.
        // Why: MPEG-1 positions are valid only below 7, so the panning helper ignores this table there.
        ScaleFactors {
            long: [0xFF; 22],
            short: [[0xFF; 13]; 3],
        }
    };
    // `None` = an illegal position: the band is not intensity-coded.
    // What: the named helper `pan` maps a stored position and its illegal sentinel to panning gains.
    // Why: both short and long band walks ask the same question:
    // is this band intensity-coded, and if so what are its left and right multipliers?
    // What: choose the default centre position byte: 3 in MPEG-1 and 0 in MPEG-2.
    // Why: the top band uses this when the band below it is not intensity-coded.
    let default_pos: u8 = if lsf { 0 } else { 3 };

    // Short bands (reordered layout: band `i`, window `w`, line `f` lives at
    // `3·start + w + 3f`). The last band has no scalefactor and reuses band 11's.
    // What: take the short scalefactor-band offsets for this sample rate.
    // Why: each short band's line range in one window comes from consecutive offsets.
    let so = tables::sfb_short_offsets(header.sample_rate);
    // What: track, per short window, whether the walk has already found a band with nonzero right channel.
    // Why: above that boundary bands are intensity-coded and below it they are ordinary or MS;
    // short blocks keep one independent boundary per window.
    let mut nz_short = [false; 3];
    // What: walk short bands from band 12 down to the first short band.
    // Why: intensity stereo is identified from the top down:
    // the first band with a nonzero right line is the boundary.
    for i in (short_start..13).rev() {
        // What: read this band's start and width in one window.
        // Why: the reordered short layout puts frequency f of window w at `3 * start + w + 3 * f`.
        let (start, width) = (so[i] as usize, (so[i + 1] - so[i]) as usize);
        // What: use band 11's scalefactor for band 12, and this band's own otherwise.
        // Why: the last short band has no scalefactor field of its own.
        let sfi = if i == 12 { 11 } else { i };
        // What: walk the three short windows from 2 down to 0.
        // Why: each window has its own intensity boundary and its own panning position.
        for w in (0..3).rev() {
            // What: build a stride-3 iterator over this band's interleaved line indices for window w.
            // Why: the same sequence is checked for nonzero right lines and then either panned or MS-rotated.
            // In TS you'd write (pseudocode):
            // ```ts
            // const lines = rangeStep(3 * start + w, Math.min(3 * start + w + 3 * width, GRANULE_LINES), 3);
            // ```
            let first_line = 3 * start + w;
            let last_line = (first_line + 3 * width).min(GRANULE_LINES);
            let lines = (first_line..last_line).step_by(3);
            // What: only test for a boundary or pan this band while this window has not yet found a nonzero right line.
            // Why: once a nonzero right line appears, every lower band is ordinary or MS-coded.
            if !nz_short[w] {
                // What: check whether this band's right channel has any nonzero line.
                // Why: a nonzero right line makes this the intensity boundary;
                // it and lower bands are not intensity-coded.
                if any_right_nonzero(r, lines.clone()) {
                    // What: mark this window as below the intensity boundary.
                    // Why: all lower bands now skip intensity panning.
                    nz_short[w] = true;
                } else if let Some((v1, v2)) = {
                    // The top band has no position of its own.
                    // What: choose this band's stored position and illegal value.
                    // Why: band 12 takes band 11's position only if band 11 is intensity-coded;
                    // otherwise the top band uses the default centre position.
                    let (pos, ill) = if i == 12 {
                        // What: check whether band 11's right channel in this window has any nonzero line.
                        // Why: if band 11 is not intensity-coded,
                        // band 12 cannot borrow its (meaningless) position and uses the default centre.
                        let prev_first = 3 * so[11] as usize + w;
                        let prev_last =
                            (prev_first + 3 * (so[12] - so[11]) as usize).min(GRANULE_LINES);
                        let prev_nz = any_right_nonzero(r, (prev_first..prev_last).step_by(3));
                        // What: select band 11's position when band 11 is intensity-coded, or the default centre otherwise.
                        // Why: the top band has no field of its own in the bitstream.
                        if prev_nz {
                            (default_pos, 0xFF)
                        } else {
                            (sf_right.short[w][11], lim.short[w][11])
                        }
                    } else {
                        // What: use this band's own stored position and its illegal sentinel.
                        // Why: bands 0 through 11 carry their own scalefactor field.
                        (sf_right.short[w][sfi], lim.short[w][sfi])
                    };
                    // What: turn the position into a pair of gains, or `None` for an illegal position.
                    // Why: only a legal position means this band is intensity-coded.
                    pan(lsf, g1.scalefac_compress, pos, ill)
                } {
                    // What: pan every line of this band in this window from the left channel.
                    // Why: intensity stereo carries the signal in the left channel and reconstructs the right by a gain ratio.
                    for j in lines {
                        // What: save the left line before changing it.
                        // Why: the right channel uses the original left value multiplied by its gain.
                        let x = l[j];
                        // What: scale the left channel by its panning gain.
                        // Why: one channel is attenuated by the position.
                        l[j] = x * v1;
                        // What: reconstruct the right channel from the same left value times its gain.
                        // Why: intensity stereo stores no separate right spectrum in this band.
                        r[j] = x * v2;
                    }
                    // What: continue to the next window without applying MS to this band.
                    // Why: an intensity-coded band was reconstructed from the left channel and is not mid/side coded.
                    continue;
                }
            }
            // What: undo MS on this band's lines when MS stereo is enabled.
            // Why: bands at or below the intensity boundary may still be mid/side coded.
            ms_lines(l, r, lines, ms);
        }
    }

    // Long bands. Band 21 has no scalefactor and reuses band 20's.
    // What: take the long scalefactor-band offsets for this sample rate.
    // Why: each long band's line range comes from consecutive offsets.
    let lo = tables::sfb_long_offsets(header.sample_rate);
    // What: start the long walk already below the boundary if any short window found a nonzero right line.
    // Why: when the short part has a nonzero right line,
    // all long bands below it are below the intensity boundary and are not intensity-coded.
    let mut nz = nz_short.contains(&true);
    // What: walk long bands from the top of the long part down to band 0.
    // Why: the first band with a nonzero right line is the intensity boundary, as in the short walk.
    for i in (0..long_end).rev() {
        // What: build the line range of this long band, clamped to the spectrum length.
        // Why: band offsets come from a shared table and the last band ends at 576.
        let lines = (lo[i] as usize).min(GRANULE_LINES)..(lo[i + 1] as usize).min(GRANULE_LINES);
        // What: only test for a boundary or pan while no nonzero right line has been seen yet.
        // Why: once the boundary is crossed, all lower bands are ordinary or MS-coded.
        if !nz {
            // What: check whether this band's right channel has any nonzero line.
            // Why: a nonzero right line marks the intensity boundary;
            // this band and all lower bands are not intensity-coded.
            if any_nonzero(&r[lines.clone()]) {
                // What: mark that the boundary has been found.
                // Why: lower bands skip further intensity checks.
                nz = true;
            } else if let Some((v1, v2)) = {
                // What: choose this band's position and illegal sentinel.
                // Why: band 21 has no scalefactor field and takes band 20's position only when band 20 is intensity-coded.
                let (pos, ill) = if i == 21 {
                    // What: read the line range of band 20.
                    // Why: band 21's position depends on whether band 20 is intensity-coded.
                    let low = (lo[20] as usize).min(GRANULE_LINES);
                    let high = (lo[21] as usize).min(GRANULE_LINES);
                    // What: check whether band 20's right channel is nonzero.
                    // Why: a nonzero band 20 means band 20 is the boundary and band 21 uses the default centre position.
                    if any_nonzero(&r[low..high]) {
                        (default_pos, 0xFF)
                    } else {
                        // What: reuse band 20's position and illegal sentinel when band 20 is intensity-coded.
                        // Why: the top band has no separate scalefactor field.
                        (sf_right.long[20], lim.long[20])
                    }
                } else {
                    // What: apply the same top-band reuse rule when this band is band 21 in the `else` branch.
                    // Why: the branch is unreachable here because `i == 21` was handled above,
                    // but the index is kept explicit for band 20 and lower.
                    let k = if i == 21 { 20 } else { i };
                    // What: read this band's stored position and illegal sentinel.
                    // Why: bands below 21 index their own scalefactor slot.
                    (sf_right.long[k], lim.long[k])
                };
                // What: turn the position into a pair of panning gains, or `None` for an illegal position.
                // Why: only a legal position means this band is intensity-coded.
                pan(lsf, g1.scalefac_compress, pos, ill)
            } {
                // What: pan every line of this long band from the left channel.
                // Why: intensity stereo reconstructs the right channel from the left with per-band gains.
                for j in lines {
                    // What: save the left line before changing it.
                    // Why: the right channel needs the original left value.
                    let x = l[j];
                    // What: scale the left channel by its panning gain.
                    // Why: the position's ratio splits the energy between the two speakers.
                    l[j] = x * v1;
                    // What: reconstruct the right channel from the same left value times its gain.
                    // Why: no separate right spectrum exists in an intensity-coded band.
                    r[j] = x * v2;
                }
                // What: continue to the next lower band without MS on this band.
                // Why: this band was reconstructed from the left channel, not stored mid/side.
                continue;
            }
        }
        // What: undo MS on this long band's lines when MS stereo is enabled.
        // Why: bands at or below the intensity boundary may be mid/side coded.
        ms_lines(l, r, lines, ms);
    }
}

/// The tests of joint-stereo reconstruction,
/// kept beside the source in a sidecar file.
#[cfg(test)]
#[path = "stereo_tests.rs"]
mod tests;
