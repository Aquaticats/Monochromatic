use crate::{
    Error,
    Result,
};

use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
    SUBBAND_LINES,
    SideInfo,
};
use crate::header::FrameHeader;

use super::{
    huffman,
    reservoir,
    scalefactors,
    sideinfo,
    stereo,
};
/// The line above which a granule leaves its spectrum all +0.0,
/// given that the
/// stages up to requantization wrote only lines below `coded`.
///
/// Two later stages write the spectrum in place.
/// Joint stereo maps a line of one
/// channel to the same line of both,
/// and zero to zero,
/// so `coded` is the larger of
/// the two channels'.
/// Alias reduction combines the eight lines either side of a
/// subband edge,
/// so it can carry a value past `coded` only across the edge at or
/// above it,
/// by eight lines.
/// Both turn +0.0 inputs into +0.0:
/// alias reduction
/// forms `0 * cs - 0 * ca` and `0 * cs + 0 * ca` with `ca < 0 < cs`,
/// which are
/// `0 - (-0)` and `0 + (-0)`,
/// and the stereo stages add,
/// subtract or scale by a
/// positive factor.
/// `spectrum_is_zero_above_the_watermark` checks the claim.
pub(super) fn touched_lines(coded: usize) -> usize {
    if coded == 0 {
        return 0;
    }
    return (coded.div_ceil(SUBBAND_LINES) * SUBBAND_LINES + 8).min(GRANULE_LINES);
}
/// The entropy stage over one frame,
/// handing each finished granule to
/// `granule` by reference (its side info and its spectrum,
/// ready for the
/// transform stage).
/// A free function over the reservoir alone,
/// so a caller can
/// lend it the reservoir while holding the transform state for `granule`.
/// `Ok(true)`:
/// every granule was silence standing in for missing main data.
pub(super) fn entropy<S>(
    reservoir: &mut reservoir::Reservoir,
    (spectrum, dirty): (&mut GranuleSpectrum, &mut [usize; 2]),
    header: &FrameHeader,
    side_info_bytes: &[u8],
    frame_main_data: &[u8],
    state: &mut S,
    granule: fn(&mut S, &[GranuleSideInfo; 2], &mut GranuleSpectrum),
) -> Result<bool> {
    let channels = header.channel_mode.channels();
    let granules = header.version.granules();

    // 1. Side information → the per-granule decode recipe. A frame whose side
    //    information is invalid is refused whole (as minimp3 and FFmpeg refuse
    //    it): the granule lengths must also fit the main data the frame can
    //    reach -- its own plus the `main_data_begin` bytes before it
    //    (minimp3's `part_23_sum` check). The frame's main data still joins the
    //    reservoir, so the frames after it find their back-pointers where the
    //    stream put them.
    let si: SideInfo = match sideinfo::parse(header, side_info_bytes) {
        Ok(si) => si,
        Err(e) => {
            reservoir.carry(frame_main_data);
            return Err(e);
        }
    };
    let part2_3_bits: usize = si.granules[..granules]
        .iter()
        .flat_map(|g| return &g[..channels])
        .map(|g| return usize::from(g.part2_3_length))
        .sum();
    if part2_3_bits > (frame_main_data.len() + usize::from(si.main_data_begin)) * 8 {
        reservoir.carry(frame_main_data);
        return Err(Error::invalid(
            "mp3 side-info: part2_3_length beyond the frame's main data",
        ));
    }

    // 2. Reassemble main data across the reservoir boundary. `missing_bits`:
    //    how much of this frame's main data lies BEFORE what the reservoir
    //    holds -- the stream was cut ahead of this frame, or frames before it
    //    were lost. Zero in an intact stream.
    let mut missing_bits =
        usize::from(si.main_data_begin).saturating_sub(reservoir.available()) * 8;
    let mut concealed = 0usize;
    let main = reservoir.assemble(si.main_data_begin, frame_main_data);

    let mut bit_pos = 0usize;
    // Granule 0's scalefactors are retained per channel for granule 1 `scfsi`
    // reuse.
    let mut scalefac: [[scalefactors::ScaleFactors; 2]; 2] = Default::default();
    for gr in 0..granules {
        // `spectrum` is reused across granules and frames, not rebuilt zeroed
        // per granule: each coded channel's writer defines its lines below
        // `dirty[ch]` (a long block writes its coded lines and clears the rest; a
        // short block, whose reorder skips about, clears first), and the lines
        // above are +0.0 already. `nonzero[ch]`
        // is set alongside. Channel 1 of a mono stream is neither read nor
        // written, so it keeps its mark. Only a concealed granule must start
        // from zero.
        if missing_bits > 0 {
            *spectrum = GranuleSpectrum::default();
            *dirty = [0; 2];
            // This granule starts in main data that is not there. Reading it
            // from wherever the buffer happens to start decodes garbage (loud:
            // it is Huffman data read out of phase), so it is SILENT instead,
            // exactly as FFmpeg does it (`mp_decode_layer3`): a zero spectrum
            // through the transform, and the next granule starts where this
            // one's `part2_3_length`s say it ends.
            let len: usize = si.granules[gr][..channels]
                .iter()
                .map(|g| return usize::from(g.part2_3_length))
                .sum();
            if len >= missing_bits {
                bit_pos = len - missing_bits;
                missing_bits = 0;
            } else {
                missing_bits -= len;
            }
            granule(state, &si.granules[gr], spectrum);
            concealed += 1;
            continue;
        }
        let mut coded = [0usize; 2];
        for ch in 0..channels {
            let gi = &si.granules[gr][ch];
            // part2 (scalefactors) + part3 (Huffman) share one bit budget.
            let part2_3_start = bit_pos;
            let prev = (gr == 1).then(|| return &scalefac[0][ch]);
            let sf = scalefactors::decode(main, &mut bit_pos, header, &si, gr, ch, prev);
            let part2_3_end = part2_3_start + gi.part2_3_length as usize;
            let short = gi.window_switching && gi.block_type == crate::frame::BlockType::Short;
            let nz = if short {
                // Huffman, requantize and reorder fused too.
                let lines = &mut spectrum.lines[ch];
                lines[..dirty[ch]].fill(0.0);
                let (nz, top) = huffman::decode_dequant_short(
                    main,
                    &mut bit_pos,
                    part2_3_end,
                    header,
                    gi,
                    &sf,
                    lines,
                );
                coded[ch] = top;
                nz
            } else {
                // D16: Huffman and requantize fused.
                coded[ch] = huffman::decode_dequant_coded(
                    main,
                    &mut bit_pos,
                    part2_3_end,
                    header,
                    gi,
                    &sf,
                    &mut spectrum.lines[ch],
                );
                if let Some(stale) = spectrum.lines[ch].get_mut(coded[ch]..dirty[ch]) {
                    stale.fill(0.0);
                }
                coded[ch]
            };
            spectrum.nonzero[ch] = nz;
            scalefac[gr][ch] = sf;
        }
        // Joint stereo can spread either channel's lines to the other.
        dirty[..channels].fill(touched_lines(coded[0].max(coded[1])));

        // 7. Joint-stereo (MS / intensity) across the two channels.
        stereo::process(header, &si.granules[gr], &scalefac[gr][1], spectrum);

        granule(state, &si.granules[gr], spectrum);
    }
    return Ok(concealed == granules);
}
