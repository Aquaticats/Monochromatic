//! The app's own volume applied to the samples that leave the sound loop.
//!
//! What:
//! `AppVolumeStage` holds the current and target gain from
//! `truepeak_core::app_volume::gain_of_app_volume`,
//! ramps briefly between them when the slider moves during sound,
//! and snaps at a new start so the first sample already has the kept level.
//! Why:
//! the app volume is independent of a song's level and of the true-peak measurement,
//! and moving it must be heard while the slider moves without a click.

/// Import the percentage at the top of the slider and the rule that turns a percentage into a gain.
/// What:
///     `FULL_APP_VOLUME` is the full percentage;
///     `gain_of_app_volume` is the shared third-power gain rule.
/// Why:
///     Both apps use the same rule,
///     so this stage applies exactly what Settings shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FULL_APP_VOLUME, gainOfAppVolume } from "truepeak-core";
/// ```
use truepeak_core::app_volume::{
    FULL_APP_VOLUME,
    gain_of_app_volume,
};

/// What:
///     `RAMP_SECONDS_DIVISOR: u32` is how many equal parts one second is split into for the app-volume ramp.
/// Why:
///     `100` makes the ramp a hundredth of a second (10 ms) at the stream's rate:
///     long enough that a step does not click,
///     short enough that a drag is heard while it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RAMP_SECONDS_DIVISOR = 100;
/// ```
const RAMP_SECONDS_DIVISOR: u32 = 100;

/// What:
///     `struct AppVolumeStage` holds the current gain,
///     the target gain,
///     and the short linear ramp between them in whole frames.
///     Its sibling a reader might expect is `LateGainChange`,
///     which moves a song's level by one decibel a second;
///     the app volume is heard while it moves and uses its own much shorter ramp.
/// Why:
///     One plain value owned by the ring producer scales a chunk without locks or allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppVolumeStage = { percent: number; gain: number; target: number; rampStart: number; rampFrames: number; rampPosition: number; hasProcessedFrames: boolean };
/// ```
pub(crate) struct AppVolumeStage {
    /// What:
    ///     `percent: u8` is the whole percentage last set,
    ///     capped at `FULL_APP_VOLUME`.
    /// Why:
    ///     The stage reports the value it applies and never exceeds full.
    percent: u8,
    /// What:
    ///     `gain: f32` is the linear factor the next frame is multiplied by.
    /// Why:
    ///     It moves from the old level to the target over the short ramp.
    gain: f32,
    /// What:
    ///     `target: f32` is the linear factor the set percentage asks for.
    /// Why:
    ///     The ramp ends exactly on it,
    ///     and a settled stage multiplies by it alone.
    target: f32,
    /// What:
    ///     `ramp_start: f32` is the gain the current ramp began from.
    /// Why:
    ///     A linear ramp can be computed from its start and the frame position without drift.
    ramp_start: f32,
    /// What:
    ///     `ramp_frames: u32` is the whole number of frames in the current ramp.
    /// Why:
    ///     The ramp length follows the stream's sample rate and is zero when settled.
    ramp_frames: u32,
    /// What:
    ///     `ramp_position: u32` is how many frames of the current ramp have been applied.
    /// Why:
    ///     It advances once per played frame and decides the gain of the next one.
    ramp_position: u32,
    /// What:
    ///     `has_processed_frames: bool` says whether any frame was scaled since the stage was built or a track started.
    /// Why:
    ///     Before the first frame the next start snaps to the kept value instead of ramping from an old one.
    has_processed_frames: bool,
}

/// Building the stage and setting its percentage.
impl AppVolumeStage {
    /// What:
    ///     `pub(crate) fn new() -> AppVolumeStage` builds the stage at full volume with no ramp.
    /// Why:
    ///     The app starts at full volume until Settings loads a kept value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): AppVolumeStage { const gain = gainOfAppVolume(FULL_APP_VOLUME); return { percent: FULL_APP_VOLUME, gain, target: gain, rampStart: gain, rampFrames: 0, rampPosition: 0, hasProcessedFrames: false }; }
    /// ```
    pub(crate) fn new() -> AppVolumeStage {
        // What:     `let gain = gain_of_app_volume(FULL_APP_VOLUME);` reads the exact unity gain at full volume.
        // Why:      Full volume must leave samples bit for bit as without the stage.
        let gain: f32 = gain_of_app_volume(FULL_APP_VOLUME);
        return AppVolumeStage {
            percent: FULL_APP_VOLUME,
            gain,
            target: gain,
            ramp_start: gain,
            ramp_frames: 0,
            ramp_position: 0,
            has_processed_frames: false,
        };
    }

