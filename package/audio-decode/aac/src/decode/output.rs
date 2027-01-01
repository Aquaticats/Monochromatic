//! Output rate,
//! sample count and channel interleaving for one decoded AAC frame.
//!
//! What:
//!     `output_len` is the number of output samples per channel:
//!     one AAC frame (1024 or 960 core samples) or twice that when dual-rate SBR doubles the rate.
//!     `collect_output` copies each output channel's samples into one interleaved `f32` buffer,
//!     with specialised loops for mono and stereo.
//! Why:
//!     The filterbank produces one separate `output` buffer per channel;
//!     the players expect interleaved samples
//!     (L0 R0 L1 R1 ...) at the final sample rate,
//!     and the mono and stereo loops avoid per-sample bounds checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function collectOutput(decoder: Decoder, pts: number | null): DecodedAudio {
//! //   const n = decoder.outputLen(); const channels = decoder.oc.outputs;
//! //   const samples = new Float32Array(n * channels.length);
//! //   for (const [c, [ty, iid, sub]] of channels.entries()) copyChannelIntoStride(samples, c, channels.length, elementOutput(ty, iid, sub, n));
//! //   return { sampleRate: decoder.outputSampleRate(), channels: channels.length, samples, pts };
//! // }
//! ```

/// What:
///     `DecodedAudio` is the value returned by the public decode methods:
///     sample rate,
///     channel count,
///     interleaved `f32` samples and the caller's timestamp.
/// Why:
///     `collect_output` builds this value and hands it to the player without another copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { DecodedAudio } from '../lib.ts';
/// ```
use crate::DecodedAudio;

/// What:
///      adds the output-rate queries and the interleaving method to the decoder.
/// Why:
///     The output stage is the last pass over one frame and lives apart from parsing.
///
/// In TS you'd write (pseudocode):
///
impl super::Decoder {
    /// What:
    ///     `sbr_ext_rate` returns the output sample rate SBR would use:
    ///     the signalled extension rate,
    ///     or twice the core rate when SBR was only found implicitly.
    ///     It equals the core rate for downsampled SBR.
    /// Why:
    ///     `output_len` compares it with the core rate to decide whether this frame's output is doubled.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbrExtRate(): number {
    ///   return this.cfg.sbr || this.cfg.extRateSignalled ? this.cfg.extSampleRate : 2 * this.cfg.sampleRate;
    /// }
    /// ```
    pub(crate) fn sbr_ext_rate(&self) -> u32 {
        // If SBR was signalled (explicitly or by rate), use the extension rate; otherwise an implicit HE-AAC stream doubles the core rate.
        if self.cfg.sbr || self.cfg.ext_rate_signalled {
            return self.cfg.ext_sample_rate;
        } else {
            return 2 * self.cfg.sample_rate;
        }
    }

    /// What:
    ///     `sbr_active` reports whether this stream reconstructs SBR:
    ///     SBR is explicitly or implicitly on
    ///     and the profile is not ER AAC-ELD,
    ///     whose low-delay SBR is not implemented.
    /// Why:
    ///     Every SBR decision (`output_len`,
    ///     the fill payload path and the synthesis hand-off) checks this one predicate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbrActive(): boolean { return this.sbrState === true && !this.syntax.eld(); }
    /// ```
    pub(crate) fn sbr_active(&self) -> bool {
        // `Some(true)` means SBR is on; ELD's low-delay SBR is left to the core.
        return self.sbr_state == Some(true) && !self.syntax.eld();
    }

    /// What:
    ///     `output_len` returns this frame's output samples per channel:
    ///     the core frame length,
    ///     doubled when SBR is active at a higher extension rate.
    /// Why:
    ///     A 1024-sample core frame at 24 kHz becomes 2048 output samples at 48 kHz after SBR;
    ///     `collect_output` sizes the interleaved buffer and slices each channel with this length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outputLen(): number {
    ///   const n = this.frameSamples();
    ///   return this.sbrActive() && this.sbrExtRate() > this.cfg.sampleRate ? 2 * n : n;
    /// }
    /// ```
    pub(crate) fn output_len(&self) -> usize {
        // Read the core frame length from the syntax copy.
        let n = self.frame_samples();
        // Dual-rate SBR doubles the output; downsampled or inactive SBR keeps the core length.
        if self.sbr_active() && self.sbr_ext_rate() > self.cfg.sample_rate {
            return 2 * n;
        } else {
            return n;
        }
    }

    /// What:
    ///     `output_sample_rate` returns the sample rate the player should use for this decoder's output,
    ///     doubled from the core rate when SBR doubles the output length.
    /// Why:
    ///     `DecodedAudio` carries the rate so the player resamples and displays the right time base.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outputSampleRate(): number { return this.outputLen() > this.frameSamples() ? this.cfg.sampleRate * 2 : this.cfg.sampleRate; }
    /// ```
    #[must_use]
    pub fn output_sample_rate(&self) -> u32 {
        // A longer output than the core frame can only come from dual-rate SBR.
        if self.output_len() > self.frame_samples() {
            return self.cfg.sample_rate * 2;
        } else {
            return self.cfg.sample_rate;
        }
    }

