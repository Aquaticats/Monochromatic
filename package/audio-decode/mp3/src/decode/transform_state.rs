use std::mem::MaybeUninit;

use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
    SUBBAND_LINES,
};

use super::{
    antialias,
    imdct,
    synthesis,
};
/// The transform half of the decoder's persistent state.
///
/// Split out from [`Mp3Decode`] because the decoder's state divides cleanly in
/// two:
/// the bit reservoir belongs to the ENTROPY stage (frame-sync,
/// Huffman,
/// scalefactors,
/// requantize),
/// while the IMDCT overlap and synthesis FIFO belong
/// to the TRANSFORM stage.
/// Nothing is shared,
/// which is what lets the two stages
/// run as a pipeline on separate threads in the upstream crate.
pub struct TransformState {
    /// Previous granule's IMDCT tail for overlap-add,
    /// `[channel][line]`.
    imdct_overlap: [[f32; GRANULE_LINES]; 2],
    /// Synthesis filterbank FIFO `V[]`,
    /// `[channel][1024]`,
    /// a ring.
    synth_fifo: [[f32; 1024]; 2],
    /// Where each ring's newest slot is.
    /// The two advance together while a stream
    /// is stereo;
    /// mono granules advance only the first.
    synth_head: [usize; 2],
    /// IMDCT output for the synthesis stage,
    /// `[channel][line]`.
    /// Scratch,
    /// not
    /// state:
    /// `hybrid_into` writes all 576 lines before synthesis reads them,
    /// so
    /// it is reused rather than returned as a fresh zeroed array per granule.
    time: [[f32; GRANULE_LINES]; 2],
    /// What is known of the silent top of each `imdct_overlap` and `time`.
    above: [imdct::Above; 2],
    /// The second channel's overlap,
    /// ring and head are the first's,
    /// which alone are
    /// kept up to date:
    /// both channels have had the same spectra for a while.
    twins: bool,
}

impl Default for TransformState {
    fn default() -> Self {
        return Self {
            imdct_overlap: [[0.0; GRANULE_LINES]; 2],
            synth_fifo: [[0.0; 1024]; 2],
            synth_head: [0; 2],
            time: [[0.0; GRANULE_LINES]; 2],
            above: Default::default(),
            twins: false,
        };
    }
}

impl TransformState {
    #[must_use]
    pub fn new() -> Self {
        return Self::default();
    }

    /// FACTORED selects the AArch64 fast path.
    /// The original bitwise reference
    /// remains selectable by the upstream tests.
    /// Stage 2 for one granule:
    /// alias reduction → hybrid IMDCT → polyphase
    /// synthesis,
    /// appending interleaved PCM.
    /// Sequential per channel (the overlap
    /// and FIFO carry across granules),
    /// which is why the pipeline parallelises
    /// ACROSS stages rather than across granules.
    pub fn granule_to_pcm<const FACTORED: bool>(
        &mut self,
        gi: &[GranuleSideInfo; 2],
        spectrum: &mut GranuleSpectrum,
        channels: usize,
        pcm: &mut Vec<f32>,
    ) {
        let Self {
            imdct_overlap,
            synth_fifo,
            synth_head: [h0, h1],
            time,
            above,
            twins,
        } = self;
        // The same spectrum in both channels: one signal, played by both speakers.
        // From equal states it gives equal samples and equal states.
        let windows =
            |g: &GranuleSideInfo| return (g.window_switching, g.block_type, g.mixed_block);
        let [l, r] = &spectrum.lines;
        let same = channels == 2 && windows(&gi[0]) == windows(&gi[1]) && crate::alike(l, r);
        if same && !*twins {
            *twins = *h0 == *h1
                && crate::alike(&imdct_overlap[0], &imdct_overlap[1])
                && crate::alike(&synth_fifo[0], &synth_fifo[1]);
        } else if *twins && !same {
            imdct_overlap[1] = imdct_overlap[0];
            time[1] = time[0];
            above[1] = above[0];
            synth_fifo[1] = synth_fifo[0];
            *h1 = *h0;
            *twins = false;
        }
        for ch in 0..if *twins { 1 } else { channels } {
            let lines = &mut spectrum.lines[ch];
            let live = antialias::reduce_live(&gi[ch], lines, live_subbands(lines));
            imdct::hybrid_into(
                &gi[ch],
                &spectrum.lines[ch],
                live,
                &mut imdct_overlap[ch],
                &mut time[ch],
                &mut above[ch],
            );
        }
        let [t0, t1] = &*time;
        if channels == 2 {
            // D12: both channels' synthesis in one pass, written interleaved
            // straight into the frame's PCM (no per-channel copy, no per-sample
            // push).
            pcm.reserve(2 * GRANULE_LINES);
            let Some(out) = pcm.spare_capacity_mut().first_chunk_mut() else {
                return; // unreachable: room for one stereo granule was just reserved
            };
            let [f0, f1] = synth_fifo;
            if *twins {
                let mut one = [MaybeUninit::uninit(); GRANULE_LINES];
                synthesis::polyphase_into::<FACTORED>(t0, f0, *h0, &mut one);
                let out_slots: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES] = out;
                for (frame, sample) in out_slots.as_chunks_mut::<2>().0.iter_mut().zip(one) {
                    frame.fill(sample);
                }
                *h0 = synthesis::head_after(*h0);
                // SAFETY: `out` was the first 1,152 spare slots, so they are within the
                // capacity; `polyphase_into` wrote every one of `one`, and the loop two
                // of them from each.
                unsafe { pcm.set_len(pcm.len() + 2 * GRANULE_LINES) };
                return;
            }
            if h0 != h1 {
                // The stream was mono for a while: line the second ring up.
                f1.rotate_left((*h1 + 1024 - *h0) & 1023);
            }
            synthesis::polyphase_stereo_into::<FACTORED>([t0, t1], [f0, f1], *h0, out);
            *h0 = synthesis::head_after(*h0);
            *h1 = *h0;
            // SAFETY: `out` was the first 1,152 spare slots, so they are within the
            // capacity, and `polyphase_stereo_into` wrote every one of them.
            unsafe { pcm.set_len(pcm.len() + 2 * GRANULE_LINES) };
        } else {
            pcm.reserve(GRANULE_LINES);
            let Some(out) = pcm.spare_capacity_mut().first_chunk_mut() else {
                return; // unreachable: room for one mono granule was just reserved
            };
            synthesis::polyphase_into::<FACTORED>(t0, &mut synth_fifo[0], *h0, out);
            *h0 = synthesis::head_after(*h0);
            // SAFETY: `out` was the first 576 spare slots, so they are within the
            // capacity, and `polyphase_into` wrote every one of them.
            unsafe { pcm.set_len(pcm.len() + GRANULE_LINES) };
        }
    }
}

/// The subband from which up every line is +0.0.
fn live_subbands(lines: &[f32; GRANULE_LINES]) -> usize {
    let (subbands, _) = lines.as_chunks::<SUBBAND_LINES>();
    let silent = |sb: &&[f32; SUBBAND_LINES]| {
        return sb.iter().fold(0, |any, x| return any | x.to_bits()) == 0;
    };
    return subbands.len() - subbands.iter().rev().take_while(silent).count();
}
