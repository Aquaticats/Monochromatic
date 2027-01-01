//! Shared conversion from decoded Opus samples to the interleaved `f32` stream the meter reads.
//!
//! Both apps call this one function after the shared Opus decoder decodes a packet,
//! so the encoder pre-skip drop,
//! the packet's start and end trims,
//! and the slice arithmetic live in the hashed measuring code instead of being duplicated in each app's decoder loop.

/// What:
///      `pub fn opus_audible_samples<'a>(scratch: &'a [f32], frames: usize, channels: usize,
///           pre_skip: &mut usize, trim_start: usize, trim_end: usize) -> (&'a [f32], usize)`.
///  Slices one decoded Opus packet from the interleaved scratch buffer after dropping
///  the larger of the remaining encoder pre-skip frames and the packet's start trim,
///  then its end trim,
///  and reduces `pre_skip` by the frames cut from the front.
///  The second answer is how many frames were dropped from the front of the decoded packet,
///  so the caller puts the first kept frame at the right timestamp.
///  `&'a [f32]` borrows the scratch buffer read-only (sibling `Vec<f32>` would copy);
///  `&mut usize` lets this one step update the caller's remaining pre-skip.
/// Why:
///       Changing trim handling changes the first and last PCM samples and can change the measured true peak;
///       keeping it in shared,
///      source-hashed code makes both apps measure identically and makes edits update the identity automatically.
///     The pre-skip and a packet's start trim can describe the same frames (an MP4 edit list sets both),
///     so the larger of what is left of the pre-skip and the start trim is cut once,
///     and the pre-skip goes down by the frames actually cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opusAudibleSamples(scratch: Float32Array, frames: number, channels: number, preSkip: { value: number }, trimStart: number, trimEnd: number): [Float32Array, number] {
///   const startFrames = Math.min(frames, Math.max(preSkip.value, trimStart));
///   preSkip.value = Math.max(0, preSkip.value - startFrames);
///   const afterStart = frames - startFrames;
///   const endTrimFrames = Math.min(trimEnd, afterStart);
///   const kept = afterStart - endTrimFrames;
///   const start = startFrames * channels;
///   return [scratch.subarray(start, start + kept * channels), startFrames];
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
    // The pre-skip and the packet's start trim can cover the same frames, so cut the larger once.
    let start_frames = frames.min((*pre_skip).max(trim_start));
    // Count the pre-skip down by the frames actually cut.
    *pre_skip = pre_skip.saturating_sub(start_frames);
    // The end trim takes what remains from the back and never borrows from the front.
    let after_start = frames - start_frames;
    let end_trim_frames = trim_end.min(after_start);
    // Convert the kept frame counts into interleaved slice bounds.
    let kept = after_start - end_trim_frames;
    let start = start_frames * channels;
    let end = start + kept * channels;
    // Hand back only the audible interleaved range and the frames skipped at the front.
    return (&scratch[start..end], start_frames);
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
