//! Exposes the decoder pieces the speed audit times alone.
//! This file is added only to the two temporary copies of the package the audit builds;
//! it changes no decoder code,
//! only who may call it.

use crate::decode::huffman::{
    decode_dequant_long,
    decode_dequant_short,
};
use crate::decode::requantize::{
    apply,
    apply_coded,
    short_runs,
};
use crate::decode::scalefactors::ScaleFactors;
use crate::decode::stereo::process as stereo_process;
use crate::decode::synthesis::{
    as_uninit,
    head_after,
    layer1_blocks,
    polyphase_into,
    polyphase_stereo_into,
};
use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
};
use crate::header::FrameHeader;

/// Times the long-block Huffman and dequantize stage.
pub fn part_huffman_long(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> usize {
    return decode_dequant_long(main, bit_pos, part2_3_end, header, gi, sf, out);
}

/// Times the short-block Huffman and dequantize stage.
pub fn part_huffman_short(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> (usize, usize) {
    return decode_dequant_short(main, bit_pos, part2_3_end, header, gi, sf, out);
}

/// Times the run builder of the short-block requantizer.
pub fn part_short_runs(
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
) -> usize {
    let (_runs, count) = short_runs(header, gi, sf);
    return count;
}

/// Times whole-granule requantization.
pub fn part_requantize_apply(
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    coeffs: &[i32; GRANULE_LINES],
    nz: usize,
    out: &mut [f32; GRANULE_LINES],
) {
    apply(header, gi, sf, coeffs, nz, out);
}

/// Times the same requantization with the caller-owned output watermark.
pub fn part_requantize_apply_coded(
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    coeffs: &[i32; GRANULE_LINES],
    nz: usize,
    out: &mut [f32; GRANULE_LINES],
) -> usize {
    return apply_coded(header, gi, sf, coeffs, nz, out);
}

/// Times joint-stereo undo (M/S and intensity).
pub fn part_stereo(
    header: &FrameHeader,
    gi: &[GranuleSideInfo; 2],
    sf_right: &ScaleFactors,
    spectrum: &mut GranuleSpectrum,
) {
    stereo_process(header, gi, sf_right, spectrum);
}

/// Times one Layer I frame's synthesis for one channel.
pub fn part_layer1(
    blocks: &[[f32; 32]; 12],
    fifo: &mut [f32; 1024],
    head: &mut usize,
    pcm: &mut [f32],
    stride: usize,
) {
    layer1_blocks(blocks, fifo, head, pcm, stride);
}

/// Times one granule's mono polyphase synthesis on the fast path.
pub fn part_polyphase_mono(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    pcm: &mut [f32; GRANULE_LINES],
) {
    polyphase_into::<true>(time, fifo, head, as_uninit(pcm));
}

/// Times one granule's stereo polyphase synthesis on the fast path.
pub fn part_polyphase_stereo(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    head: usize,
    pcm: &mut [f32; 2 * GRANULE_LINES],
) {
    polyphase_stereo_into::<true>(time, fifo, head, as_uninit(pcm));
}

/// The next ring head,
/// as the decoder advances it.
pub fn part_head_after(head: usize) -> usize {
    return head_after(head);
}
