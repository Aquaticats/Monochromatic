//! Reading one `individual_channel_stream` from `global_gain` to a dequantised spectrum.
//!
//! What:
//!     `decode_ics` reads the 8-bit global gain,
//!     then the channel's window
//!     layout when the pair does not share one (`parse_ics_info`),
//!     then the
//!     section table assigning a Huffman codebook to every scalefactor band,
//!     the scalefactor deltas (or intensity positions or noise energies),
//!     the
//!     optional pulse tool,
//!     TNS data and gain-control data,
//!     and finally the
//!     Huffman-coded spectral tuples.
//!     With no pulse tool a coded band is
//!     dequantised while it is decoded;
//!     with pulses it is decoded to integers
//!     in the scratch buffer so the pulses can edit the integers before the
//!     `|q|^(4/3)` curve is applied by `dequantise_bands`.
//! Why:
//!     This is the per-channel hot path of a frame:
//!     one call per channel per
//!     packet fills the floating spectrum that TNS,
//!     M/S,
//!     intensity,
//!     prediction,
//!     coupling and the inverse transform later read.
//!     The order of fields is
//!     fixed by ISO/IEC 14496-3 §4.4.2.7 (`individual_channel_stream`) and the
//!     ER variant;
//!     explaining each field beside the line that reads it keeps
//!     the bit positions easy to check.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function decodeIcs(r: BitReader, sx: Syntax, ics: Ics, cd: ChannelData, commonWindow: boolean, rng: { value: number }): void
//! ```

/// What:
///     `ChannelData` is the channel payload written here (`band_type`,
///     `sfo`,
///     `tns`,
///     `coeffs`,
///     `quant`);
///     `Ics` is the side information that
///     `parse_ics_info` updates and the later stages read;
///     `Pulse` is the
///     record built when the pulse tool is present;
///     `Syntax` supplies the profile,
///     sampling-frequency index and frame
///     length;
///     `parse_ics_info` reads `ics_info()` when the pair does not
///     share a window.
/// Why:
///     The module is split by role:
///     this file reads one channel stream and
///     its neighbours hold the channel records (`channel.rs`),
///     the TNS
///     parser (`channel_tns.rs`) and the dequantiser
///     (`channel_dequantise.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ChannelData, Ics, Pulse, Syntax, parseIcsInfo } from './channel.ts';
/// ```
use super::channel::{
    ChannelData,
    Ics,
    Pulse,
    Syntax,
    parse_ics_info,
};
/// What:
///     `Tns` is the record the default empty TNS state is built from and
///     `parse_tns` reads a present TNS payload into it.
/// Why:
///     A channel frame always resets its TNS record to empty before reading
///     the `tns_data_present` bit;
///     when the bit is set the parser fills the
///     record in profile-specific order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Tns, parseTns } from './channel_tns.ts';
/// ```
use super::channel_tns::{
    Tns,
    parse_tns,
};
/// What:
///     `BitReader` is the MSB-first cursor over one AAC access unit.
/// Why:
///     The spectral parser reads fields of 1,
///     3,
///     4,
///     5,
///     6 and 9 bits in exact
///     bitstream order and threads one mutable reader through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `CODEBOOKS` is the metadata table for codebook numbers 0..=11:
///     tuple
///     dimension,
///     signedness,
///     largest magnitude and whether escapes exist;
///     `INTENSITY_HCB` (15) and `INTENSITY_HCB2` (14) mark intensity-stereo
///     bands;
///     `NOISE_HCB` (13) marks a perceptual-noise band;
///     `ZERO_HCB` (0)
///     marks an all-zero band.
/// Why:
///     The section parser stores raw codebook numbers into `band_type`;
///     the
///     scalefactor loop branches on the markers,
///     and spectral decoding looks
///     up the tuple dimension from `CODEBOOKS` for each real codebook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { CODEBOOKS, INTENSITY_HCB, INTENSITY_HCB2, NOISE_HCB, ZERO_HCB } from '../codebook.ts';
/// ```
use crate::codebook::{
    CODEBOOKS,
    INTENSITY_HCB,
    INTENSITY_HCB2,
    NOISE_HCB,
    ZERO_HCB,
};
/// What:
///     `WindowSequence` is the four-way enum of block shapes;
///     here only its
///     `EightShort` variant is compared to choose short field widths and the
///     3-bit section lengths.
/// Why:
///     Eight-short blocks use 3-bit section lengths and 4-bit `max_sfb`,
///     while long blocks use 5-bit and 6-bit fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { WindowSequence } from '../ics.ts';
/// ```
use crate::ics::WindowSequence;
/// What:
///     `SCALEFACTOR_BOOK` is the Huffman codebook of scalefactor deltas
///     (121 symbols decoded to indices 0..=120;
///     subtracting 60 gives the
///     signed delta -60..=60).
/// Why:
///     Regular scalefactors,
///     intensity positions and later noise energies are
///     all stored as 60-centred Huffman deltas,
///     and decoding each delta from
///     the same prefix book keeps the running offsets exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { SCALEFACTOR_BOOK } from '../tables.ts';
/// ```
use crate::tables::SCALEFACTOR_BOOK;
/// What:
///     `Error` is the crate's decoding failure enum (`InvalidData` for
///     malformed fields,
///     `Unsupported` for legal syntax not implemented) and
///     `Result<T>` is its result alias.
/// Why:
///     A damaged frame returns `InvalidData` with a short message naming the
///     field,
///     while a truncated read fails through `?` with the reader's own
///     error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Error, Result } from '../error.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `skip_gain_control` consumes the SSR gain-control fields when the
///     frame signals them.
/// Why:
///     SSR gain control is parsed and discarded,
///     and its position in the
///     channel bitstream sits between TNS and the spectral data for plain
///     profiles,
///     so the parser must advance the reader by its exact length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { skipGainControl } from './channel.ts';
/// ```
use super::channel::skip_gain_control;

