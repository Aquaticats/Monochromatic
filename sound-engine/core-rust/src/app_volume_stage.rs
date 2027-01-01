//! The volume of the app itself,
//! laid on the block of sound an output is about to play.

/// What:
///     `FULL_SWINGS_PER_SECOND: f32` says how often the volume could go from silent to full in one second.
/// Why:
///     A jump in the middle of a wave clicks.
///     A hundredth of a second from one end to the other does not,
///     and nobody waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_SWINGS_PER_SECOND = 100;
/// ```
const FULL_SWINGS_PER_SECOND: f32 = 100.0;

/// What:
///     `AppVolumeStage` holds the factor in use and how far it may move with each frame.
/// Why:
///     Each open output has one,
///     used by its callback alone,
///     so it needs no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppVolumeStage = { gain: number; step: number };
/// ```
pub struct AppVolumeStage {
    /// The factor the last frame was multiplied by.
    gain: f32,
    /// The most the factor moves from one frame to the next.
    step: f32,
}

/// Making the stage and using it.
impl AppVolumeStage {
    /// What:
    ///     `new` makes the stage of an output that is being opened,
    ///     already at `gain`.
    /// Why:
    ///     The first frame then has the kept volume,
    ///     with no way down from full to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newStage = (rate: number, gain: number) => ({ gain, step: FULL_SWINGS_PER_SECOND / Math.max(rate, 1) });
    /// ```
    #[must_use]
    pub fn new(
        sample_rate: u32,
        gain: f32,
    ) -> AppVolumeStage {
        return AppVolumeStage {
            gain,
            step: FULL_SWINGS_PER_SECOND / sample_rate.max(1) as f32,
        };
    }

    /// What:
    ///     `apply` multiplies interleaved `samples` by the factor,
    ///     which goes towards `target` by at most one step a frame.
    ///     `&mut [f32]` lends the block for changing in place.
    /// Why:
    ///     It runs in the sound callback after the samples left the ring,
    ///     so a new volume is heard with the next block.
    ///     At exactly 1 no sample is touched,
    ///     and at exactly 0 the block is silence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function apply(stage: AppVolumeStage, samples: Float32Array, channels: number, target: number): void
    /// ```
    pub fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        target: f32,
    ) {
        if self.gain == target && target == 1.0 {
            return;
        }
        if self.gain == target && target == 0.0 {
            samples.fill(0.0);
            return;
        }
        // `chunks_mut` lends one frame after another, a sample for each channel.
        for frame in samples.chunks_mut(usize::from(channels.max(1))) {
            let left = target - self.gain;
            self.gain = if left.abs() <= self.step {
                target
            } else {
                self.gain + self.step.copysign(left)
            };
            for sample in frame.iter_mut() {
                *sample *= self.gain;
            }
        }
    }
}
