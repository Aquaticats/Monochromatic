use crate::bitio::BitReader;
use crate::decode::synthesis;
use crate::frame::{
    GRANULE_LINES,
    SUBBANDS,
};
use crate::{
    Error,
    Result,
};

use super::frame_header::{
    Layer,
    Layer12Header,
};
use super::layer1_frame_reader::read_layer1;
use super::layer2_frame_reader::read_layer2;
use super::sample_buffers::{
    Halves,
    SbSamples,
};

// ---- the decoder ---------------------------------------------------------------

/// Persistent Layer I/II decoder state:
/// the per-channel synthesis FIFO.
///
/// A frame depends on its predecessors only through this filterbank memory,
/// so
/// a corrupt frame costs that frame and nothing else.
#[derive(Clone)]
pub struct Layer12Decode {
    fifo: [[f32; 1024]; 2],
    /// Where each ring's newest slot is.
    head: [usize; 2],
    /// A frame has decoded (passed [`try_decode_frame`](Self::try_decode_frame)):
    /// this decoder is reading a real stream.
    decoded: bool,
}

impl Default for Layer12Decode {
    fn default() -> Self {
        return Self {
            fifo: [[0.0; 1024]; 2],
            head: [0; 2],
            decoded: false,
        };
    }
}

impl Layer12Decode {
    #[must_use]
    pub fn new() -> Self {
        return Self::default();
    }

    /// Decode one whole frame (`frame` starts at the 4 header bytes and runs to
    /// the frame's end) into interleaved PCM:
    /// `samples_per_frame() *
    /// channels()` floats.
    /// For a free-format frame the bitrate (which picks the
    /// Layer II table) comes from `frame.len()`.
    ///
    /// A frame [`try_decode_frame`](Self::try_decode_frame) refuses (and the
    /// filterbank memory is cleared),
    /// so damaged input is never louder than
    /// the stream:
    ///
    /// * once this decoder has decoded a frame,
    ///   decodes to SILENCE of the
    ///   frame's length,
    ///   standing in for the damaged frame of a real stream;
    /// * before that,
    ///   decodes to NOTHING (an empty `Vec`):
    ///   bytes of which no
    ///   frame has decoded are not a stream,
    ///   and a "decode" of them that is
    ///   silence from end to end would pass them off as one.
    ///
    /// Call that method to tell a refused frame from real silence and drop it.
    #[must_use]
    pub fn decode_frame(
        &mut self,
        header: &Layer12Header,
        frame: &[u8],
    ) -> Vec<f32> {
        match self.try_decode_frame(header, frame) {
            Ok(pcm) => return pcm,
            Err(_) if self.decoded => {
                return vec![0f32; header.samples_per_frame() * header.channels()];
            }
            Err(_) => return Vec::new(),
        }
    }

