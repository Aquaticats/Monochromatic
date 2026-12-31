//! Dequantisation of one channel's spectral bands.
//!
//! What:
//!     `dequantise_bands` applies pulse edits to the quantised integers,
//!     zeroes zero and intensity bands
//!     and the tail above the last band,
//!     fills PNS noise bands with the reference generator's noise,
//!     and multiplies every other band by `2^(0.25 * (scalefactor - 100))` after the `|q|^(4/3)` magnitude curve.
//! Why:
//!     AAC codes magnitudes with a power law,
//!     not linearly:
//!     a quantised value of 8 means about 8^(4/3) = 16.0,
//!     and a scalefactor 104 means 2^(1) = 2.0 times the amplitude,
//!     so the decoder must undo both factors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function dequantiseBands(info, swb, maxSfb, cd, quant, fused, pulse, pow43, rng): void
//! ```

/// What:
///     `ChannelData`,
///     `Pulse` and the PNS random step the dequantiser reads.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ../channel.ts
/// ```
use super::channel::{
    ChannelData,
    Pulse,
    lcg_random,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::codebook::{
    INTENSITY_HCB2,
    NOISE_HCB,
    ZERO_HCB,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::ics::IcsInfo;

/// What:
///     a function of this module.
/// Why:
///     another function here calls it for its step of decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function name(...) { /* ... */ }
/// ```
pub(crate) fn dequantise_bands(
    info: &IcsInfo,
    swb: &[u16],
    max_sfb: usize,
    cd: &mut ChannelData,
    quant: &mut Vec<i32>,
    fused: &[bool; 128],
    pulse: Option<&Pulse>,
    pow43: &[f32],
    rng: &mut u32,
) {
    // Pulses add to single long-window coefficients of regular bands, away from 0.
    if let Some(p) = pulse {
        let mut band = 0usize;
        for i in 0..p.n {
            let k = p.pos[i];
            while swb[band + 1] as usize <= k {
                band += 1;
            }
            let bt = cd.band_type[band];
            if bt == ZERO_HCB || bt == NOISE_HCB || bt >= INTENSITY_HCB2 {
                continue;
            }
            if quant[k] > 0 {
                quant[k] += p.amp[i];
            } else {
                quant[k] -= p.amp[i];
            }
        }
    }

    // Every coefficient gets exactly one write: coded bands are dequantised or
    // noise-filled below, and only the uncoded spans - zero / intensity bands
    // and each window's tail above swb[max_sfb] - are zeroed. (Zeroing all
    // 1024 first, then overwriting the coded bands, was a 4 KB memset per
    // channel per frame.)
    let win_len = if info.num_windows == 8 {
        128
    } else {
        cd.coeffs.len()
    };
    let top = swb[max_sfb] as usize;
    let mut dequant_wbase = 0usize;
    for (g, &group_len) in info
        .window_group_length
        .iter()
        .enumerate()
        .take(info.num_window_groups)
    {
        let glen = group_len as usize;
        for w in 0..glen {
            let base = (dequant_wbase + w) * 128;
            cd.coeffs[base + top..base + win_len].fill(0.0);
        }
        for sfb in 0..max_sfb {
            let idx = g * max_sfb + sfb;
            let cb = cd.band_type[idx];
            if cb == ZERO_HCB || cb >= INTENSITY_HCB2 {
                let (s, e) = (swb[sfb] as usize, swb[sfb + 1] as usize);
                crate::prof::bump(crate::prof::Counter::ZeroCoeffs, glen * (e - s));
                for w in 0..glen {
                    let base = (dequant_wbase + w) * 128;
                    cd.coeffs[base + s..base + e].fill(0.0);
                }
                continue;
            }
            let (s, e) = (swb[sfb] as usize, swb[sfb + 1] as usize);
            if cb == NOISE_HCB {
                crate::prof::bump(crate::prof::Counter::PnsCoeffs, glen * (e - s));
                let g_amp = 2f32.powf(0.25 * cd.sfo[idx] as f32);
                for w in 0..glen {
                    let base = (dequant_wbase + w) * 128;
                    let band = &mut cd.coeffs[base + s..base + e];
                    for v in band.iter_mut() {
                        *rng = lcg_random(*rng);
                        #[allow(
                            clippy::cast_possible_wrap,
                            reason = "the reference generator reinterprets its u32 state as signed"
                        )]
                        let signed = *rng as i32;
                        *v = signed as f32;
                    }
                    let mut energy: f32 = 0.0;
                    for v in band.iter() {
                        energy += *v * *v;
                    }
                    let scale = g_amp / energy.sqrt();
                    for v in band.iter_mut() {
                        *v *= scale;
                    }
                }
                continue;
            }
            if fused[idx] {
                continue;
            }
            let gain = crate::dsp::sf_gain(cd.sfo[idx]);
            for w in 0..glen {
                let base = (dequant_wbase + w) * 128;
                let (out, quant_band) = (
                    &mut cd.coeffs[base + s..base + e],
                    &quant[base + s..base + e],
                );
                for (c, &q) in out.iter_mut().zip(quant_band) {
                    *c = crate::dsp::dequant_with(pow43, q) * gain;
                }
            }
        }
        dequant_wbase += glen;
    }
    cd.quant = std::mem::take(quant);
}
