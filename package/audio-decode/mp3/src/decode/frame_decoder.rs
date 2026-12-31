use crate::{
    Error,
    Result,
};

use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
};
use crate::header::FrameHeader;

use super::{
    entropy_stage::entropy,
    reservoir,
    transform_state::TransformState,
};
/// One granule handed from the entropy stage to the transform stage.
pub struct GranuleWork {
    pub side: [GranuleSideInfo; 2],
    pub spectrum: GranuleSpectrum,
}

/// Persistent decoder state across frames.
#[derive(Default)]
pub struct Mp3Decode {
    /// Carries leftover main-data bytes between frames (`main_data_begin`).
    reservoir: reservoir::Reservoir,
    /// The transform half (IMDCT overlap + synthesis FIFO).
    transform: TransformState,
    /// Every granule of the last frame decoded was silence standing in for
    /// main data that is not there (see [`Self::last_frame_concealed`]).
    last_concealed: bool,
    /// The granule spectrum the entropy stage writes and the transform reads,
    /// reused so a granule does not start by zeroing 4.6 KB (see `entropy`).
    spectrum: GranuleSpectrum,
    /// Per channel,
    /// the line `spectrum` is +0.0 from:
    /// what the last granule wrote,
    /// and what the transform spread from it,
    /// lies below (see `touched_lines`).
    dirty: [usize; 2],
}
impl Mp3Decode {
    #[must_use]
    pub fn new() -> Self {
        return Self::default();
    }

    /// Decode one frame's side-info + main-data into interleaved PCM samples.
    ///
    /// # Errors
    /// Whatever [`decode_frame_entropy`](Self::decode_frame_entropy) returns
    /// (a frame whose side information is invalid),
    /// and
    /// [`Error::InvalidData`](crate::Error::InvalidData) for a frame that
    /// decodes beyond [`MAX_OUTPUT_AMPLITUDE`](crate::MAX_OUTPUT_AMPLITUDE).
    /// Such a frame is to be dropped;
    /// the decoder stays usable.
    pub fn decode_frame(
        &mut self,
        header: &FrameHeader,
        side_info_bytes: &[u8],
        frame_main_data: &[u8],
    ) -> Result<Vec<f32>> {
        let channels = header.channel_mode.channels();
        let mut pcm = Vec::with_capacity(header.version.granules() * GRANULE_LINES * channels);
        // Each granule goes from the entropy stage straight into the transform
        // stage, by reference. The serial path used to collect the frame's
        // granules into a `Vec<GranuleWork>` first -- an allocation per frame,
        // and every granule's spectrum (4.6 KB) copied in and copied out again.
        // The two stages own disjoint state, so running them per granule rather
        // than per frame changes nothing they compute.
        let Self {
            reservoir,
            transform,
            last_concealed,
            spectrum,
            dirty,
        } = self;
        *last_concealed = false;
        *last_concealed = entropy(
            reservoir,
            (spectrum, dirty),
            header,
            side_info_bytes,
            frame_main_data,
            |side, granule_spectrum| {
                transform.granule_to_pcm::<true>(side, granule_spectrum, channels, &mut pcm)
            },
        )?;
        // The backstop for damage that is still valid syntax: see
        // `MAX_OUTPUT_AMPLITUDE`. The transform memory holds the same garbage,
        // so it goes too; the reservoir is the entropy stage's and stays.
        if !crate::within_output_bound(&pcm) {
            *transform = TransformState::default();
            *last_concealed = false;
            return Err(Error::invalid(
                "mp3 frame: decodes beyond MAX_OUTPUT_AMPLITUDE",
            ));
        }
        return Ok(pcm);
    }

    /// **Stage 1 (entropy).**
    /// Side info → reservoir → Huffman → scalefactors →
    /// requantize → joint stereo,
    /// producing one [`GranuleWork`] per granule.
    ///
    /// Touches only the bit reservoir,
    /// never the IMDCT overlap or synthesis FIFO,
    /// which is what makes it safe to run on its own thread ahead of stage 2.
    ///
    /// # Errors
    /// [`Error::InvalidData`](crate::Error::InvalidData) when the side information
    /// is malformed (see [`sideinfo::parse`]).
    pub fn decode_frame_entropy(
        &mut self,
        header: &FrameHeader,
        side_info_bytes: &[u8],
        frame_main_data: &[u8],
    ) -> Result<Vec<GranuleWork>> {
        // The pipelined decoder hands granules to another thread, so it needs
        // them OWNED; this is the one place they are collected.
        let mut out = Vec::with_capacity(header.version.granules());
        self.last_concealed = false;
        self.last_concealed = entropy(
            &mut self.reservoir,
            (&mut self.spectrum, &mut self.dirty),
            header,
            side_info_bytes,
            frame_main_data,
            |side, spectrum| {
                out.push(GranuleWork {
                    side: side.clone(),
                    spectrum: spectrum.clone(),
                });
            },
        )?;
        return Ok(out);
    }

    /// Whether every granule of the frame the last successful
    /// [`decode_frame`](Self::decode_frame) (or
    /// [`decode_frame_entropy`](Self::decode_frame_entropy)) returned is
    /// silence standing in for main data that is not there:
    /// the frame reaches
    /// back into a bit reservoir the decoder never saw (the stream was cut
    /// ahead of it,
    /// or frames before it were lost),
    /// so none of its audio could
    /// be decoded.
    /// `false` after a refused frame.
    ///
    /// Such frames keep their place at the start of a real stream (FFmpeg
    /// gives the same silence),
    /// but a "stream" of nothing else is not audio:
    /// The caller checks whether any frame contains real audio.
    #[must_use]
    pub fn last_frame_concealed(&self) -> bool {
        return self.last_concealed;
    }
}
