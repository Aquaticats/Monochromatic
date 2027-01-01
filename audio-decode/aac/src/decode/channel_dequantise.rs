//! Dequantisation of one channel's spectral bands.
//!
//! What:
//!     `dequantise_bands` finishes one channel's spectrum after the Huffman
//!     decoder has read the band codebooks.
//!     It applies the pulse tool to the
//!     quantised integers when a pulse was present,
//!     writes zeros for zero and
//!     intensity bands and for the tail above the last coded band,
//!     fills
//!     perceptual-noise bands with the reference generator's noise at their
//!     coded energy,
//!     turns every regular band's integers into floats
//!     (`sign(q) * |q|^(4/3) * 2^(0.25 * (scalefactor - 100))`),
//!     and leaves
//!     bands the fused spectral decoder already dequantised untouched.
//! Why:
//!     AAC does not code spectral magnitudes linearly.
//!     A band stores integers
//!     under a 4/3 power curve and one scalefactor per band:
//!     a quantised integer 8 stands for magnitude `8^(4/3) = 16`,
//!     and a
//!     scalefactor 104 multiplies that by `2^((104 - 100)/4) = 2`,
//!     giving a
//!     spectral coefficient of about 32.
//!     Noise bands store only an energy
//!     code,
//!     and intensity bands store only a position for the right channel,
//!     so each needs its own fill rather than the regular formula.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function dequantiseBands(info, swb, maxSfb, cd, quant, fused, pulse, pow43, rng): void
//! ```

/// What:
///     `ChannelData` is the per-channel output record this function writes
///     (`band_type`,
///     `sfo`,
///     `tns`,
///     `coeffs`,
///     `quant`);
///     `Pulse` is the parsed pulse-tool list of up to four positions and
///     amplitudes;
///     `lcg_random` advances the linear-congruential generator that produces
///     perceptual-noise samples.
/// Why:
///     The file is split by role:
///     this module owns the band-filling pass and
///     reads the channel record,
///     the pulse syntax and the noise step that sit
///     in `channel.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ChannelData, Pulse, lcgRandom } from './channel.ts';
/// ```
use super::channel::{
    ChannelData,
    Pulse,
    lcg_random,
};
/// What:
///     The three band markers `dequantise_bands` treats specially:
///     `INTENSITY_HCB2` (14) and `INTENSITY_HCB` (15) mark intensity-stereo
///     bands whose right-channel values are rebuilt later from the left
///     channel by `apply_is`;
///     `NOISE_HCB` (13) marks a perceptual-noise band
///     whose samples are generated here;
///     `ZERO_HCB` (0) marks a band with no
///     coded coefficients.
/// Why:
///     The band-type array stores codebook numbers (1..=11) and these markers
///     in the same `u8` slots,
///     so the dequantiser compares each slot with
///     these names instead of adding fields to the band table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { INTENSITY_HCB2, NOISE_HCB, ZERO_HCB } from '../codebook.ts';
/// ```
use crate::codebook::{
    INTENSITY_HCB2,
    NOISE_HCB,
    ZERO_HCB,
};
/// What:
///     `IcsInfo` is the window and band layout of the block:
///     how many windows
///     and groups it has,
///     how many windows each group holds,
///     and whether the
///     block is eight short windows or one long window.
/// Why:
///     A band's coefficients occupy one slice per window in a group,
///     and the
///     group lengths plus the short/long flag say which slices share the same
///     codebook and scalefactor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { IcsInfo } from '../ics.ts';
/// ```
use crate::ics::IcsInfo;