    /// What:
    ///     `pub(crate) fn set_percent(&mut self, percent: u8, sample_rate: u32)` stores a slider percentage.
    /// Why:
    ///     A change while sound plays ramps for a hundredth of a second,
    ///     while a change before the first frame or without a rate snaps at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPercent(percent: number, sampleRate: number): void {
    ///   const held = Math.min(percent, FULL_APP_VOLUME);
    ///   const target = gainOfAppVolume(held);
    ///   this.percent = held;
    ///   if (target === this.target) return;
    ///   this.target = target;
    ///   if (!this.hasProcessedFrames || sampleRate === 0) { this.gain = target; this.rampStart = target; this.rampFrames = 0; this.rampPosition = 0; return; }
    ///   this.rampStart = this.gain;
    ///   this.rampFrames = Math.max(1, Math.floor(sampleRate / RAMP_SECONDS_DIVISOR));
    ///   this.rampPosition = 0;
    /// }
    /// ```
    pub(crate) fn set_percent(
        &mut self,
        percent: u8,
        sample_rate: u32,
    ) {
        // What:     `let held = percent.min(FULL_APP_VOLUME);` keeps a value over full as full.
        // Why:      The slider cannot ask for a boost above unity.
        let held: u8 = percent.min(FULL_APP_VOLUME);
        // What:     `let target = gain_of_app_volume(held);` turns the whole percentage into its linear factor.
        // Why:      The stage scales samples by the shared rule's gain.
        let target: f32 = gain_of_app_volume(held);
        self.percent = held;
        // `if target == self.target` leaves every field untouched when the gain is already the one asked for.
        if target == self.target {
            return;
        }
        self.target = target;
        // What:     `if !self.has_processed_frames || sample_rate == 0` snaps the current gain to the target.
        // Why:      No sample has been scaled yet (or there is no rate to time a ramp by), so the next sample must already have it.
        if !self.has_processed_frames || sample_rate == 0 {
            self.gain = target;
            self.ramp_start = target;
            self.ramp_frames = 0;
            self.ramp_position = 0;
            return;
        }
        self.ramp_start = self.gain;
        // What:     `let frames = (sample_rate / RAMP_SECONDS_DIVISOR).max(1);` is the ramp length in whole frames.
        // Why:      A hundredth of a second avoids a click, and at a tiny test rate at least one frame moves.
        let frames: u32 = (sample_rate / RAMP_SECONDS_DIVISOR).max(1);
        self.ramp_frames = frames;
        self.ramp_position = 0;
    }

    /// What:
    ///     `pub(crate) fn start_track(&mut self)` ends any ramp at the target gain and forgets processed frames.
    /// Why:
    ///     A track that starts must sound at the kept app volume from its first sample,
    ///     and a slider change before its first frame snaps for the same reason.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startTrack(): void { this.gain = this.target; this.rampStart = this.target; this.rampFrames = 0; this.rampPosition = 0; this.hasProcessedFrames = false; }
    /// ```
    pub(crate) fn start_track(&mut self) {
        self.gain = self.target;
        self.ramp_start = self.target;
        self.ramp_frames = 0;
        self.ramp_position = 0;
        self.has_processed_frames = false;
    }

    /// What:
    ///     `pub(crate) fn percent(&self) -> u8` reports the whole percentage the stage holds.
    /// Why:
    ///     Logs and tests read the capped value the stage applies.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// percent(): number { return this.percent; }
    /// ```
    pub(crate) fn percent(&self) -> u8 {
        return self.percent;
    }
}

