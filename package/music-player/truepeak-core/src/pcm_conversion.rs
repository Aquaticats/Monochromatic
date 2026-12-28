//! Shared conversion from decoded Opus samples to the interleaved `f32` stream the meter reads.
//!
//! Both apps call this one function after libopus decodes a packet,
//! so the encoder pre-skip drop,
//! the packet's start and end trims,
//! and the slice arithmetic live in the hashed measuring code
//! instead of being duplicated in each app's decoder loop.

/// What:
///      `pub fn opus_audible_samples<'a>(scratch: &'a [f32], frames: usize, channels: usize,
///           pre_skip: &mut usize, trim_start: usize, trim_end: usize) -> (&'a [f32], usize)`.
///  Slices one decoded Opus packet from the interleaved scratch buffer after dropping
///  the remaining encoder pre-skip frames,
///  the packet's start trim,
///  and its end trim,
///  and reduces `pre_skip` by the dropped count.
///  The second answer is how many frames were dropped from the front of the decoded packet,
///  so the caller puts the first kept frame at the right timestamp.
///  `&'a [f32]` borrows the scratch buffer read-only (sibling `Vec<f32>` would copy);
///  `&mut usize` lets this one step update the caller's remaining pre-skip.
/// Why:
///       Changing trim handling changes the first and last PCM samples and can change the measured true peak;
///       keeping it in shared,
///      source-hashed code makes both apps measure identically and makes edits update the identity automatically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opusAudibleSamples(scratch: Float32Array, frames: number, channels: number, preSkip: { value: number }, trimStart: number, trimEnd: number): [Float32Array, number] {
///   const preSkipFrames = Math.min(preSkip.value, frames);
///   preSkip.value -= preSkipFrames;
///   const startTrimFrames = Math.min(trimStart, frames - preSkipFrames);
///   const endTrimFrames = Math.min(trimEnd, frames - preSkipFrames - startTrimFrames);
///   const skipped = preSkipFrames + startTrimFrames;
///   const kept = frames - skipped - endTrimFrames;
///   const start = skipped * channels;
///   return [scratch.subarray(start, start + kept * channels), skipped];
/// }
/// ```
pub fn opus_audible_samples<'stream>(
    scratch: &'stream [f32],
    frames: usize,
    channels: usize,
    pre_skip: &mut usize,
    trim_start: usize,
    trim_end: usize,
) -> (&'stream [f32], usize) {
    // Never drop more priming frames than this packet actually contains.
    let pre_skip_frames = (*pre_skip).min(frames);
    // Track how much priming remains for later packets.
    *pre_skip -= pre_skip_frames;
    // The packet's own start trim applies after the stream's priming frames are gone.
    let after_pre_skip = frames - pre_skip_frames;
    let start_trim_frames = trim_start.min(after_pre_skip);
    // The end trim takes what remains from the back and never borrows from the front.
    let after_start = after_pre_skip - start_trim_frames;
    let end_trim_frames = trim_end.min(after_start);
    // Convert the kept frame counts into interleaved slice bounds.
    let skipped = pre_skip_frames + start_trim_frames;
    let kept = after_start - end_trim_frames;
    let start = skipped * channels;
    let end = start + kept * channels;
    // Hand back only the audible interleaved range and the frames skipped at the front.
    return (&scratch[start..end], skipped);
}

/// What:
///      `#[cfg(test)]` test sidecar for the shared Opus slice step.
/// Why:
///      Keep production code free of test-only stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pcm-conversion.unit.test.ts
/// ```
#[cfg(test)]
#[path = "pcm_conversion_tests.rs"]
mod tests;