/// What:
///     `dequantise_bands` turns the quantised band data of one channel into
///     the floating spectrum `cd.coeffs`,
///     in five passes over the block:
///     1.
///     apply pulse-tool edits to the integer scratch (`quant`),
///     2.
///     zero the un-coded tail above `swb[max_sfb]` in every window,
///     3.
///     zero zero-coded and intensity-coded bands,
///     4.
///     fill perceptual-noise bands with LCG noise normalised to the band's
///        coded energy,
///     5.
///     multiply each remaining regular band by `|q|^(4/3) * gain`.
///     Bands already marked in `fused` were dequantised while their Huffman
///     tuples were decoded and are skipped in step 5.
/// Why:
///     This is the step that restores real magnitudes to AAC's compressed
///     integers.
///     It runs after `decode_ics` because the pulse tool edits the
///     integers before the 4/3 power curve,
///     and before the stereo tools
///     because M/S and intensity work on true amplitudes.
///     Each coefficient
///     gets exactly one write so the buffer does not need clearing first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dequantiseBands(info: IcsInfo, swb: number[], maxSfb: number, cd: ChannelData,
///   quant: number[], fused: boolean[], pulse: Pulse | null, pow43: number[], rng: { value: number }): void
/// ```
pub(crate) fn dequantise_bands(
    info: &IcsInfo,
    swb: &[u16],
    max_sfb: usize,
    cd: &mut ChannelData,
    quant: &mut [i32],
    fused: &[bool; 128],
    pulse: Option<&Pulse>,
    pow43: &[f32],
    rng: &mut u32,
) {
    // Pulses add to single long-window coefficients of regular bands, away
    // from zero. A block without pulses skips this whole pass.
    if let Some(p) = pulse {
        // `band` walks the scalefactor-band table upward to find the band
        // owning the current pulse position.
        let mut band = 0usize;
        // `0..p.n` visits only the pulse entries the syntax actually stored.
        for i in 0..p.n {
            // `p.pos[i]` is the spectral line of this pulse.
            let k = p.pos[i];
            // Advance while the next band boundary is still at or before `k`;
            // `as usize` narrows the u16 boundary for slice indexing.
            while swb[band + 1] as usize <= k {
                // Step to the next band; the syntax guarantees `k` lies below
                // the final boundary.
                band += 1;
            }
            // `cd.band_type[band]` returns the codebook or marker of the band
            // containing the pulse.
            let bt = cd.band_type[band];
            // Pulses only apply to regular Huffman-coded bands: zero, noise
            // and intensity bands have no integer spectrum to edit.
            if bt == ZERO_HCB || bt == NOISE_HCB || bt >= INTENSITY_HCB2 {
                // Leave the marker band alone; its own fill below handles it.
                continue;
            }
            // Positive quantised values get the amplitude added to the same
            // sign; `quant[k]` is read again to test its sign.
            if quant[k] > 0 {
                // Add the 4-bit pulse amplitude in place.
                quant[k] += p.amp[i];
            } else {
                // Negative (or zero) values take the amplitude on the negative side.
                quant[k] -= p.amp[i];
            }
        }
    }

    // Every coefficient gets exactly one write: coded bands are dequantised or
    // noise-filled below, and only the uncoded spans - zero / intensity bands
    // and each window's tail above swb[max_sfb] - are zeroed. (Zeroing all
    // 1024 first, then overwriting the coded bands, was a 4 KB memset per
    // channel per frame.)
    // `win_len` is the usable length of one window: eight short windows each
    // occupy 128 slots of the 1024-entry spectrum; one long window occupies
    // the whole owned buffer (1024 slots, including the extra slots of a
    // 960-sample stream below its table end).
    let win_len = if info.num_windows == 8 {
        128
    } else {
        cd.coeffs.len()
    };
    // `top` is the first coefficient above the last coded scalefactor band;
    // `swb[max_sfb]` is the end boundary of band max_sfb - 1.
    let top = swb[max_sfb] as usize;
    // `dequant_wbase` counts completed windows so group g's first window is
    // `dequant_wbase`; `base = window_index * 128` is its slice offset.
    let mut dequant_wbase = 0usize;
    // `enumerate` gives the group index `g` (which selects its
    // `band_type`/`sfo` row at `g * max_sfb + sfb`) while the value is its
    // window count; `&group_len` borrows the u8 count without copying it.
    for (g, &group_len) in info
        .window_group_length
        .iter()
        .enumerate()
        .take(info.num_window_groups)
    {
        // `as usize` widens the per-group window count for arithmetic.
        let glen = group_len as usize;
        // Zero each window's tail above the highest coded band.
        // `0..glen` visits every window in this group.
        for w in 0..glen {
            // Offset of window `w` in the group in the 1024-float spectrum.
            let base = (dequant_wbase + w) * 128;
            // `a..b` is a half-open range; `fill(0.0)` writes zeros into it
            // without a per-sample loop. The slice runs from `top` to the end
            // of this window (`win_len`, 128 for short windows or the whole
            // buffer for a long one).
            cd.coeffs[base + top..base + win_len].fill(0.0);
        }
        // Visit every scalefactor band in this group; all windows of a group
        // share one band type and one scalefactor per band.
        for sfb in 0..max_sfb {
            // Index into the flattened group-band metadata arrays.
            let idx = g * max_sfb + sfb;
            // `cd.band_type[idx]` is the 4-bit codebook or special marker.
            let cb = cd.band_type[idx];
            // Zero bands and both intensity markers (14 and 15) receive zero
            // coefficients here. The right channel of an intensity band is
            // filled later by intensity stereo from the left channel.
            if cb == ZERO_HCB || cb >= INTENSITY_HCB2 {
                // `(s, e)` borrows the band's start and end coefficient.
                let (s, e) = (swb[sfb] as usize, swb[sfb + 1] as usize);
                // Zero each window's band slice.
                for w in 0..glen {
                    // Base offset of window w in this group.
                    let base = (dequant_wbase + w) * 128;
                    // `a..b` half-open slice; `fill(0.0)` silences it.
                    cd.coeffs[base + s..base + e].fill(0.0);
                }
                // Move to the next band; its metadata is already handled.
                continue;
            }
            // `(s, e)` are the band boundaries shared by the noise and
            // regular branches below.
            let (s, e) = (swb[sfb] as usize, swb[sfb + 1] as usize);
            // A noise band stores an energy code in `cd.sfo[idx]` instead of
            // coefficients.
            if cb == NOISE_HCB {
                // `g_amp` is the target amplitude scale:
                // `2^(0.25 * energy_code)`. Example: energy code 20 gives
                // `2^5 = 32`, and a four-coefficient band then gets RMS
                // `32 / sqrt(4) = 16` because the scaling below makes the
                // band's total sum of squares `g_amp^2`.
                // `2f32.powf(x)` computes 2 to a fractional power in f32;
                // `as f32` converts the signed integer energy code to float.
                let g_amp = 2f32.powf(0.25 * cd.sfo[idx] as f32);
                // Every window in the group gets its own noise band.
                for w in 0..glen {
                    // Base offset of window w.
                    let base = (dequant_wbase + w) * 128;
                    // `&mut` borrows the band slice so the next loops write
                    // its samples in place.
                    let band = &mut cd.coeffs[base + s..base + e];
                    // Fill the band with signed noise from the shared LCG.
                    // `iter_mut` lends each sample slot for writing.
                    for v in band.iter_mut() {
                        // `*rng` reads the generator state and the assignment
                        // stores the next state; `*` dereferences the &mut u32.
                        *rng = lcg_random(*rng);
                        // What: the `as i32` cast below reinterprets the
                        // u32 generator word as a two's-complement signed
                        // integer, and then `as f32` converts that signed value
                        // to a float.
                        // Why: the reference decoder uses the raw 32-bit word
                        // as a signed sample so noise is zero-mean and matches
                        // bit for bit.
                        // Gotcha: the cast is deliberately wrapping; the lint
                        // would forbid it, so the attribute explains why it is
                        // exact here.
                        #[allow(
                            clippy::cast_possible_wrap,
                            reason = "the reference generator reinterprets its u32 state as signed"
                        )]
                        let signed = *rng as i32;
                        // `as f32` converts the signed integer word into the
                        // decoder's float sample type.
                        *v = signed as f32;
                    }
                    // `energy: f32` accumulates the summed squares of the raw
                    // noise values; the type annotation names f32 explicitly
                    // because `0.0` alone would default to f64.
                    let mut energy: f32 = 0.0;
                    // Sum of squares over the band: `iter()` borrows each
                    // sample read-only.
                    for v in band.iter() {
                        // `*v * *v` squares the borrowed sample.
                        energy += *v * *v;
                    }
                    // Scale factor that gives the band total energy `g_amp^2`:
                    // dividing the target amplitude by the current RMS over
                    // the band makes `sum((scale * v)^2) = g_amp^2`.
                    let scale = g_amp / energy.sqrt();
                    // Apply the scale to every sample in place.
                    for v in band.iter_mut() {
                        // `*v *= scale` multiplies the slot by the scale.
                        *v *= scale;
                    }
                }
                // Next band.
                continue;
            }
            // A fused band was already dequantised into `cd.coeffs` while its
            // Huffman tuples were decoded (`decode_ics` with no pulse). It
            // needs no second write.
            if fused[idx] {
                // Skip the regular dequantisation below.
                continue;
            }
            // Scalefactor gain `2^(0.25 * (sf - 100))`, looked up in the
            // precomputed table (example: sf 104 -> 2, sf 96 -> 2^-1 = 0.5).
            let gain = crate::dsp::sf_gain(cd.sfo[idx]);
            // Dequantise every window's copy of this band from the integer
            // scratch into the float spectrum.
            for w in 0..glen {
                // Base offset of window w.
                let base = (dequant_wbase + w) * 128;
                // `(out, quant_band)` borrows the float output slice and the
                // integer input slice side by side. The leading `&mut` / `&`
                // state that one is written and the other only read.
                let (out, quant_band) = (
                    &mut cd.coeffs[base + s..base + e],
                    &quant[base + s..base + e],
                );
                // `zip` walks both slices in step; `&q` copies the small
                // integer out of the shared borrow for the call.
                for (c, &q) in out.iter_mut().zip(quant_band) {
                    // `dequant_with` applies `sign(q) * |q|^(4/3)` using the
                    // shared table (or the formula for magnitudes past it);
                    // multiplying by `gain` applies the band's scalefactor.
                    *c = crate::dsp::dequant_with(pow43, q) * gain;
                }
            }
        }
        // Advance past this group's windows so the next group starts after
        // them.
        dequant_wbase += glen;
    }
}
