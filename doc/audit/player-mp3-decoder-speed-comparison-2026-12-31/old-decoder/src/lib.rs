//! Derived from rusty_mp3 1.9.0 by Mata Network,
//! Apache-2.0.
//! Modified for Monochromatic.
//! Retain the MPEG audio frame decoders only.
//! The parent crate owns stream probing,
//! tags,
//! gapless playback and seeking.

pub mod bitio;
pub mod decode;
// Copied maths functions, kept as close to the original as possible so that the
// two can be compared: its own style, digits and conversions stay.
#[allow(clippy::all, clippy::pedantic, clippy::nursery)]
mod dmath;
pub mod error;
pub mod frame;
pub mod header;
pub mod layer12;
mod lanes;
mod powers;
pub mod tables;
pub use decode::Mp3Decode;
pub use error::{Error, Result};

/// The largest sample magnitude a decoded frame may hold:
/// 8x (+18 dB over) full
/// scale,
/// the same bound the encoder puts on its input
/// (`MAX_INPUT_AMPLITUDE`).
/// A frame with a sample beyond it (or a non-finite
/// one) is refused and DROPPED like a frame with invalid side information,
/// and
/// the filterbank memory is cleared.
///
/// This is the backstop behind the validity checks,
/// for damage that is still
/// valid syntax:
/// bytes that only look like frames can ask for every Layer I/II
/// subband at its ceiling (about 64x full scale after synthesis) or for Layer
/// III's largest gain on its largest Huffman values (beyond 1e9).
/// It is NOT a
/// clamp:
/// real audio is not touched.
/// Decoded PCM is deliberately not limited to
/// `[-1, 1]` -- like FFmpeg's float decoder,
/// and unlike minimp3's and FFmpeg's
/// 16-bit outputs,
/// which saturate there -- because lossy coding overshoots full
/// scale routinely (a full-scale Layer II stream peaks near 1.07) and those
/// samples are the stream's.
pub const MAX_OUTPUT_AMPLITUDE: f32 = 8.0;

/// Whether `a` and `b` hold the same bits.
/// Different ones mostly show at once.
pub(crate) fn alike(a: &[f32], b: &[f32]) -> bool {
    let (mut a, mut b) = (a.chunks_exact(16), b.chunks_exact(16));
    let same = |a: &[f32], b: &[f32]| {
        let pairs = a.iter().zip(b);
        pairs.fold(0, |d, (a, b)| d | (a.to_bits() ^ b.to_bits())) == 0
    };
    a.len() == b.len()
        && a.by_ref().zip(b.by_ref()).all(|(a, b)| same(a, b))
        && a.remainder().len() == b.remainder().len()
        && same(a.remainder(), b.remainder())
}

/// Whether every sample of a decoded frame is finite and within
/// [`MAX_OUTPUT_AMPLITUDE`].
/// Branch-free over the frame so it vectorizes;
/// a NaN
/// fails the comparison,
/// so it is refused too.
#[inline]
pub(crate) fn within_output_bound(pcm: &[f32]) -> bool {
    #[cfg(target_arch = "x86_64")]
    if decode::isa::use_simd() {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        return unsafe { within_output_bound_avx(pcm) };
    }
    all_within_output_bound(pcm)
}

/// [`all_within_output_bound`] compiled for AVX:
/// eight samples a step,
/// not four.
///
/// # Safety
/// AVX must be available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn within_output_bound_avx(pcm: &[f32]) -> bool {
    all_within_output_bound(pcm)
}

#[inline]
fn all_within_output_bound(pcm: &[f32]) -> bool {
    let mut ok = true;
    for s in pcm {
        ok &= s.abs() <= MAX_OUTPUT_AMPLITUDE;
    }
    ok
}

/// Exposes decoder pieces the speed audit times alone (added only to the audit build copies).
pub mod bench_parts;
