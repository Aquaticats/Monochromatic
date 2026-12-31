// Monochromatic: Layer I decodes allocated bands and uses four-way synthesis.
// Monochromatic: Layer II uses the same optimized AArch64 synthesis as Layer III.
//! MPEG-1/2 Audio **Layer I and Layer II** decoding (MP1 / MP2),
//! including the
//! MPEG-2 low sampling rates (16 / 22.05 / 24 kHz).
//!
//! Both layers code 32 polyphase subbands directly -- no Huffman,
//! no IMDCT,
//! no
//! bit reservoir -- so a frame decodes on its own:
//!
//! ```text
//!  header ─▶ [CRC] ─▶ bit allocation ─▶ [scfsi] ─▶ scalefactors ─▶
//!  samples (Layer II: grouped 3/5/9 levels) ─▶ requantize ─▶
//!  polyphase synthesis (the Layer III filterbank) ─▶ PCM
//! ```
//!
//! Layer I carries 12 samples per subband (384 per channel per frame),
//! Layer II
//! three parts of 12 (1152),
//! with its allocation table chosen by bitrate per
//! channel and sample rate (ISO/IEC 11172-3 Tables 3-B.2a-d) or,
//! at the MPEG-2
//! rates,
//! the single LSF table (ISO/IEC 13818-3 Table B.1).
//!
//! **Arithmetic.**
//! Requantization follows FFmpeg's `mpegaudiodec_float`:
//! the
//! subband samples are computed as Q23 fixed-point integers (`l1_unscale`,
//! `l2_unscale_group`,
//! with the float build's multiplier tables),
//! then scaled by
//! exactly 2^-23 into the same synthesis filterbank Layer III uses.
//! Joint-stereo
//! (intensity) bounds,
//! dual channel,
//! CRC-protected frames (the CRC word is
//! skipped,
//! not checked) and free-format frames are supported.
//!
//! The entry points are [`Layer12Header::parse`] and [`Layer12Decode`];
//! Monochromatic's elementary stream reader finds and verifies the header.

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

mod frame_decoder;
mod frame_header;
mod layer1_frame_reader;
mod layer2_allocation_tables;
mod layer2_frame_reader;
mod requantization_tables;
mod sample_buffers;
mod subband_sample_requantization;

pub use frame_decoder::Layer12Decode;
pub use frame_header::{
    Layer,
    Layer12Header,
    Layer12Mode,
    MAX_FREE_FORMAT_FRAME,
};