/// What:
///     `decode_ics` reads one `individual_channel_stream()` (ISO/IEC
///     14496-3 §4.4.2.7) from its 8-bit `global_gain` through the spectral
///     data and leaves `cd.coeffs` holding the dequantised spectrum.
///     The order of fields is:
///     `global_gain`,
///     optional `ics_info` (unless the channel pair shares a window),
///     `section_data`,
///     `scale_factor_data`,
///     pulse / TNS / gain control,
///     and `spectral_data`.
/// Why:
///     A channel's spectrum cannot be decoded without the three tables above
///     it (which codebook each band uses,
///     its scalefactor and whether pulses
///     edit it),
///     and the AAC syntax puts them in this order before the Huffman
///     tuples.
///     The function also validates every field it reads,
///     so a damaged
///     frame returns an error and leaves the decoder usable for the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeIcs(r: BitReader, sx: Syntax, ics: Ics, cd: ChannelData,
///   commonWindow: boolean, rng: { value: number }): void {
///   const globalGain = r.readI32(8);
///   if (!commonWindow) parseIcsInfo(r, sx, ics);
///   // read sections, scalefactors, pulse/tns/gain, then spectral tuples and dequantise
/// }
/// ```
pub fn decode_ics(
    r: &mut BitReader,
    sx: &Syntax,
    ics: &mut Ics,
    cd: &mut ChannelData,
    common_window: bool,
    rng: &mut u32,
) -> Result<()> {
    // `read_i32(8)?` reads the 8-bit unsigned global gain as a signed i32
    // (0..=255); `?` returns early on truncation. It is the base scalefactor
    // for this channel's regular bands.
    let global_gain = r.read_i32(8)?;
    // A shared window (common_window in a CPE) means the pair already
    // parsed ics_info once, so this channel keeps that layout.
    if !common_window {
        // `?` propagates a malformed side-information block.
        parse_ics_info(r, sx, ics)?;
    }
    // `&ics.info` borrows the layout read-only for all the loops below.
    let info = &ics.info;
    // `as usize` widens the 6- or 4-bit band count for slice indexing.
    let max_sfb = info.max_sfb as usize;
    // EightShort changes field widths and disallows the pulse tool.
    let short = info.window_sequence == WindowSequence::EightShort;

    // section_data: assign one 4-bit codebook number to each run of bands.
    // Short windows use 3-bit section lengths, long windows 5-bit.
    let bits = if short { 3 } else { 5 };
    // The all-ones length value is the escape that continues into the next
    // length field; `1u32 << bits` shifts 1 left by `bits`, minus 1 gives
    // all ones.
    let esc = (1u32 << bits) - 1;
    // Reset every band-type slot from the previous frame; `[0; 128]` is a
    // fixed array of 128 zeros.
    cd.band_type = [0; 128];
    // One section table per window group.
    for g in 0..info.num_window_groups {
        // `k` is the first band not yet assigned in this group.
        let mut k = 0usize;
        // Keep reading sections until every band up to max_sfb is covered.
        while k < max_sfb {
            // `read_u8(4)?` reads the section's codebook number (0..=15).
            let cb = r.read_u8(4)?;
            // 12 is reserved by the syntax and never legal in a codebook field.
            if cb == 12 {
                // Report malformed input instead of treating 12 as a codebook.
                return Err(Error::invalid("aac: invalid band type 12"));
            }
            // `end` is the accumulating band count of this section.
            let mut end = k;
            // A section length may be split over escape words; keep reading
            // until a non-escape value arrives.
            loop {
                // Number of bands in this word (`bits` bits wide).
                let incr = r.read_bits(bits)?;
                // `as usize` widens the field for the add.
                end += incr as usize;
                // A section must not run past the block's last coded band.
                if end > max_sfb {
                    // Malformed section length.
                    return Err(Error::invalid("aac: section overruns max_sfb"));
                }
                // A value below all ones ends the section length.
                if incr != esc {
                    // Break out of the escape-word loop.
                    break;
                }
            }
            // Fill every band the section covers with its codebook number.
            // `k..end` is a half-open band range.
            for b in k..end {
                // The flattened index is group * max_sfb + band.
                cd.band_type[g * max_sfb + b] = cb;
            }
            // The next section starts at this section's end band.
            k = end;
        }
    }

    // scale_factor_data: decode per-band deltas into three running offsets.
    // Regular scalefactors start at global_gain, noise energies at its -90
    // reference and intensity positions at 0.
    let (mut off0, mut off1, mut off2) = (global_gain, global_gain - 90, 0i32);
    // The first noise band uses a raw 9-bit offset instead of a Huffman delta;
    // this flag says the first one has not been seen yet.
    let mut noise_flag = true;
    // Visit every group's bands in bitstream order.
    for g in 0..info.num_window_groups {
        // Every band of the group.
        for sfb in 0..max_sfb {
            // Flattened group-band index.
            let idx = g * max_sfb + sfb;
            // `match` on the band's codebook/marker chooses which running
            // offset its scalefactor field updates.
            match cd.band_type[idx] {
                // Zero bands carry no scalefactor; store 0 so the dequantiser
                // does not use a stale value (though it writes zeros anyway).
                ZERO_HCB => cd.sfo[idx] = 0,
                // Both intensity markers carry an intensity position.
                INTENSITY_HCB | INTENSITY_HCB2 => {
                    // `SCALEFACTOR_BOOK.decode(r)?` reads one Huffman delta
                    // index (0..=120), subtract 60 centres it, and add it to
                    // the running intensity position `off2`.
                    off2 += i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                    // Intensity positions and noise energies share the
                    // regular scalefactor's dynamic range (0..=255 there, so
                    // a gain of 2^(-100/4)..2^(155/4)). FFmpeg clips values
                    // outside it and reports the case as unimplemented; only
                    // a damaged frame reaches it, and a clipped noise band at
                    // 2^(155/4) decodes ~10^4 over full scale. Refuse the
                    // frame instead, like an out-of-range scalefactor.
                    // Example: position 0 means right = left (gain 1);
                    // position 4 means right = left * 2^(-1) = left / 2.
                    if !(-155..=100).contains(&off2) {
                        // Malformed intensity position.
                        return Err(Error::invalid("aac: intensity position out of range"));
                    }
                    // Store the validated position for intensity stereo.
                    cd.sfo[idx] = off2;
                }
                // Noise bands carry a noise energy.
                NOISE_HCB => {
                    // The first noise band in the frame uses a raw 9-bit value
                    // biased by 256; later noise bands use Huffman deltas.
                    if noise_flag {
                        // First noise band: clear the flag and read the 9-bit
                        // field (`read_i32(9)?`) minus its bias 256.
                        noise_flag = false;
                        off1 += r.read_i32(9)? - 256;
                    } else {
                        // Later noise bands: 60-centred Huffman delta.
                        off1 += i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                    }
                    // The noise energy must keep the band's amplitude scale
                    // inside the representable dynamic range; 2^(155/4)
                    // already exceeds full scale by about ten thousand.
                    if !(-100..=155).contains(&off1) {
                        // Malformed noise energy.
                        return Err(Error::invalid("aac: noise energy out of range"));
                    }
                    // Store the validated energy code for dequantisation.
                    cd.sfo[idx] = off1;
                }
                // Every real codebook (1..=11) uses a regular scalefactor.
                _ => {
                    // 60-centred Huffman delta added to the running regular
                    // scalefactor `off0`.
                    off0 += i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                    // Regular scalefactors are stored 0..=255 (the gain table
                    // turns 100 into 1.0 and each step of 4 doubles/halves).
                    if !(0..=255).contains(&off0) {
                        // Malformed scalefactor.
                        return Err(Error::invalid("aac: scalefactor out of range"));
                    }
                    // Store the validated scalefactor for dequantisation.
                    cd.sfo[idx] = off0;
                }
            }
        }
    }

    // pulse / tns / gain control: three optional tools in bitstream order.
    // `None` means no pulse payload was signalled.
    let mut pulse = None;
    // `Tns::default()` gives an absent, empty record so a frame without TNS
    // cannot keep the previous frame's filters.
    cd.tns = Tns::default();
    // ELD omits the pulse bit entirely; other profiles read pulse_data_present.
    if !sx.eld() && r.read_bool()? {
        // The pulse tool edits a long window's integers, so it is illegal in
        // an eight-short block.
        if short {
            // Malformed combination.
            return Err(Error::invalid(
                "aac: pulse tool not allowed in eight short sequence",
            ));
        }
        // `read_bits(2)? as usize + 1` reads number_pulse (0..=3) plus one:
        // one to four pulses.
        let n = r.read_bits(2)? as usize + 1;
        // `read_bits(6)? as usize` reads pulse_start_sfb, the first pulse's
        // band index.
        let start = r.read_bits(6)? as usize;
        // The start band must exist in this block's band table.
        if start >= info.num_swb {
            // Malformed start band.
            return Err(Error::invalid("aac: pulse data corrupt"));
        }
        // `limit` is the coefficient index of the last band boundary; every
        // pulse position must lie below it.
        let limit = ics.swb[info.num_swb] as usize;
        // `Pulse { ... }` constructs the record with zeroed position and
        // amplitude arrays and the read pulse count.
        let mut p = Pulse {
            pos: [0; 4],
            amp: [0; 4],
            n,
        };
        // First pulse position: the start band's boundary plus a 5-bit
        // offset within it (`as usize` widens both).
        p.pos[0] = ics.swb[start] as usize + r.read_bits(5)? as usize;
        // A position at or past the last boundary is corrupt.
        if p.pos[0] >= limit {
            // Malformed pulse position.
            return Err(Error::invalid("aac: pulse data corrupt"));
        }
        // `read_i32(4)?` reads the first 4-bit pulse amplitude.
        p.amp[0] = r.read_i32(4)?;
        // Remaining pulses encode their position as a 5-bit step from the
        // previous pulse, so positions arrive in increasing order.
        for i in 1..n {
            // Step from the previous position; `p.pos[i - 1]` reads it.
            p.pos[i] = r.read_bits(5)? as usize + p.pos[i - 1];
            // Every pulse must still lie below the last band boundary.
            if p.pos[i] >= limit {
                // Malformed pulse position.
                return Err(Error::invalid("aac: pulse data corrupt"));
            }
            // Each pulse's 4-bit amplitude.
            p.amp[i] = r.read_i32(4)?;
        }
        // `Some(p)` constructs the present variant of `Option<Pulse>`, so the
        // dequantiser knows to apply the pulses.
        pulse = Some(p);
    }
    // `read_bool()?` reads tns_data_present.
    let tns_present = r.read_bool()?;
    // In plain (non-ER) profiles TNS data sits before the gain-control bit.
    if tns_present && !sx.er() {
        // Parse and store the TNS filters for this frame.
        cd.tns = parse_tns(r, sx, info)?;
    }
    // ELD omits the gain-control bit; other profiles read it and skip the
    // SSR gain-control payload when set.
    if !sx.eld() && r.read_bool()? {
        // Consume the exact gain-control fields so the reader reaches the
        // spectral data.
        skip_gain_control(r, info.window_sequence)?;
    }
    // In ER profiles TNS data sits after the gain-control bit.
    if tns_present && sx.er() {
        // Parse the TNS filters at the ER position.
        cd.tns = parse_tns(r, sx, info)?;
    }

    // spectral_data: decode the Huffman-coded tuples for every coded band.
    // The integer scratch is moved out for the call so the spectral loop can
    // write both `cd.coeffs` and the scratch without holding two borrows of
    // `cd`; a failed frame leaves it empty and the next frame reallocates it.
    let swb = ics.swb;
    // `std::mem::take(&mut cd.quant)` replaces `cd.quant` with an empty Vec
    // and returns the old buffer, which `quant` owns for this frame.
    let mut quant = std::mem::take(&mut cd.quant);
    // `resize(1024, 0)` ensures the scratch has one slot per spectral line,
    // keeping any existing values (the dequantiser reads only written bands).
    quant.resize(1024, 0);
    // Without pulses a band is dequantised as it is decoded, straight into
    // the coefficients: the same `dequant_with(q) * gain` on the same
    // integers, minus a pass over the integer scratch. `fused[idx]` marks the
    // bands done that way so `dequantise_bands` skips them.
    let fuse = pulse.is_none();
    // One flag per group-band slot; `[false; 128]` is a fixed inline array.
    let mut fused = [false; 128];
    // `pow43_table()` lends the cached `|q|^(4/3)` table used by the slow
    // fallback; `SmallPow43::get()` gives the small-magnitude shortcut table.
    let pow43 = crate::dsp::pow43_table();
    let small = super::spectral::SmallPow43::get();
    // `wbase` counts windows already decoded so group g's first window is
    // `wbase`; each window occupies 128 entries of the 1024 spectrum.
    let mut wbase = 0usize;
    // Visit every group and band to decode the coded ones.
    for g in 0..info.num_window_groups {
        // `as usize` widens the per-group window count.
        let glen = info.window_group_length[g] as usize;
        // Every band of the group shares one codebook.
        for sfb in 0..max_sfb {
            // Codebook or marker of this group-band.
            let cb = cd.band_type[g * max_sfb + sfb];
            // Zero, noise and intensity bands have no Huffman codewords here;
            // dequantise_bands fills them later.
            if cb == ZERO_HCB || cb == NOISE_HCB || cb >= INTENSITY_HCB2 {
                // Skip to the next band without reading bits.
                continue;
            }
            // `(s, e)` are the band's start and end coefficient indices.
            let (s, e) = (swb[sfb] as usize, swb[sfb + 1] as usize);
            // `CODEBOOKS.get(cb as usize)` looks up the tuple metadata; the
            // `match` yields its borrow or returns malformed-input error.
            let meta = match CODEBOOKS.get(cb as usize) {
                // `Some(book)` extracts the metadata for a valid codebook.
                Some(book) => book,
                // `None` means a codebook number with no table entry.
                None => return Err(Error::invalid("aac: bad spectral codebook")),
            };
            // `fast_book(cb)` lends the flat lookup table for this codebook;
            // it is built once per book and shared.
            let fb = super::spectral::fast_book(cb);
            // Tuple size: 4 for books 1..=4, 2 for books 5..=11.
            let dim = meta.dim as usize;
            // Whole tuples only (band widths are multiples of 4 in every table).
            let n = (e - s) / dim * dim;
            // Fused path: no pulses means the integers need no editing, so
            // decode tuples and write dequantised floats directly into the
            // spectrum. It applies only when the band is whole tuples.
            if fuse && n == e - s {
                // Flattened group-band index.
                let idx = g * max_sfb + sfb;
                // Mark the band so `dequantise_bands` skips it.
                fused[idx] = true;
                // `sf_gain` turns the band's scalefactor into its amplitude
                // multiplier (for example 104 -> 2.0).
                let gain = crate::dsp::sf_gain(cd.sfo[idx]);
                // Each window in the group repeats the same band.
                for w in 0..glen {
                    // Base offset of window w.
                    let base = (wbase + w) * 128;
                    // `&mut` lends the float output slice for writing.
                    let out = &mut cd.coeffs[base + s..base + e];
                    // Dispatch to the compile-time tuple width because the
                    // inner loop is unrolled differently for 2 and 4.
                    if dim == 4 {
                        // Decode 4-tuples and write dequantised floats.
                        super::spectral::decode_run_dequant::<4>(
                            cb, fb, r, out, gain, small, pow43,
                        )?;
                    } else {
                        // Decode 2-tuples and write dequantised floats.
                        super::spectral::decode_run_dequant::<2>(
                            cb, fb, r, out, gain, small, pow43,
                        )?;
                    }
                }
                // The band is finished.
                continue;
            }
            // Separate path (pulse present or a partial tuple width): decode
            // integers into the scratch, leaving the 4/3 curve to
            // `dequantise_bands` after pulse edits.
            for w in 0..glen {
                // Base offset of window w.
                let base = (wbase + w) * 128;
                // `&mut` lends the integer scratch slice for writing.
                let out = &mut quant[base + s..base + s + n];
                // Dispatch to 4- or 2-tuple decoding.
                if dim == 4 {
                    // Decode 4-tuples into integers.
                    super::spectral::decode_run::<4>(cb, fb, r, out)?;
                } else {
                    // Decode 2-tuples into integers.
                    super::spectral::decode_run::<2>(cb, fb, r, out)?;
                }
            }
        }
        // Advance past this group's windows for the next group.
        wbase += glen;
    }

    // Finish the spectrum: apply pulses (when present), zero uncoded bands,
    // fill noise bands and dequantise every regular band not already fused.
    // `&mut quant` coerces the Vec to the mutable slice the callee takes;
    // `pulse.as_ref()` borrows the optional pulse record as `Option<&Pulse>`
    // without moving it, `rng` keeps the shared noise generator state.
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
    // Put the scratch buffer back into the channel so the next frame reuses
    // its allocation instead of growing a new Vec.
    cd.quant = quant;
    // `Ok(())` reports that the whole channel stream was decoded.
    return Ok(());
}
