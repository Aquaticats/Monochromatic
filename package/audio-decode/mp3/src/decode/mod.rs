// Monochromatic: use the factored DCT on AArch64 for decoded frames.
//! MP3 decode pipeline.
//!
//! One frame flows through these bricks in order:
//!
//! ```text
//!  header ─▶ side info ─▶ bit reservoir ─▶ Huffman ─▶ scalefactors ─▶
//!  requantize ─▶ stereo (MS/intensity) ─▶ alias reduction ─▶
//!  hybrid IMDCT (+overlap) ─▶ polyphase synthesis ─▶ PCM
//! ```
//!
//! State that persists across frames lives on [`Mp3Decode`]:
//! the bit reservoir,
//! the per-channel IMDCT overlap,
//! and the synthesis filterbank FIFO.


pub mod antialias;
pub mod codebooks;
pub mod huffman;
pub mod imdct;
pub mod isa;
pub mod requantize;
pub mod reservoir;
pub mod scalefactors;
pub mod sideinfo;
pub mod stereo;
pub mod synth_window;
pub mod synthesis;

mod entropy_stage;
mod frame_decoder;
mod transform_state;

pub use frame_decoder::{
    GranuleWork,
    Mp3Decode,
};
pub use transform_state::TransformState;

#[cfg(test)]
pub(crate) mod test_inputs;

#[cfg(test)]
#[path = "decode_tests.rs"]
mod decode_tests;