    /// [`decode_frame`](Self::decode_frame),
    /// refusing a frame that cannot be
    /// what an encoder wrote:
    ///
    /// * its allocation asks for more bits than the frame holds (the check
    ///   minimp3 makes:
    ///   `bs_frame->pos > bs_frame->limit`).
    ///   A damaged
    ///   allocation is the usual cause,
    ///   and so is a frame cut short;
    ///   the
    ///   missing bits used to read as zeros,
    ///   which requantize to the most
    ///   negative level of every allocated subband -- full-scale noise;
    /// * a Layer I allocation of 15,
    ///   which ISO/IEC 11172-3 2.4.2.5 forbids;
    /// * a decoded sample beyond [`MAX_OUTPUT_AMPLITUDE`](crate::MAX_OUTPUT_AMPLITUDE)
    ///   (or not finite):
    ///   the backstop for damage that is still valid syntax.
    ///
    /// A refused frame also clears the filterbank memory,
    /// as minimp3 restarts
    /// its decoder,
    /// so nothing of it leaks into the next frame.
    /// A frame that
    /// passes decodes exactly as it always did.
    ///
    /// # Errors
    /// [`Error::InvalidData`] for a frame refused as above.
    pub fn try_decode_frame(
        &mut self,
        header: &Layer12Header,
        frame: &[u8],
    ) -> Result<Vec<f32>> {
        let start = 4 + if header.crc_protected { 2 } else { 0 };
        let payload = frame.get(start..).unwrap_or(&[]);
        let mut br = BitReader::new(payload);
        let channels = header.channels();
        let over = |reader: &BitReader<'_>| return reader.bit_pos() > payload.len() * 8;
        let pcm = match header.layer {
            Layer::I => {
                let mut sb: SbSamples = [[[0.0; SUBBANDS]; 12]; 2];
                if !read_layer1(&mut br, header, &mut sb) {
                    self.reset();
                    return Err(Error::invalid("mpa frame: forbidden Layer I allocation"));
                }
                if over(&br) {
                    return Err(self.too_short());
                }
                self.synthesize_blocks(&sb, header)
            }
            Layer::II => {
                let kbps = header.effective_bitrate_kbps(frame.len());
                let mut time: Halves = [[[0.0; GRANULE_LINES]; 2]; 2];
                read_layer2(&mut br, header, kbps, &mut time);
                if over(&br) {
                    return Err(self.too_short());
                }
                self.synthesize_halves(&time, channels)
            }
        };
        if !crate::within_output_bound(&pcm) {
            self.reset();
            return Err(Error::invalid(
                "mpa frame: decodes beyond MAX_OUTPUT_AMPLITUDE",
            ));
        }
        self.decoded = true;
        return Ok(pcm);
    }

    fn too_short(&mut self) -> Error {
        self.reset();
        return Error::invalid("mpa frame: allocation asks for more bits than the frame holds");
    }

    /// The PCM of a Layer I frame.
    fn synthesize_blocks(
        &mut self,
        sb: &SbSamples,
        header: &Layer12Header,
    ) -> Vec<f32> {
        let channels = header.channels();
        let mut pcm = vec![0f32; header.samples_per_frame() * channels];
        for ch in 0..channels {
            #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
            synthesis::layer1_blocks(
                &sb[ch],
                &mut self.fifo[ch],
                &mut self.head[ch],
                &mut pcm[ch..],
                channels,
            );
            #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
            {
                self.fifo[ch].rotate_left(std::mem::take(&mut self.head[ch]));
                synthesis::polyphase_blocks(&sb[ch], &mut self.fifo[ch], &mut pcm[ch..], channels);
            }
        }
        return pcm;
    }

    /// The PCM of a Layer II frame:
    /// two 18-pass granules through the Layer III
    /// filterbank entries and their SIMD kernels.
    fn synthesize_halves(
        &mut self,
        time: &Halves,
        channels: usize,
    ) -> Vec<f32> {
        let mut pcm = vec![0f32; 2 * GRANULE_LINES * channels];
        let ([f0, f1], [h0, h1]) = (&mut self.fifo, &mut self.head);
        if channels == 2 && h0 != h1 {
            // The stream was mono for a while: line the second ring up.
            f1.rotate_left((*h1 + 1024 - *h0) & 1023);
        }
        for ([t0, t1], out) in time
            .iter()
            .zip(pcm.chunks_exact_mut(GRANULE_LINES * channels))
        {
            if channels == 2 {
                if let Some(frame) = out.first_chunk_mut() {
                    let uninit = synthesis::as_uninit(frame);
                    synthesis::polyphase_stereo_into::<true>(
                        [t0, t1],
                        [&mut *f0, &mut *f1],
                        *h0,
                        uninit,
                    );
                }
            } else if let Some(frame) = out.first_chunk_mut() {
                synthesis::polyphase_into::<true>(t0, f0, *h0, synthesis::as_uninit(frame));
            }
            *h0 = synthesis::head_after(*h0);
        }
        if channels == 2 {
            *h1 = *h0;
        }
        return pcm;
    }

    /// Clear the filterbank memory (after a refused frame,
    /// or a seek).
    /// Whether
    /// a frame has decoded yet ([`decode_frame`](Self::decode_frame)) is kept:
    /// it is still the same stream.
    pub fn reset(&mut self) {
        self.fifo = [[0.0; 1024]; 2];
        self.head = [0; 2];
    }
}
