//! FLAC frame-size profiling without decoding:
//!  the lossless "encoding bones" channel.
//!
//! Lossless bits track residual entropy,
//!  which tracks signal level,
//!  so a FLAC file's per-time compressed byte-rate points at its loud passages (the crest's slot ranks at
//! the 8th byte-rank percentile at the median on the corpus).
//!  Perceptual codecs were measured useless for this (bits follow busyness,
//!  not height),
//!  so this module is FLAC-only.
//!  The walk reads only container framing:
//!  every frame start is confirmed by header field validation against STREAMINFO plus the header CRC-8 plus the coded
//! frame/sample number matching the previous frame's expectation,
//!  so false syncs inside compressed payloads are rejected.
//!  Frames last ~0.095 s,
//!  nearly one whole 0.1 s slot,
//! so frame bytes are spread overlap-proportionally across the slots they cover;
//! start-time binning aliases into a 2x sawtooth and halves the correlation.

/// Slot length in seconds;
///  matches the shipped probe window so hot slots map to probe bins,
///  and names the grid every FLAC profile side file states.
pub const BONES_SLOT_SECS: f64 = 0.1;

/// The frame reader:
///  the metadata blocks,
///  the frame headers,
///  and the walk that confirms every start.
mod reading_the_frames;

/// What:
///  the frame reader's items this module builds its profile from.
/// Why:
///  the profile needs the stream's layout and its confirmed frames,
///  and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo, WalkedFrame, parseMetadata, walkFrames } from './reading-the-frames.ts';
/// ```
use reading_the_frames::{
    parse_metadata,
    walk_frames,
};

/// What:
///  re-exports what a stream that is not walkable FLAC answers with.
/// Why:
///  `crate::bones::BonesError` is the name this crate's public API uses,
///  and the error itself is built where the reading fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BonesError } from './reading-the-frames.ts';
/// ```
pub use reading_the_frames::BonesError;
/// Build the per-slot byte profile from a FLAC file's raw bytes,
///  without decoding.
///
/// What:
///  parses metadata,
///  walks every frame,
///  and spreads each frame's bytes across the 0.1 s slots it overlaps,
///  proportionally to time overlap.
///  Why:
///  the profile's hot slots seed the probe;
///  spreading avoids the start-bin sawtooth artifact.
pub fn flac_bones_profile(buf: &[u8]) -> Result<Vec<f64>, BonesError> {
    let (info, first_frame_offset) = parse_metadata(buf)?;
    let (frames, duration_secs) = walk_frames(buf, first_frame_offset, &info)?;
    let slot_count = ((duration_secs / BONES_SLOT_SECS).ceil() as usize).max(1);
    let mut slots = vec![0.0f64; slot_count];
    let rate = f64::from(info.sample_rate);
    for frame in &frames {
        let start_secs = frame.start_sample as f64 / rate;
        let end_secs = (frame.start_sample + u64::from(frame.block_size)) as f64 / rate;
        if end_secs <= start_secs {
            continue;
        }
        // Spread this frame's bytes across every slot it overlaps.
        let first_slot = (start_secs / BONES_SLOT_SECS + 1e-9).floor() as usize;
        let last_slot = (((end_secs / BONES_SLOT_SECS - 1e-9).ceil() as usize).max(first_slot + 1)
            - 1)
        .min(slot_count - 1);
        for (step, weight) in slots[first_slot..=last_slot].iter_mut().enumerate() {
            let slot = first_slot + step;
            let lo = start_secs.max(slot as f64 * BONES_SLOT_SECS);
            let hi = end_secs.min((slot + 1) as f64 * BONES_SLOT_SECS);
            if hi <= lo {
                continue;
            }
            *weight += frame.byte_count as f64 * (hi - lo) / (end_secs - start_secs);
        }
    }
    return Ok(slots);
}

/// Orders two pairs of a weight and an index by weight,
/// heaviest first.
fn heavier_first(
    left: &(f64, usize),
    right: &(f64, usize),
) -> std::cmp::Ordering {
    return f64::total_cmp(&right.0, &left.0);
}

/// The indices of the `top` hottest byte slots,
///  the probe's bones seeds.
///
/// What:
///  sorts slot indices by byte weight descending and keeps the first `top`.
///  Why:
/// the resolver decodes these slots (each with its neighbors) before the even pass.
pub fn bones_hot_bins(
    profile: &[f64],
    top: usize,
) -> Vec<usize> {
    // Sort indices by descending byte weight, then truncate.
    let mut weighted: Vec<(f64, usize)> = Vec::with_capacity(profile.len());
    for (index, &weight) in profile.iter().enumerate() {
        weighted.push((weight, index));
    }
    weighted.sort_by(heavier_first);
    let mut order: Vec<usize> = Vec::with_capacity(weighted.len().min(top));
    for &(_, index) in weighted.iter().take(top) {
        order.push(index);
    }
    return order;
}

/// What:
///      `#[cfg(test)] #[path = "bones_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///       Keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "bones_tests.rs"]
mod tests;
