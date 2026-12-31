// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! A decoder of MPEG-2 and MPEG-4 AAC in the Low Complexity profile,
//! alone,
//! with spectral band replication (SBR,
//! "HE-AAC"),
//! or with SBR and
//! parametric stereo (PS,
//! "HE-AAC v2"),
//! implemented from ISO/IEC 13818-7
//! and ISO/IEC 14496-3.
//!
//! Clause and table references refer to ISO/IEC 13818-7:2006,
//! or,
//! where
//! they name it,
//! to ISO/IEC 14496-3:2019.
//!
//! A [`Decoder`] decodes streams in two forms into PCM samples,
//! as 32-bit
//! floats at full scale 1.0:
//!
//! - frames of the Audio Data Transport Stream (ADTS),
//!   each of which
//!   describes the stream in its header:
//!   see [`adts`];
//! - `raw_data_block()`s,
//!   as a container carries them,
//!   with the
//!   [`AudioSpecificConfig`] that the container gives beside them,
//!   or with
//!   only a sampling frequency and a channel configuration where none
//!   describes them:
//!   see [`Decoder::from_raw`].
//!
//! The data is untrusted:
//! on any input,
//! it returns what it holds or an
//! [`Error`],
//! and never panics.
//!
//! ```no_run
//! use aac_decoder::Decoder;
//! use aac_decoder::adts::{self, Frame};
//!
//! let data = std::fs::read("stream.aac")?;
//! let mut rest = data.as_slice();
//! let mut decoder: Option<Decoder> = None;
//! let mut pcm = Vec::new();
//! while !rest.is_empty() {
//!     let frame = match Frame::parse(rest) {
//!         Ok(frame) => frame,
//!         // Skip to the next header.
//!         Err(_) => match adts::resync(rest) {
//!             Some(offset) => {
//!                 rest = &rest[offset..];
//!                 continue;
//!             }
//!             None => break,
//!         },
//!     };
//!     let decoder = decoder.get_or_insert_with(|| Decoder::from_adts(frame.header()));
//!     if let Ok(samples) = decoder.decode_adts(&frame) {
//!         pcm.extend_from_slice(samples.interleaved());
//!     }
//!     rest = &rest[frame.header().frame_length()..];
//! }
//! # Ok::<(), std::io::Error>(())
//! ```

pub mod adts;
mod audio_specific_config;
mod bitstream;
mod channel_configuration;
mod coupling;
mod crc;
mod decoder;
mod error;
mod fft;
mod filterbank;
mod huffman;
mod layout;
mod noise;
mod program_config;
mod ps;
mod quantization;
// Parts of it that only `internals` reads until the decoder reads them.
#[cfg_attr(not(feature = "unstable"), allow(dead_code))]
mod raw_data_block;
mod sampling_frequency;
mod sbr;
mod scalefactor_bands;
mod stereo;
mod tns;

pub use audio_specific_config::{AudioSpecificConfig, Ps, Sbr};
pub use channel_configuration::Speaker;
pub use decoder::{BLOCK_SAMPLES, Decoder, Samples};
pub use error::{Error, Invalid, Unsupported};
pub use program_config::{ChannelElement, ProgramConfig};

/// The decoder's parts,
/// for its tests and fuzz targets.
/// Not part of the
/// stable API.
#[cfg(feature = "unstable")]
#[doc(hidden)]
pub mod internals {
    pub use crate::crc::crc16;
    pub use crate::raw_data_block::ics::{
        ChannelStream, Codebook, IcsInfo, Tns, TnsFilter, TnsWindow, WindowSequence, WindowShape,
    };
    pub use crate::raw_data_block::{
        ChannelPair, Config, CouplingChannel, CouplingTarget, Element, GainList, MsMask,
        RawDataBlock, SbrPayload, adts_blocks,
    };
    pub use crate::sampling_frequency::SamplingFrequency;
    pub use crate::scalefactor_bands::swb_offsets;
}
