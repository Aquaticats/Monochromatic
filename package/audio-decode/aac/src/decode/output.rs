use crate::DecodedAudio;

impl super::Decoder {
    /// The SBR output rate:
    /// the signalled extension rate,
    /// or twice the core
    /// rate when SBR was found implicitly.
    /// Equal to the core rate for
    /// downsampled SBR.
    pub(crate) fn sbr_ext_rate(&self) -> u32 {
        if self.cfg.sbr || self.cfg.ext_rate_signalled {
            return self.cfg.ext_sample_rate;
        } else {
            return 2 * self.cfg.sample_rate;
        }
    }

    /// SBR is reconstructed for this stream (ELD's low-delay SBR is not).
    pub(crate) fn sbr_active(&self) -> bool {
        return self.sbr_state == Some(true) && !self.syntax.eld();
    }

    /// Output samples per channel for this frame (doubled by dual-rate SBR).
    pub(crate) fn output_len(&self) -> usize {
        let n = self.frame_samples();
        if self.sbr_active() && self.sbr_ext_rate() > self.cfg.sample_rate {
            return 2 * n;
        } else {
            return n;
        }
    }

    /// The current output sample rate.
    #[must_use]
    pub fn output_sample_rate(&self) -> u32 {
        if self.output_len() > self.frame_samples() {
            return self.cfg.sample_rate * 2;
        } else {
            return self.cfg.sample_rate;
        }
    }

    pub(super) fn collect_output(
        &self,
        pts: Option<i64>,
    ) -> DecodedAudio {
        let _prof = crate::prof::scope(crate::prof::Stage::DecOutput);
        let n = self.output_len();
        let outs = &self.oc.outputs;
        let nch = outs.len();
        // A missing element is silence: the zero fill stands for it.
        let mut samples = vec![0f32; n * nch];
        let chan = |&(ty, iid, sub): &(u8, u8, u8)| -> Option<&[f32]> {
            return self.elements[ty as usize][iid as usize]
                .as_ref()
                .map(|e| return &e.ch[sub as usize].output[..n]);
        };
        // Whole-slice interleaves (no per-sample push / capacity check), with
        // the common layouts spelled out so they vectorise.
        match outs.as_slice() {
            [only] => {
                if let Some(src) = chan(only) {
                    samples.copy_from_slice(src);
                }
            }
            [left, right] => {
                if let (Some(src_left), Some(src_right)) = (chan(left), chan(right)) {
                    for ((d, &l), &r) in samples
                        .as_chunks_mut::<2>()
                        .0
                        .iter_mut()
                        .zip(src_left)
                        .zip(src_right)
                    {
                        d[0] = l;
                        d[1] = r;
                    }
                } else {
                    for (c, o) in outs.iter().enumerate() {
                        if let Some(src) = chan(o) {
                            for (d, &v) in samples[c..].iter_mut().step_by(nch).zip(src) {
                                *d = v;
                            }
                        }
                    }
                }
            }
            _ => {
                for (c, o) in outs.iter().enumerate() {
                    if let Some(src) = chan(o) {
                        for (d, &v) in samples[c..].iter_mut().step_by(nch).zip(src) {
                            *d = v;
                        }
                    }
                }
            }
        }
        return DecodedAudio {
            sample_rate: self.output_sample_rate(),
            channels: outs.len() as u16,
            samples,
            pts,
        };
    }
}
