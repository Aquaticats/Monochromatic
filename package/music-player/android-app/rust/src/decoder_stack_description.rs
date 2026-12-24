//! The stable text description of Android's decode stack.

/// A stable text description of the Android decode stack that produces the PCM the meter reads.
/// What:
/// `DECODER_STACK_DESCRIPTION` names the decoders and sample format shared by the private cache
/// and the music-folder facts.
/// Why:
/// both caches must agree on the decoder identity below its platform word,
/// and host builds without the service module still need that text for the music-folder bridge.
pub(crate) const DECODER_STACK_DESCRIPTION: &str =
    "android:symphonia-0.6+opus-rev-5598766+f32le";
