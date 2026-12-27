//! A short ramp for the app-volume slider so a change never clicks.
//!
//! What:
//! `VolumeRamp` owns the currently applied volume and moves it to the value from the control block over
//! `VOLUME_RAMP_MILLIS`,
//! one frame at a time.
//! Why:
//! D194 asks to hear the slider while it moves,
//! with a ramp only long enough not to click,
//! not the one-decibel-per-second limit of a track's measured level.
//! The first sample after a start snaps to the kept volume because no frame of the output has been heard yet.

/// How long one volume change takes to reach its target,
/// in milliseconds.
///
/// What:
///     `VOLUME_RAMP_MILLIS: u32` is the ramp's duration.
///     `u32` (siblings `u16`/`u64`) matches the arithmetic with `sample_rate`.
/// Why:
///     D194 asks a ramp only long enough not to click;
///     five milliseconds is short enough to feel immediate and spans several frames at any supported rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOLUME_RAMP_MILLIS = 5;
/// ```
pub(crate) const VOLUME_RAMP_MILLIS: u32 = 5;

/// What:
///     `pub(crate) struct VolumeRamp` holds the volume a stream currently applies,
///     the volume it moves toward,
///     and the frames left in that movement.
///     Its sibling `LateGainChange` moves a track's level slowly;
///     this one moves the user's slider quickly.
/// Why:
///     the realtime callback owns one value by value,
///     so the ramp allocates nothing and takes no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VolumeRamp = { sampleRate: number; current: number; target: number; step: number; framesLeft: number };
/// ```
pub(crate) struct VolumeRamp {
    /// What:
    ///     `sample_rate: u32` is the stream's frames per second (`u16` too narrow at 192000;
    ///     `u64` needless).
    /// Why:
    ///     the number of frames in the five-millisecond ramp follows from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number;
    /// ```
    sample_rate: u32,
    /// What:
    ///     `current: f32` is the volume multiplier applied to the next frame;
    ///     `f64` would be needless for one output factor.
    /// Why:
    ///     a ramp starts from what the last frame used and reaches its target without a jump.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// current: number;
    /// ```
    current: f32,
    /// What:
    ///     `target: f32` is the volume the ramp moves toward.
    /// Why:
    ///     each block compares the control block's new value with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// target: number;
    /// ```
    target: f32,
    /// What:
    ///     `step: f32` is added to `current` after each frame while a ramp is active.
    /// Why:
    ///     one addition per frame avoids division on the realtime thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step: number;
    /// ```
    step: f32,
    /// What:
    ///     `frames_left: u32` counts the frames still to move;
    ///     `usize` would be wider than needed for a few milliseconds.
    /// Why:
    ///     zero means the ramp is settled and the block can use one multiplier.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// framesLeft: number;
    /// ```
    frames_left: u32,
}

/// Methods of the callback's app-volume ramp.
impl VolumeRamp {
    /// What:
    ///     `pub(crate) fn new(sample_rate, initial) -> VolumeRamp` builds a settled ramp at `initial`.
    /// Why:
    ///     a freshly opened output starts at the kept volume instead of sliding from one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(sampleRate: number, initial: number): VolumeRamp { ... }
    /// ```
    pub(crate) fn new(
        sample_rate: u32,
        initial: f32,
    ) -> VolumeRamp {
        // What:     sanitize the starting volume to the linear 0..1 range.
        // Why:      an unusable value must not poison every sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const volume = Number.isFinite(initial) ? Math.min(1, Math.max(0, initial)) : 1;
        // ```
        let volume: f32 = finite_volume(initial);
        return VolumeRamp {
            sample_rate,
            current: volume,
            target: volume,
            step: 0.0,
            frames_left: 0,
        };
    }

    /// What:
    ///     `pub(crate) fn seed(&mut self, volume: f32)` makes a rebuilt output start at this volume with no ramp.
    /// Why:
    ///     loading or seeking seeds the new callback from the control block's current volume,
    ///     so its first sample already has the kept value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seed(volume: number): void { const v = finite(volume); this.current = v; this.target = v; this.framesLeft = 0; this.step = 0; }
    /// ```
    pub(crate) fn seed(
        &mut self,
        volume: f32,
    ) {
        // What:     bound the incoming volume to 0..1; a bad value falls back to unity.
        // Why:      the seed comes from an atomic slot and must never poison the output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = finiteVolume(volume);
        // ```
        let next: f32 = finite_volume(volume);
        self.current = next;
        self.target = next;
        self.step = 0.0;
        self.frames_left = 0;
    }