    /// What:
    ///     `collect_output` builds one `DecodedAudio` by interleaving the current `output` buffer of each
    ///     configured output channel into a fresh `f32` vector.
    ///     A missing element (an absent or failed slot) contributes zeros,
    ///     which stand for silence.
    /// Why:
    ///     Players need interleaved samples in output order,
    ///     and the common mono and stereo layouts get
    ///     whole-slice loops that compile to vector copies while rare multichannel layouts take the strided loop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// collectOutput(pts: number | null): DecodedAudio {
    ///   const n = this.outputLen(); const outs = this.oc.outputs; const nch = outs.length;
    ///   const samples = new Float32Array(n * nch);
    ///   for (let c = 0; c < nch; c++) { const src = this.channelOutput(outs[c], n); if (src) for (let i = 0; i < n; i++) samples[i * nch + c] = src[i]; }
    ///   return { sampleRate: this.outputSampleRate(), channels: nch, samples, pts };
    /// }
    /// ```
    pub(super) fn collect_output(
        &self,
        pts: Option<i64>,
    ) -> DecodedAudio {
        // Start a profiler scope; dropped at the end of the function, it attributes this stage's time.
        let _prof = crate::prof::scope(crate::prof::Stage::DecOutput);
        // Samples per channel and the configured output list with its channel count.
        let n = self.output_len();
        let outs = &self.oc.outputs;
        let nch = outs.len();
        // A missing element is silence: the zero fill stands for it.
        // What: `vec![0f32; n * nch]` allocates a zeroed interleaved buffer of `f32` samples.
        // Why: Each output channel writes its stride into the same buffer, and absent channels stay silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const samples = new Float32Array(n * nch);
        // ```
        let mut samples = vec![0f32; n * nch];
        // What: `chan` is a closure taking one `(type, instance, sub-channel)` tuple and returning a read-only slice of
        // its element's output, or `None` when the element slot is absent. `&(ty, iid, sub)` destructures a borrowed tuple
        // so nothing is copied.
        // Why: All three layout branches look up channel buffers the same way; a closure keeps that lookup in one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chan = ([ty, iid, sub]: [number, number, number]): Float32Array | undefined => {
        //   const e = this.elements[ty][iid]; return e === undefined ? undefined : e.ch[sub].output.subarray(0, n);
        // };
        // ```
        // Whole-slice interleaves (no per-sample push / capacity check), with
        // the common layouts spelled out so they vectorise.
        match outs.as_slice() {
            // Mono: copy the only channel directly into the whole buffer.
            [only] => {
                if let Some(src) = self.channel_output(only, n) {
                    samples.copy_from_slice(src);
                }
            }
            // Stereo: pair consecutive samples so each iteration writes one L and one R.
            [left, right] => {
                if let (Some(src_left), Some(src_right)) =
                    (self.channel_output(left, n), self.channel_output(right, n))
                {
                    // `as_chunks_mut::<2>()` views the buffer as `[L, R]` pairs; the iterators zip both channels' samples.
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
                    // A missing stereo channel falls back to silence in its stride.
                    for (c, o) in outs.iter().enumerate() {
                        if let Some(src) = self.channel_output(o, n) {
                            for (d, &v) in samples[c..].iter_mut().step_by(nch).zip(src) {
                                *d = v;
                            }
                        }
                    }
                }
            }
            // Multichannel: each channel writes every `nch`-th sample starting at its index.
            _ => {
                for (c, o) in outs.iter().enumerate() {
                    if let Some(src) = self.channel_output(o, n) {
                        for (d, &v) in samples[c..].iter_mut().step_by(nch).zip(src) {
                            *d = v;
                        }
                    }
                }
            }
        }
        // What: `channels: outs.len() as u16` narrows the channel count, which is at most 24 in AAC, to `u16`.
        // Why: `DecodedAudio` stores the count as `u16`; `as` casts without a check but the value is a layout length.
        return DecodedAudio {
            sample_rate: self.output_sample_rate(),
            channels: outs.len() as u16,
            samples,
            pts,
        };
    }

    /// What:
    ///     `channel_output` returns the first `n` output samples of the element channel a layout row names,
    ///     or `None` when that element is absent.
    /// Why:
    ///     Every interleaving branch looks up a channel the same way,
    ///     and a missing element is silence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channelOutput([ty, iid, sub]: [number, number, number], n: number): Float32Array | undefined {
    ///   const e = this.elements[ty]?.[iid]; return e === undefined ? undefined : e.ch[sub].output.subarray(0, n);
    /// }
    /// ```
    fn channel_output(
        &self,
        channel: &(u8, u8, u8),
        n: usize,
    ) -> Option<&[f32]> {
        let &(ty, iid, sub) = channel;
        let element = self.elements[ty as usize][iid as usize].as_ref()?;
        return Some(&element.ch[sub as usize].output[..n]);
    }
}