/// Scaling a chunk of interleaved samples.
impl AppVolumeStage {
    /// What:
    ///     `pub(crate) fn apply(&mut self, samples: &mut [f32], channels: u16)` multiplies whole frames by the current gain,
    ///     advancing the short ramp once per frame.
    /// Why:
    ///     Every sample that reaches the ring passes this stage,
    ///     after the song's gain and clamp;
    ///     at full volume it skips the multiplication so samples stay bit-identical.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// apply(samples: number[], channels: number): void {
    ///   if (channels === 0) return;
    ///   const aligned = Math.floor(samples.length / channels) * channels;
    ///   if (aligned === 0) return;
    ///   this.hasProcessedFrames = true;
    ///   if (this.gain === this.target) {
    ///     if (this.gain === 1) return;
    ///     if (this.gain === 0) { samples.fill(0, 0, aligned); return; }
    ///     for (let i = 0; i < aligned; i++) samples[i] *= this.gain;
    ///     return;
    ///   }
    ///   let start = 0;
    ///   while (start < aligned) {
    ///     for (let c = 0; c < channels; c++) samples[start + c] *= this.gain;
    ///     this.advance();
    ///     start += channels;
    ///   }
    /// }
    /// ```
    pub(crate) fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
    ) {
        // What:     `let channels = usize::from(channels);` widens the frame width for indexing.
        // Why:      Frame boundaries are counted in `usize` samples.
        let width: usize = usize::from(channels);
        // `if width == 0 { return; }` leaves a channel-less buffer untouched, as the song gain stage does.
        if width == 0 {
            return;
        }
        // What:     `let aligned = samples.len() / width * width;` rounds the length down to whole frames.
        // Why:      A trailing partial frame must not shift channels or advance the ramp.
        let aligned: usize = samples.len() / width * width;
        // `if aligned == 0 { return; }` leaves a buffer shorter than one frame untouched.
        if aligned == 0 {
            return;
        }
        self.has_processed_frames = true;
        // What:     `let whole = &mut samples[..aligned];` borrows the whole-frame prefix for writing.
        // Why:      Every branch scales only complete frames.
        let whole: &mut [f32] = &mut samples[..aligned];
        // What:     `if self.gain == self.target` is the settled fast path.
        // Why:      A still stage needs no per-frame interpolation.
        if self.gain == self.target {
            // `if self.gain == 1.0 { return; }` leaves every sample bit for bit as it came in.
            if self.gain == 1.0 {
                return;
            }
            // What:     `if self.gain == 0.0` fills the whole frames with positive zero.
            // Why:      At 0% the output is only zeros, never a signed zero or a rounded remnant.
            if self.gain == 0.0 {
                whole.fill(0.0_f32);
                return;
            }
            // What:     `let multiplier = self.gain;` is the fixed settled factor.
            // Why:      A partial percentage scales every channel of every frame alike.
            let multiplier: f32 = self.gain;
            // `for sample in whole.iter_mut() { *sample *= multiplier; }` scales the whole frames.
            for sample in whole.iter_mut() {
                *sample *= multiplier;
            }
            return;
        }
        // What:     `for frame in whole.chunks_exact_mut(width)` walks one interleaved frame per turn.
        // Why:      All channels of a frame take the same gain and the ramp advances once per frame.
        for frame in whole.chunks_exact_mut(width) {
            // `let multiplier = self.gain;` is this frame's factor before the ramp advances.
            let multiplier: f32 = self.gain;
            // `for sample in frame.iter_mut() { *sample *= multiplier; }` scales every channel of the frame.
            for sample in frame.iter_mut() {
                *sample *= multiplier;
            }
            self.advance_one_frame();
        }
    }

    /// What:
    ///     `fn advance_one_frame(&mut self)` moves the linear ramp on by one frame and lands exactly on its target.
    /// Why:
    ///     Computing the level from the start and position keeps the ramp free of drift.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advanceOneFrame(): void {
    ///   this.rampPosition += 1;
    ///   if (this.rampPosition >= this.rampFrames) { this.gain = this.target; return; }
    ///   const part = this.rampPosition / this.rampFrames;
    ///   this.gain = this.rampStart + (this.target - this.rampStart) * part;
    /// }
    /// ```
    fn advance_one_frame(&mut self) {
        self.ramp_position = self.ramp_position.saturating_add(1);
        // `if self.ramp_position >= self.ramp_frames` ends the ramp exactly on the target.
        if self.ramp_position >= self.ramp_frames {
            self.gain = self.target;
            return;
        }
        // What:     `let part = self.ramp_position as f32 / self.ramp_frames as f32;` is how far along the ramp is.
        // Why:      A linear share between start and target is the shortest ramp that does not click.
        let part: f32 = self.ramp_position as f32 / self.ramp_frames as f32;
        self.gain = self.ramp_start + (self.target - self.ramp_start) * part;
    }
}
