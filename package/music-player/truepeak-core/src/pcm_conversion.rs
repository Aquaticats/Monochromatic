//! Shared conversion from decoded Opus samples to the interleaved `f32` stream the meter reads.
//!
//! Both apps call this one function after libopus decodes a packet,
//! so the encoder pre-skip drop and slice arithmetic live in the hashed measuring code
//! instead of being duplicated in each app's decoder loop.

/// What:
///      `pub fn opus_audible_samples<'a>(scratch: &'a [f32], frames: usize, channels: usize,
///           pre_skip: &mut usize) -> &'a [f32]`.
///  Slices one decoded Opus packet from the interleaved scratch buffer after dropping
///  the remaining encoder pre-skip frames,
///  and reduces `pre_skip` by the dropped count.
///  `&'a [f32]` borrows the scratch buffer read-only (sibling `Vec<f32>` would copy);
///  `&mut usize` lets this one step update the caller's remaining pre-skip.
/// Why:
///       Changing pre-skip handling changes the very start of the PCM stream and can change the measured true peak;
///       keeping it in shared,
///      source-hashed code makes both apps measure identically and makes edits update the identity automatically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opusAudibleSamples(scratch: Float32Array, frames: number, channels: number, preSkip: { value: number }): Float32Array {
///   const total = frames * channels;
///   const dropFrames = Math.min(preSkip.value, frames);
///   preSkip.value -= dropFrames;
///   const start = dropFrames * channels;
///   return scratch.subarray(start, total);
/// }
/// ```
pub fn opus_audible_samples<'stream>(
    scratch: &'stream [f32],
    frames: usize,
    channels: usize,
    pre_skip: &mut usize,
) -> &'stream [f32] {
    // Total interleaved samples this packet wrote into the scratch buffer.
    let total = frames * channels;
    // Never drop more priming frames than this packet actually contains.
    let drop_frames = (*pre_skip).min(frames);
    // Track how much priming remains for later packets.
    *pre_skip -= drop_frames;
    // Convert the per-channel drop count into an interleaved offset.
    let start = drop_frames * channels;
    // Hand back only the audible interleaved range.
    return &scratch[start..total];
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