    /// What:
    ///     `pub(crate) fn set_target(&mut self, volume: f32, snap: bool)` aims at `volume`,
    ///     snapping when `snap` is true or when a ramp is already settled on it.
    /// Why:
    ///     before the first heard sample a new output must use its kept volume at once;
    ///     after that a change moves over the short de-click ramp.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setTarget(volume: number, snap: boolean): void {
    ///   const next = finiteVolume(volume);
    ///   this.target = next;
    ///   if (snap || this.sampleRate === 0 || next === this.current) { this.current = next; this.framesLeft = 0; return; }
    ///   const frames = Math.max(1, Math.floor(this.sampleRate * VOLUME_RAMP_MILLIS / 1000));
    ///   this.framesLeft = frames; this.step = (next - this.current) / frames;
    /// }
    /// ```
    pub(crate) fn set_target(
        &mut self,
        volume: f32,
        snap: bool,
    ) {
        // What:     clean the target to 0..1; a non-finite value keeps the old one.
        // Why:      the volume comes from an atomic bit pattern that a caller could leave invalid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isFinite(volume)) return; const next = Math.min(1, Math.max(0, volume));
        // ```
        let next: f32 = finite_volume(volume);
        self.target = next;
        // What:     snap a fresh or un-timed stream straight to the target and end any movement.
        // Why:      the first sample after a start, or a zero-rate stream, must not slide from another volume.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (snap || this.sampleRate === 0 || next === this.current) { this.current = next; this.framesLeft = 0; this.step = 0; return; }
        // ```
        if snap || self.sample_rate == 0 || next == self.current {
            self.current = next;
            self.frames_left = 0;
            self.step = 0.0;
            return;
        }
        // What:     count the frames in the five-millisecond ramp, at least one.
        // Why:      a very low rate still has a frame to move on, and the ceiling keeps the division safe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = Math.max(1, Math.floor(this.sampleRate * VOLUME_RAMP_MILLIS / 1000));
        // ```
        let frames: u32 = self
            .sample_rate
            .saturating_mul(VOLUME_RAMP_MILLIS)
            .checked_div(1_000)
            .unwrap_or(1)
            .max(1);
        self.frames_left = frames;
        // What:     spread the difference evenly over those frames.
        // Why:      one addition per frame moves the multiplier to its target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.step = (next - this.current) / frames;
        // ```
        self.step = (next - self.current) / frames as f32;
    }

    /// What:
    ///     `pub(crate) fn apply(&mut self, samples: &mut [f32], channels: u16)` multiplies whole frames by the
    ///     current volume,
    ///     advancing the ramp once per frame,
    ///     and leaves a trailing partial frame untouched.
    /// Why:
    ///     every channel of a frame shares one multiplier and the amount advances with played sound only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// apply(samples: number[], channels: number): void {
    ///   if (channels === 0) return;
    ///   const aligned = Math.floor(samples.length / channels) * channels;
    ///   if (this.framesLeft === 0) { multiply(samples, aligned, this.current); return; }
    ///   for (let start = 0; start < aligned; start += channels) { multiplyFrame(...); advanceOneFrame(); }
    /// }
    /// ```
    pub(crate) fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
    ) {
        // What:     widen the channel count for slicing; `usize` is Rust's index and length type.
        // Why:      chunks_exact_mut takes a `usize` frame width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = channels;
        // ```
        let width: usize = usize::from(channels);
        // What:     a zero-channel stream has no frame to scale.
        // Why:      chunks_exact_mut(0) panics, and no samples make a frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (width === 0) return;
        // ```
        if width == 0 {
            return;
        }
        // What:     round the sample count down to whole frames.
        // Why:      a trailing partial frame must not shift channels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const aligned = Math.floor(samples.length / width) * width;
        // ```
        let aligned: usize = samples.len() / width * width;
        // What:     take the whole-frame prefix for scaling.
        // Why:      the settled and ramping paths share one aligned span.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const whole = samples.subarray(0, aligned);
        // ```
        let whole: &mut [f32] = &mut samples[..aligned];
        // What:     a settled ramp applies one multiplier to the whole span.
        // Why:      after arrival each sample costs one multiplication and no per-frame bookkeeping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.framesLeft === 0) { scaleAll(whole, this.current); return; }
        // ```
        if self.frames_left == 0 {
            if self.current == 0.0 {
                whole.fill(0.0);
                return;
            }
            for sample in whole.iter_mut() {
                *sample *= self.current;
            }
            return;
        }
        // What:     walk complete frames while the ramp is active.
        // Why:      each frame uses the current multiplier and then advances one step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const frame of chunks(whole, width)) { ... }
        // ```
        for frame in whole.chunks_exact_mut(width) {
            // What:     scale every channel of this frame by the current volume, or write positive zero at silence.
            // Why:      D194 asks 0% to be only zeros, so a negative sample must not become negative zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.current === 0) frame.fill(0); else for (let i = 0; i < width; i++) frame[i] *= this.current;
            // ```
            if self.current == 0.0 {
                frame.fill(0.0);
            } else {
                for sample in frame.iter_mut() {
                    *sample *= self.current;
                }
            }
            // What:     take one step along the ramp and clamp exactly onto the target at its end.
            // Why:      the next frame continues from where this one stopped and arrival ends the movement.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.framesLeft -= 1; this.current = this.framesLeft === 0 ? this.target : this.current + this.step;
            // ```
            self.frames_left -= 1;
            if self.frames_left == 0 {
                self.current = self.target;
            } else {
                self.current += self.step;
            }
        }
    }
}

/// What:
///     `fn finite_volume(volume: f32) -> f32` clamps a finite volume to `0.0..=1.0` and returns unity for
///     a non-finite value.
///     `f32` (sibling `f64`) matches the sample path.
/// Why:
///     the control block is written by another thread,
///     so a bad bit pattern must not blow up the callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finiteVolume = (v: number): number => Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : 1;
/// ```
fn finite_volume(volume: f32) -> f32 {
    // What:     reject NaN and infinities before clamping.
    // Why:      `clamp` with NaN keeps NaN, which would poison every sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isFinite(volume)) return 1;
    // ```
    if !volume.is_finite() {
        return 1.0;
    }
    // What:     clamp into the linear output range; tail expression returns it.
    // Why:      the native callback must never amplify and must accept 0 for silence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(1, Math.max(0, volume));
    // ```
    return volume.clamp(0.0, 1.0);
}

/// What:
///     `#[cfg(test)] #[path = "engine_worker_volume_ramp_tests.rs"] mod tests;` attaches the sibling host tests.
/// Why:
///     the ramp is realtime code,
///     so its movement,
///     snap and zero output are checked without AAudio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // engine_worker_volume_ramp_tests.ts
/// ```
#[cfg(test)]
#[path = "engine_worker_volume_ramp_tests.rs"]
mod tests;
