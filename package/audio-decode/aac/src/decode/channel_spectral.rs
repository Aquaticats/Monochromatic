//! Reading one `individual_channel_stream` from `global_gain` to a dequantised spectrum.
//!
//! What:
//!     `decode_ics` reads the 8-bit global gain,
//!     the channel side information when the window is not shared,
//!     the section table that assigns a Huffman codebook to each band,
//!     the scalefactors (or intensity positions
//!     or noise energies),
//!     the optional pulse,
//!     TNS and gain-control data,
//!     and the Huffman-coded spectral tuples.
//!     When there is no pulse tool it dequantises coded bands while decoding;
//!     otherwise it keeps integers in the scratch buffer and lets `dequantise_bands` finish.
//! Why:
//!     This is the per-channel hot path of an AAC frame:
//!     one call per channel per packet fills the spectrum the spectral tools and inverse MDCT read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function decodeIcs(r: BitReader, sx: Syntax, ics: Ics, cd: ChannelData, commonWindow: boolean, rng: { value: number }): void
//! ```

/// What:
///     the channel state types and helpers the spectral reader updates.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ./channel.ts
/// ```
use super::channel::{
    ChannelData,
    Ics,
    Pulse,
    Syntax,
    parse_ics_info,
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
use super::channel_tns::{
    Tns,
    parse_tns,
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
use crate::bits::BitReader;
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
    CODEBOOKS,
    INTENSITY_HCB,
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
use crate::ics::WindowSequence;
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
use crate::tables::SCALEFACTOR_BOOK;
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
use crate::{
    Error,
    Result,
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
use super::channel::skip_gain_control;

/// `individual_channel_stream()` from `global_gain` to dequantised spectrum.
pub fn decode_ics(
    r: &mut BitReader,
    sx: &Syntax,
    ics: &mut Ics,
    cd: &mut ChannelData,
    common_window: bool,
    rng: &mut u32,
) -> Result<()> {
    let prof_ics = crate::prof::scope(crate::prof::Stage::DecIcs);
    let global_gain = r.read_i32(8)?;
    if !common_window {
        parse_ics_info(r, sx, ics)?;
    }
    let info = &ics.info;
    let max_sfb = info.max_sfb as usize;
    let short = info.window_sequence == WindowSequence::EightShort;

    // section_data
    let bits = if short { 3 } else { 5 };
    let esc = (1u32 << bits) - 1;
    cd.band_type = [0; 128];
    for g in 0..info.num_window_groups {
        let mut k = 0usize;
        while k < max_sfb {
            let cb = r.read_u8(4)?;
            if cb == 12 {
                return Err(Error::invalid("aac: invalid band type 12"));
            }
            let mut end = k;
            loop {
                let incr = r.read_bits(bits)?;
                end += incr as usize;
                if end > max_sfb {
                    return Err(Error::invalid("aac: section overruns max_sfb"));
                }
                if incr != esc {
                    break;
                }
            }
            for b in k..end {
                cd.band_type[g * max_sfb + b] = cb;
            }
            k = end;
        }
    }

    // scale_factor_data
    let (mut off0, mut off1, mut off2) = (global_gain, global_gain - 90, 0i32);
    let mut noise_flag = true;
    for g in 0..info.num_window_groups {
        for sfb in 0..max_sfb {
            let idx = g * max_sfb + sfb;
            match cd.band_type[idx] {
                ZERO_HCB => cd.sfo[idx] = 0,
                INTENSITY_HCB | INTENSITY_HCB2 => {
                    off2 += i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                    // Intensity positions and noise energies share the
                    // regular scalefactor's dynamic range (0..=255 there, so
                    // a gain of 2^(-100/4)..2^(155/4)). FFmpeg clips values
                    // outside it and reports the case as unimplemented; only
                    // a damaged frame reaches it, and a clipped noise band at
                    // 2^(155/4) decodes ~10^4 over full scale. Refuse the
                    // frame instead, like an out-of-range scalefactor.
                    if !(-155..=100).contains(&off2) {
                        return Err(Error::invalid("aac: intensity position out of range"));
                    }
                    cd.sfo[idx] = off2;
                }
                NOISE_HCB => {
                    if noise_flag {
                        noise_flag = false;
                        off1 += r.read_i32(9)? - 256;
                    } else {
                        off1 += i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                    }
                    if !(-100..=155).contains(&off1) {
                        return Err(Error::invalid("aac: noise energy out of range"));
                    }
                    cd.sfo[idx] = off1;
                }
                _ => {
                    off0 += i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                    if !(0..=255).contains(&off0) {
                        return Err(Error::invalid("aac: scalefactor out of range"));
                    }
                    cd.sfo[idx] = off0;
                }
            }
        }
    }

    // pulse / tns / gain control
    let mut pulse = None;
    cd.tns = Tns::default();
    if !sx.eld() && r.read_bool()? {
        if short {
            return Err(Error::invalid(
                "aac: pulse tool not allowed in eight short sequence",
            ));
        }
        let n = r.read_bits(2)? as usize + 1;
        let start = r.read_bits(6)? as usize;
        if start >= info.num_swb {
            return Err(Error::invalid("aac: pulse data corrupt"));
        }
        let limit = ics.swb[info.num_swb] as usize;
        let mut p = Pulse {
            pos: [0; 4],
            amp: [0; 4],
            n,
        };
        p.pos[0] = ics.swb[start] as usize + r.read_bits(5)? as usize;
        if p.pos[0] >= limit {
            return Err(Error::invalid("aac: pulse data corrupt"));
        }
        p.amp[0] = r.read_i32(4)?;
        for i in 1..n {
            p.pos[i] = r.read_bits(5)? as usize + p.pos[i - 1];
            if p.pos[i] >= limit {
                return Err(Error::invalid("aac: pulse data corrupt"));
            }
            p.amp[i] = r.read_i32(4)?;
        }
        pulse = Some(p);
    }
    let tns_present = r.read_bool()?;
    if tns_present && !sx.er() {
        cd.tns = parse_tns(r, sx, info)?;
    }
    if !sx.eld() && r.read_bool()? {
        skip_gain_control(r, info.window_sequence)?;
    }
    if tns_present && sx.er() {
        cd.tns = parse_tns(r, sx, info)?;
    }

    // spectral_data (integers first, so pulses stay exact)
    drop(prof_ics); // the stages must not nest, or shares double-count
    let prof_spec = crate::prof::scope(crate::prof::Stage::DecSpectral);
    crate::prof::bump(crate::prof::Counter::ChannelFrames, 1);
    crate::prof::bump(crate::prof::Counter::ShortFrames, usize::from(short));
    crate::prof::bump(
        crate::prof::Counter::TnsChannels,
        usize::from(cd.tns.present),
    );
    let swb = ics.swb;
    // Taken for the call (a failed frame just reallocates it next time).
    let mut quant = std::mem::take(&mut cd.quant);
    quant.resize(1024, 0);
    // Without pulses (which edit the integers before dequantisation) a coded
    // band is dequantised as it is decoded, straight into the coefficients:
    // the same `dequant_with(q) * gain` on the same integers, minus a pass over
    // the integer scratch. `fused[idx]` marks the bands done that way.
    let fuse = pulse.is_none();
    let mut fused = [false; 128];
    let pow43 = crate::dsp::pow43_table();
    let small = super::spectral::SmallPow43::get();
    let mut wbase = 0usize;
    for g in 0..info.num_window_groups {
        let glen = info.window_group_length[g] as usize;
        for sfb in 0..max_sfb {
            let cb = cd.band_type[g * max_sfb + sfb];
            if cb == ZERO_HCB || cb == NOISE_HCB || cb >= INTENSITY_HCB2 {
                continue;
            }
            let (s, e) = (swb[sfb] as usize, swb[sfb + 1] as usize);
            let meta = match CODEBOOKS.get(cb as usize) {
                Some(book) => book,
                None => return Err(Error::invalid("aac: bad spectral codebook")),
            };
            let fb = super::spectral::fast_book(cb);
            let dim = meta.dim as usize;
            crate::prof::bump(crate::prof::Counter::Codewords, glen * (e - s) / dim);
            crate::prof::bump(crate::prof::Counter::CodedCoeffs, glen * (e - s));
            // Whole tuples only (band widths are multiples of 4 in every table).
            let n = (e - s) / dim * dim;
            if fuse && n == e - s {
                let idx = g * max_sfb + sfb;
                fused[idx] = true;
                let gain = crate::dsp::sf_gain(cd.sfo[idx]);
                for w in 0..glen {
                    let base = (wbase + w) * 128;
                    let out = &mut cd.coeffs[base + s..base + e];
                    if dim == 4 {
                        super::spectral::decode_run_dequant::<4>(
                            cb, fb, r, out, gain, small, pow43,
                        )?;
                    } else {
                        super::spectral::decode_run_dequant::<2>(
                            cb, fb, r, out, gain, small, pow43,
                        )?;
                    }
                }
                continue;
            }
            for w in 0..glen {
                let base = (wbase + w) * 128;
                let out = &mut quant[base + s..base + s + n];
                if dim == 4 {
                    super::spectral::decode_run::<4>(cb, fb, r, out)?;
                } else {
                    super::spectral::decode_run::<2>(cb, fb, r, out)?;
                }
            }
        }
        wbase += glen;
    }

    drop(prof_spec); // the stages must not nest, or shares double-count
    let _prof = crate::prof::scope(crate::prof::Stage::DecDequant);
    super::channel_dequantise::dequantise_bands(
        info,
        swb,
        max_sfb,
        cd,
        &mut quant,
        &fused,
        pulse.as_ref(),
        pow43,
        rng,
    );
    cd.quant = quant;
    return Ok(());
}
