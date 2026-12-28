//! Moves a playing track's gain to a gain that arrives late,
//!  by at most one decibel per second of played sound.
//!
//! [The start-level design](../../../../../doc/planning/music-player-starts-a-track-at-its-saved-level-without-waiting.md)
//!  asks for a late measured gain to be applied smoothly rather than as a jump,
//!  and the owner limited that movement to one decibel per second.
//!  One plain struct owned by the audio callback holds the current level,
//!  the target level,
//!  and the multiplicative factor that moves the level one sample frame at a time.
//!  The factor comes from one `powf` per new target,
//!  so the realtime callback allocates,
//!  locks,
//!  logs,
//!  and computes no power or logarithm per sample.
//!  Once the target is reached,
//!  every sample costs one multiplication by the fixed gain times the user's volume.

/// What:
///      `pub const UNMEASURED_START_GAIN: f32 = 0.707_945_76;`.
///  The linear gain a song starts at while its own level is not known:
///  10^(-3/20),
///  which is -3 dB,
///  written as precisely as an `f32` holds it.
///  `f32` (sibling `f64`) because it is a gain like the measured ones and the samples.
/// Why:
///      The song plays at once,
///  below the ceiling of -1 dBTP,
///  and moves to its own level when that arrives.
///  A starting gain that cannot be used says nothing about the song either and starts it here.
/// Gotcha:
///      It stands here and not beside `CEILING` in `gain.rs`.
///  That file is in `MEASURING_SOURCES` (`measuring_code.rs`):
///  a change of it gives the measuring code a new identity,
///  and then both apps measure every song of every library anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNMEASURED_START_GAIN = 10 ** (-3 / 20); // -3 dB, approximately 0.70794576
/// ```
pub const UNMEASURED_START_GAIN: f32 = 0.707_945_76;

/// What:
///      `pub const MAX_LEVEL_CHANGE_DB_PER_SECOND: f64 = 1.0;`.
///  The fastest a late gain may move,
///  in decibels per second of played sound,
///  in either direction.
///  `f64` (siblings `f32` and an integer count) because decibel ratios and per-frame steps are fractional;
///  `f32` would round a long ramp.
/// Why:
///       The owner's limit in `doc/planning/music-player-starts-a-track-at-its-saved-level-without-waiting.md`
///  says "smooth out the level change so it's max 1dB/s";
///  one named constant lets tests derive their expectation from the design instead of repeating a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_LEVEL_CHANGE_DB_PER_SECOND = 1.0;
/// ```
pub const MAX_LEVEL_CHANGE_DB_PER_SECOND: f64 = 1.0;

/// What:
///      `const DB_PER_LINEAR_FACTOR: f64 = 20.0;`.
///  The decibel scale factor for a linear amplitude ratio:
///  a ratio is `10 ** (decibels / 20)`.
///  `f64` (sibling `f32`) to match the running gain and keep the step precise.
/// Why:
///       The conversion from a per-frame decibel step to a linear multiplier needs this constant;
///  naming it keeps a bare `20` out of the gain arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DB_PER_LINEAR_FACTOR = 20;
/// ```
const DB_PER_LINEAR_FACTOR: f64 = 20.0;

/// What:
///      `fn valid_gain(gain: f32) -> Option<f64>`.
///  Check whether a caller's linear gain can be used and return it widened to `f64`,
///  clamped to at most `1.0`.
///  `Option<f64>` (siblings `f64` with a sentinel and `Result<f64, E>`) marks an unusable gain without throwing;
///  `f64` (sibling `f32`) carries the running level with room for many frame multiplications.
/// Why:
///       `normalization_gain` yields gains greater than zero and at most one,
///  but the realtime callback must not panic or poison its level when a caller passes zero,
///  a negative value or `NaN`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validGain(gain: number): number | undefined {
///   if (!Number.isFinite(gain) || gain <= 0) return undefined;
///   return Math.min(gain, 1);
/// }
/// ```
fn valid_gain(gain: f32) -> Option<f64> {
    // What:     `if !gain.is_finite() || gain <= 0.0 { return None; }`. `!` inverts
    //           the boolean from `.is_finite()`, which is false for `NaN` and both
    //           infinities. `<=` rejects zero and negative gains. `None` is the empty
    //           variant of `Option`: no usable gain exists.
    // Why:      Zero would make the linear-to-dB ramp stall at silence and `NaN` would
    //           poison every later sample; an unusable value is refused here instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isFinite(gain) || gain <= 0) return undefined;
    // ```
    if !gain.is_finite() || gain <= 0.0 {
        return None;
    }
    // What:     `Some(f64::from(gain.min(1.0)))`. `.min(1.0)` clamps values above one
    //           down to one (Rust returns the other operand for `NaN`, already rejected
    //           above). `f64::from` widens the `f32` gain to `f64`. `Some(...)` is the
    //           present variant of `Option`, wrapping the usable gain.
    // Why:      The gain never amplifies above unity and the state stores the running
    //           level in `f64` so per-frame rounding stays tiny.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(gain, 1);
    // ```
    return Some(f64::from(gain.min(1.0)));
}

/// What:
///      `fn step_factor_for(sample_rate: u32, rising: bool) -> f64`.
///  The multiplier that moves the linear gain by one frame's allowed decibels:
///  above one when the level rises and below one when it falls.
///  `f64` (sibling `f32`) because a per-frame step is tiny and repeated multiplication must stay precise.
/// Why:
///       The realtime callback multiplies the running gain by this one factor per
///  frame instead of calling `powf` on every sample.
/// Gotcha:
///    The caller must reject a zero `sample_rate` first:
///      dividing by zero would make an infinite step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepFactorFor(sampleRate: number, rising: boolean): number {
///   const stepDb = MAX_LEVEL_CHANGE_DB_PER_SECOND / sampleRate;
///   const signedDb = rising ? stepDb : -stepDb;
///   return 10 ** (signedDb / DB_PER_LINEAR_FACTOR);
/// }
/// ```
fn step_factor_for(
    sample_rate: u32,
    rising: bool,
) -> f64 {
    // What:     `let step_db = MAX_LEVEL_CHANGE_DB_PER_SECOND / f64::from(sample_rate);`.
    //           Decibels allowed for one frame: the per-second limit spread over the
    //           frames in one second. `f64::from` widens the `u32` rate.
    // Why:      One played frame may move the level by this many decibels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepDb = MAX_LEVEL_CHANGE_DB_PER_SECOND / sampleRate;
    // ```
    let step_db = MAX_LEVEL_CHANGE_DB_PER_SECOND / f64::from(sample_rate);
    // What:     `let signed_step_db = if rising { step_db } else { -step_db };`.
    //           Rust's `if` expression yields a value; the unary minus makes a falling
    //           step negative. Explicit type annotation `f64` (sibling `f32`) keeps
    //           both arms the same width.
    // Why:      One signed decibel count drives both directions through one formula.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signedStepDb = rising ? stepDb : -stepDb;
    // ```
    let signed_step_db: f64 = if rising { step_db } else { -step_db };
    // What:     `10.0_f64.powf(signed_step_db / DB_PER_LINEAR_FACTOR)`. `.powf(x)` raises
    //           `10.0` to a fractional power, converting decibels to a linear ratio.
    //           Tail expression `return` -> gives the multiplier to the caller.
    // Why:      Multiplying the linear gain by this ratio changes its level by exactly
    //           one frame's decibels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 10 ** (signedStepDb / DB_PER_LINEAR_FACTOR);
    // ```
    return 10.0_f64.powf(signed_step_db / DB_PER_LINEAR_FACTOR);
}

/// What:
///      `pub struct LateGainChange { ... }`.
///  One playing track's saved level-change state:
///  the sample rate and channel count of its frames,
///  the current and target linear gains,
///  and the per-frame multiplier that moves the current gain to the target.
///  The caller owns it by value,
///  so no lock or allocation stands between the audio callback and this state.
///  Siblings a reader might expect (`Arc<Mutex<...>>`,
///      a trait object,
///      a boxed type) would add shared ownership or indirection the realtime path must not carry.
/// Why:
///       The audio callback asks one value to apply a late gain without jumps and without allocating or locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LateGainChange = {
///   sampleRate: number;
///   channels: number;
///   currentGain: number;
///   targetGain: number;
///   stepFactor: number;
///   changeStartGain: number;
///   changeFrames: number;
/// };
/// ```
#[derive(Clone)]
pub struct LateGainChange {
    /// What:
    ///     `sample_rate: u32`.
    ///  Frames per second per channel of the track being played.
    ///  `u32` (siblings `u16` too narrow at 192000,
    ///     `u64` overkill,
    ///     `i32` never negative) matches `AudioSpec::rate`.
    /// Why:
    ///      The per-frame decibel step is the one-decibel limit spread over this many frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number;
    /// ```
    sample_rate: u32,
    /// What:
    ///     `channels: u16`.
    ///  Samples per frame in the interleaved buffer.
    ///  `u16` (sibling `usize` would invite width confusion;
    ///     `u8` caps too low) matches `AudioSpec::channels`.
    /// Why:
    ///      Every channel of one frame gets the same gain,
    ///     so one advance belongs to one run of this many samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    channels: u16,
    /// What:
    ///     `current_gain: f64`.
    ///  The linear gain applied right now,
    ///     between zero and one.
    ///  `f64` (sibling `f32`) because repeated per-frame multiplications over minutes must
    ///  not drift the level past its target or its rate limit.
    /// Why:
    ///      The next frame's multiplier is read from this running level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// currentGain: number;
    /// ```
    current_gain: f64,
    /// What:
    ///     `target_gain: f64`.
    ///  The linear gain the level moves toward,
    ///     or the starting gain when no change is due.
    ///  `f64` (sibling `f32`) so a comparison against `current_gain` sees the exact same value the movement clamps to.
    /// Why:
    ///      Reaching it exactly ends the movement and lets the callback multiply by one fixed factor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// targetGain: number;
    /// ```
    target_gain: f64,
    /// What:
    ///     `step_factor: f64`.
    ///  The multiplier applied to `current_gain` after each frame while moving toward `target_gain`,
    ///  and kept after arrival so going back into that change can recompute its earlier level;
    ///  `1.0` when the track has no such change.
    ///  `f64` (sibling `f32`) because a high sample rate's step is close to zero in `f32`.
    /// Why:
    ///      Precomputing this factor once per target removes `powf` from the per-frame and per-sample path,
    ///  and keeping it after arrival lets a seek return along the change it made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stepFactor: number;
    /// ```
    step_factor: f64,
    /// What:
    ///     `change_start_gain: f64`.
    ///  The linear gain at which the current target change began,
    ///  or the starting gain of a track with no change.
    ///  `f64` (sibling `f32`) because the change computes this level from the running gain.
    /// Why:
    ///      Going back along the change stops at this level instead of crossing into an
    ///  earlier track or an earlier target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeStartGain: number;
    /// ```
    change_start_gain: f64,
    /// What:
    ///     `change_frames: u64`.
    ///  How many frames have been processed since the current change began,
    ///  including frames played after the level reached its target.
    ///  `u64` (siblings `u32` too small for many hours at high rates,
    ///  `usize` not portability-stable across targets,
    ///  `i64` never negative) counts sample frames rather than samples so stereo and mono move alike.
    /// Why:
    ///      Going back subtracts the unheard frame count from this total without walking frame by frame,
    ///  and the settled frames after arrival keep a rewind inside the plateau until it is
    ///  deep enough to reach the ramp.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeFrames: number;
    /// ```
    change_frames: u64,
    /// What:
    ///     `has_processed_frames: bool` says whether `process` has scaled a frame since `start_track`.
    /// Why:
    ///     Until then nobody can have heard this track's level,
    ///     so a measured gain may set it at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasProcessedFrames: boolean;
    /// ```
    has_processed_frames: bool,
}

/// Methods of the caller-owned late gain state.
impl LateGainChange {
    /// What:
    ///      `pub fn start_track(&mut self, sample_rate: u32, channels: u16, starting_gain: f32)`.
    ///  Begin a new track at its starting gain with no movement,
    ///  replacing whatever the previous track was doing.
    ///  `&mut self` borrows the state so it changes in place;
    ///  `starting_gain: f32` (sibling `f64`) matches `normalization_gain`'s return type.
    /// Why:
    ///       A new track must begin at its own level immediately,
    ///  even while the track before it was in the middle of a slow level change.
    /// Gotcha:
    ///    A starting gain that is zero,
    ///      negative or not finite falls back to `UNMEASURED_START_GAIN`,
    ///  the start of a track whose level is not known;
    ///  a gain above one is clamped to `1.0`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startTrack(sampleRate: number, channels: number, startingGain: number): void {
    ///   const gain = validGain(startingGain) ?? UNMEASURED_START_GAIN;
    ///   this.sampleRate = sampleRate;
    ///   this.channels = channels;
    ///   this.currentGain = gain;
    ///   this.targetGain = gain;
    ///   this.stepFactor = 1;
    ///   this.changeStartGain = gain;
    ///   this.changeFrames = 0;
    /// }
    /// ```
    pub fn start_track(
        &mut self,
        sample_rate: u32,
        channels: u16,
        starting_gain: f32,
    ) {
        // What:     `let settled_gain = valid_gain(starting_gain).unwrap_or(f64::from(UNMEASURED_START_GAIN));`.
        //           `.unwrap_or(...)` takes the value out of `Some`, or substitutes the unknown-level
        //           start gain when `valid_gain` returned `None`, dropping the absent value.
        //           `f64::from(UNMEASURED_START_GAIN)` widens the `f32` constant without losing anything.
        // Why:      An unusable starting gain starts the track like one whose level is not known, never at
        //           full level, and neither poisons the track nor panics.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const settledGain = validGain(startingGain) ?? UNMEASURED_START_GAIN;
        // ```
        let settled_gain = valid_gain(starting_gain).unwrap_or(f64::from(UNMEASURED_START_GAIN));
        // What:     Store the new stream shape, the settled level in both gain fields, a
        //           factor of `1.0` so no frame moves it, and a fresh change starting at that
        //           gain after zero frames.
        // Why:      A new track starts exactly at its gain and ignores the old movement and
        //           any old change that a seek could otherwise go back into.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.sampleRate = sample_rate; this.channels = channels;
        // this.currentGain = settledGain; this.targetGain = settledGain; this.stepFactor = 1.0;
        // this.changeStartGain = settledGain; this.changeFrames = 0;
        // ```
        self.sample_rate = sample_rate;
        self.channels = channels;
        self.current_gain = settled_gain;
        self.target_gain = settled_gain;
        self.step_factor = 1.0;
        self.change_start_gain = settled_gain;
        self.change_frames = 0;
        self.has_processed_frames = false;
    }

    /// What:
    ///      `pub fn new(sample_rate: u32, channels: u16, starting_gain: f32) -> LateGainChange`.
    ///  Build a fresh state for a track beginning at `starting_gain`.
    ///  `LateGainChange` is returned by value so the caller owns it without a box or lock.
    /// Why:
    ///       Most callers create the state once and hand it to the audio callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(sampleRate: number, channels: number, startingGain: number) { ... }
    /// ```
    pub fn new(
        sample_rate: u32,
        channels: u16,
        starting_gain: f32,
    ) -> LateGainChange {
        // What:     `let mut change = LateGainChange { ... };`. A mutable local with safe
        //           placeholder fields, `mut` allowing the call below to change it.
        // Why:      `start_track` is the one place that applies the starting-gain rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const change: LateGainChange = { sampleRate: 0, channels: 0, currentGain: 1, targetGain: 1, stepFactor: 1, changeStartGain: 1, changeFrames: 0 };
        // ```
        let mut change = LateGainChange {
            sample_rate: 0,
            channels: 0,
            current_gain: 1.0,
            target_gain: 1.0,
            step_factor: 1.0,
            change_start_gain: 1.0,
            has_processed_frames: false,
            change_frames: 0,
        };
        // What:     `change.start_track(sample_rate, channels, starting_gain);` fills in
        //           the real stream shape and settled gain.
        // Why:      Reset the placeholder to the caller's track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // change.startTrack(sampleRate, channels, startingGain);
        // ```
        change.start_track(sample_rate, channels, starting_gain);
        // What:     `return change;` moves the owned state to the caller. Tail `return`.
        // Why:      The caller owns the state and passes it to the audio callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return change;
        // ```
        return change;
    }

    /// What:
    ///      `pub fn set_target(&mut self, target_gain: f32)`.
    ///  Give the state a late measured gain to move toward,
    ///  beginning from the level it holds now.
    ///  `&mut self` borrows the state so the movement starts in place;
    ///  `target_gain: f32` (sibling `f64`) matches `normalization_gain`'s return type.
    /// Why:
    ///       A gain that arrives after a track started changes the target without jumping the level,
    ///      and a second answer during a movement redirects from where the level is now.
    /// Gotcha:
    ///    A target that is zero,
    ///      negative or not finite is ignored and the previous target stays;
    ///      a target above one is clamped to `1.0`.
    ///    A zero sample rate has no time base,
    ///      so the target applies at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setTarget(targetGain: number): void {
    ///   const target = validGain(targetGain);
    ///   if (target === undefined) return;
    ///   this.targetGain = target;
    ///   if (target === this.currentGain) {
    ///     this.changeStartGain = this.currentGain; this.changeFrames = 0; this.stepFactor = 1; return;
    ///   }
    ///   if (this.sampleRate === 0) {
    ///     this.currentGain = target; this.changeStartGain = target; this.changeFrames = 0; this.stepFactor = 1; return;
    ///   }
    ///   this.changeStartGain = this.currentGain; this.changeFrames = 0;
    ///   this.stepFactor = stepFactorFor(this.sampleRate, target > this.currentGain);
    /// }
    /// ```
    pub fn set_target(
        &mut self,
        target_gain: f32,
    ) {
        // What:     `let Some(sanitized_target) = valid_gain(target_gain) else { return; };`.
        //           A `let`-`else`: bind the present value of `Option`, or run the `else`
        //           arm (`return`) and leave the state untouched when the gain is unusable.
        // Why:      Zero, `NaN` and other invalid gains cannot describe a level; the
        //           previous target keeps moving without a panic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sanitizedTarget = validGain(targetGain);
        // if (sanitizedTarget === undefined) return;
        // ```
        let Some(sanitized_target) = valid_gain(target_gain) else {
            return;
        };
        // What:     Store the new target in the state.
        // Why:      Later frames clamp to this exact value and the getter reports it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.targetGain = sanitizedTarget;
        // ```
        self.target_gain = sanitized_target;
        // What:     `if sanitized_target == self.current_gain` resets the change to start at
        //           this settled level with zero frames, sets the factor to `1.0` and returns.
        //           `==` compares the two `f64` gains exactly.
        // Why:      A target already reached needs no movement, costs one multiplication
        //           per sample from now on, and ends any earlier change that a seek might go back into.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sanitizedTarget === this.currentGain) {
        //   this.changeStartGain = this.currentGain; this.changeFrames = 0; this.stepFactor = 1; return;
        // }
        // ```
        if sanitized_target == self.current_gain {
            self.change_start_gain = self.current_gain;
            self.change_frames = 0;
            self.step_factor = 1.0;
            return;
        }
        // What:     `if self.sample_rate == 0` snaps the current gain to the target,
        //           makes that settled level the change start at zero frames, sets the factor
        //           to `1.0` and returns.
        // Why:      A zero sample rate has no frames per second to spread a limited change
        //           over, and dividing by it in the step formula would produce an infinite
        //           step; snapping avoids both the panic and the meaningless ramp.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.sampleRate === 0) {
        //   this.currentGain = sanitizedTarget; this.changeStartGain = sanitizedTarget; this.changeFrames = 0; this.stepFactor = 1; return;
        // }
        // ```
        if self.sample_rate == 0 {
            self.current_gain = sanitized_target;
            self.change_start_gain = sanitized_target;
            self.change_frames = 0;
            self.step_factor = 1.0;
            return;
        }
        // What:     `self.change_start_gain = self.current_gain; self.change_frames = 0;`
        //           records the level and frame count this new change starts from.
        // Why:      Going back along the change stops at this level and measures frames from here,
        //           never crossing into an earlier target or track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.changeStartGain = this.currentGain; this.changeFrames = 0;
        // ```
        self.change_start_gain = self.current_gain;
        self.change_frames = 0;
        // What:     `let rising = sanitized_target > self.current_gain;` picks the
        //           direction: true means the level must move up.
        // Why:      The per-frame factor is above one for a rise and below one for a fall.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rising = sanitizedTarget > this.currentGain;
        // ```
        let rising = sanitized_target > self.current_gain;
        // What:     `let factor = step_factor_for(self.sample_rate, rising);` computes the
        //           one-frame multiplier for this target and rate.
        // Why:      The realtime path then repeats one multiplication per frame instead of
        //           calling `powf`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const factor = stepFactorFor(this.sampleRate, rising);
        // ```
        let factor = step_factor_for(self.sample_rate, rising);
        // What:     Store the computed multiplier.
        // Why:      Frames read it until the target is reached and it resets to `1.0`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stepFactor = factor;
        // ```
        self.step_factor = factor;
    }

    /// What:
    ///     `pub fn set_measured_gain(&mut self, measured_gain: f32)` takes the gain a measurement found after the
    ///     track was started:
    ///     the level itself while no frame of the track has been processed,
    ///     the target of a slow movement afterwards.
    ///     An unusable number changes nothing.
    /// Why:
    ///     A restored track waits paused,
    ///     and its gain often arrives before Play is pressed.
    ///     Nobody has heard its level yet,
    ///     so nothing has to move slowly,
    ///     and the first sound is already right.
    ///     `set_target` stays apart from this for a caller that builds a new state in the middle of a track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setMeasuredGain(measuredGain: number): void {
    ///   if (!isUsable(measuredGain)) return;
    ///   if (this.hasProcessedFrames) this.setTarget(measuredGain);
    ///   else this.startTrack(this.sampleRate, this.channels, measuredGain);
    /// }
    /// ```
    pub fn set_measured_gain(
        &mut self,
        measured_gain: f32,
    ) {
        if valid_gain(measured_gain).is_none() {
            return;
        }
        if self.has_processed_frames {
            self.set_target(measured_gain);
            return;
        }
        self.start_track(self.sample_rate, self.channels, measured_gain);
    }

    /// What:
    ///      `pub fn rewind_frames(&mut self, frames: u64)`.
    ///  Go back `frames` frames along the current change's trajectory,
    ///  so the next played frame continues from the level reached that many frames earlier,
    ///  and clamp at the start of that change when `frames` reaches past it.
    ///  `&mut self` borrows the state for writing;
    ///  `frames: u64` (siblings `u32`,
    ///      `usize`,
    ///      `i64`) counts sample frames,
    ///      not samples,
    ///  matching `change_frames`.
    /// Why:
    ///       Decoding runs ahead of the speakers in the ring and carryover buffer,
    ///  so a seek discards already-decoded frames and must return the level to what was heard.
    /// Gotcha:
    ///    Frames processed after the level reached its target still count,
    ///  so a short rewind stays at the target and only a deeper one reaches back into the ramp.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rewindFrames(frames: number): void {
    ///   if (frames === 0) return;
    ///   const remaining = Math.max(0, this.changeFrames - frames);
    ///   this.changeFrames = remaining;
    ///   if (remaining === 0) { this.currentGain = this.changeStartGain; return; }
    ///   const moved = this.changeStartGain * this.stepFactor ** remaining;
    ///   if (this.targetGain > this.changeStartGain) this.currentGain = Math.min(moved, this.targetGain);
    ///   else if (this.targetGain < this.changeStartGain) this.currentGain = Math.max(moved, this.targetGain);
    ///   else this.currentGain = this.targetGain;
    /// }
    /// ```
    pub fn rewind_frames(
        &mut self,
        frames: u64,
    ) {
        // What:     `if frames == 0 { return; }` leaves every field bit-identical when no
        //           frames are rewound.
        // Why:      A seek with nothing decoded ahead must not recompute and perturb the
        //           running level.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (frames === 0) return;
        // ```
        if frames == 0 {
            return;
        }
        // What:     `let remaining_frames = self.change_frames.saturating_sub(frames);`
        //           subtracts the rewind from the change's frame count and stops at zero
        //           instead of wrapping or going below the change's start.
        // Why:      A rewind larger than the change must land exactly on its start level.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remainingFrames = Math.max(0, this.changeFrames - frames);
        // ```
        let remaining_frames = self.change_frames.saturating_sub(frames);
        // What:     `self.change_frames = remaining_frames;` stores the position reached after
        //           going back, so later frames continue from there.
        // Why:      Repeated rewinds and later movement must agree on the same frame count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.changeFrames = remainingFrames;
        // ```
        self.change_frames = remaining_frames;
        // What:     `if remaining_frames == 0` sets `current_gain` to `change_start_gain` and
        //           returns, without calling `powf`.
        // Why:      The start of the change is an exact stored gain and the furthest back a
        //           seek may go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (remainingFrames === 0) { this.currentGain = this.changeStartGain; return; }
        // ```
        if remaining_frames == 0 {
            self.current_gain = self.change_start_gain;
            return;
        }
        // What:     `let moved_gain = self.change_start_gain * self.step_factor.powf(remaining_frames as f64);`
        //           recomputes the change's level that many frames after its start in one power call;
        //           `as f64` widens the frame count for the fractional exponent.
        // Why:      Computing the level from the stored start and factor costs no loop over the
        //           rewound frames and allocates nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const movedGain = this.changeStartGain * this.stepFactor ** remainingFrames;
        // ```
        let moved_gain = self.change_start_gain * self.step_factor.powf(remaining_frames as f64);
        // What:     `if self.target_gain > self.change_start_gain` checks whether the change
        //           rises; a rising change's level never goes above its target.
        // Why:      Frames spent settled at the target must rewind inside that plateau until the
        //           ramp is reached, and a computed gain past the target clamps onto it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.targetGain > this.changeStartGain) {
        //   this.currentGain = Math.min(movedGain, this.targetGain);
        // }
        // ```
        if self.target_gain > self.change_start_gain {
            // What:     `if moved_gain >= self.target_gain` clamps the level to the target;
            //           otherwise it stores the recomputed moving level.
            // Why:      Reaching or passing the target in the recomputation means those frames
            //           were part of the settled plateau.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.currentGain = movedGain >= this.targetGain ? this.targetGain : movedGain;
            // ```
            if moved_gain >= self.target_gain {
                self.current_gain = self.target_gain;
            } else {
                self.current_gain = moved_gain;
            }
            // What:     `return;` ends the rising case without running the falling check.
            // Why:      The two changes have opposite directions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What:     `if self.target_gain < self.change_start_gain` checks whether the change
        //           falls; a falling change's level never goes below its target.
        // Why:      The falling direction clamps at the target on the way down.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.targetGain < this.changeStartGain) {
        //   this.currentGain = Math.max(movedGain, this.targetGain);
        // } else {
        //   this.currentGain = this.targetGain;
        // }
        // ```
        if self.target_gain < self.change_start_gain {
            // What:     `if moved_gain <= self.target_gain` clamps the level to the target;
            //           otherwise it stores the recomputed moving level.
            // Why:      Reaching or passing the target downward in the recomputation means those
            //           frames were part of the settled plateau.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.currentGain = movedGain <= this.targetGain ? this.targetGain : movedGain;
            // ```
            if moved_gain <= self.target_gain {
                self.current_gain = self.target_gain;
            } else {
                self.current_gain = moved_gain;
            }
            return;
        }
        // What:     `self.current_gain = self.target_gain;` handles a change whose start and
        //           target are equal, so no ramp exists.
        // Why:      A track that started settled stays at its own level.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.currentGain = this.targetGain;
        // ```
        self.current_gain = self.target_gain;
    }

    /// What:
    ///      `pub fn process(&mut self, samples: &mut [f32], volume: f32)`.
    ///  Apply the current gain times the user's `volume` to interleaved `f32` frames,
    ///  advancing the gain once per frame toward the target.
    ///  `&mut self` borrows the state so frames advance it;
    ///  `samples: &mut [f32]` borrows the interleaved buffer for in-place scaling;
    ///  `volume: f32` is separate so the user's control is never limited to one decibel per second.
    /// Why:
    ///       The Android realtime audio callback owns this state and calls this for each block,
    ///  so the late gain changes smoothly and a paused output passes no frames and stays still.
    /// Gotcha:
    ///    Complete frames only:
    ///      trailing samples shorter than one frame stay untouched and do not advance the gain.
    ///      A zero channel count leaves the buffer and level unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process(samples: number[], volume: number): void {
    ///   if (this.channels === 0) return;
    ///   const aligned = samples.length - (samples.length % this.channels);
    ///   if (this.currentGain === this.targetGain) {
    ///     const multiplier = this.currentGain * volume;
    ///     for (let i = 0; i < aligned; i++) samples[i] *= multiplier;
    ///     return;
    ///   }
    ///   for (let start = 0; start < aligned; start += this.channels) {
    ///     const multiplier = this.currentGain * volume;
    ///     for (let i = start; i < start + this.channels; i++) samples[i] *= multiplier;
    ///     this.advanceOneFrame();
    ///   }
    /// }
    /// ```
    pub fn process(
        &mut self,
        samples: &mut [f32],
        volume: f32,
    ) {
        // What:     `let channels = usize::from(self.channels);` widens the stored `u16`
        //           channel count to `usize` for indexing and slicing.
        // Why:      Frame boundaries are counted in `usize` samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = this.channels;
        // ```
        let channels = usize::from(self.channels);
        // What:     `if channels == 0 { return; }`. With no channels there are no frames,
        //           so leave the buffer and the gain untouched.
        // Why:      Division by zero and `chunks_exact_mut(0)` would panic; a zero-channel
        //           stream has nothing to scale.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (channels === 0) return;
        // ```
        if channels == 0 {
            return;
        }
        // What:     `let complete_frames_len = samples.len() / channels * channels;` rounds
        //           the sample count down to whole frames.
        // Why:      A trailing partial frame must stay untouched so channels never shift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const completeFramesLen = Math.floor(samples.length / channels) * channels;
        // ```
        let complete_frames_len = samples.len() / channels * channels;
        // What:     Remember that a frame of this track has been scaled; a call with no whole frame changes nothing.
        // Why:      From here on a measured gain must move slowly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (completeFramesLen > 0) this.hasProcessedFrames = true;
        // ```
        if complete_frames_len > 0 {
            self.has_processed_frames = true;
        }
        // What:     `let complete_samples = &mut samples[..complete_frames_len];` borrows a
        //           mutable slice of the whole-frame prefix; `&mut` states ownership is lent
        //           for writing, and `..n` is Rust's range-index slice up to index `n`.
        // Why:      Both the settled and moving paths scale the same whole-frame span.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const completeSamples = samples.subarray(0, completeFramesLen);
        // ```
        let complete_samples = &mut samples[..complete_frames_len];
        // What:     `if self.current_gain == self.target_gain` is the settled fast path:
        //           compute `multiplier = (self.current_gain as f32) * volume` once and
        //           multiply every sample in `complete_samples` by it.
        //           `as f32` narrows the running `f64` gain to the sample width.
        // Why:      Once the target is reached each sample costs one multiplication and
        //           nothing else; with gain `1.0` and volume `1.0` the multiplier is exactly
        //           `1.0` and IEEE multiplication leaves finite samples bit-identical.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.currentGain === this.targetGain) {
        //   const multiplier = this.currentGain * volume;
        //   for (const sample of completeSamples) sample *= multiplier;
        //   return;
        // }
        // ```
        if self.current_gain == self.target_gain {
            let multiplier = (self.current_gain as f32) * volume;
            for sample in complete_samples.iter_mut() {
                *sample *= multiplier;
            }
            // What:     `self.change_frames = self.change_frames.saturating_add((complete_frames_len / channels) as u64);`
            //           advances the change's frame count by the number of complete frames this
            //           settled block held; `as u64` widens the whole-frame count.
            // Why:      Settled frames after arrival are still frames since the change began, so
            //           a later rewind stays at the target until it reaches back past them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.changeFrames = Math.min(MAX_SAFE_INTEGER, this.changeFrames + completeFramesLen / channels);
            // ```
            self.change_frames = self
                .change_frames
                .saturating_add((complete_frames_len / channels) as u64);
            return;
        }
        // What:     `for frame in complete_samples.chunks_exact_mut(channels)` yields one
        //           mutable run of `channels` samples per loop turn and panics only for a zero
        //           chunk width, already returned above. `frame` is one interleaved audio frame.
        // Why:      Every channel of the frame shares one multiplier, then the level advances
        //           once for that frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let start = 0; start < completeSamples.length; start += channels) {
        //   const frame = completeSamples.subarray(start, start + channels);
        //   ...
        // }
        // ```
        for frame in complete_samples.chunks_exact_mut(channels) {
            // What:     `let multiplier = (self.current_gain as f32) * volume;` combines the
            //           frame's running gain with the user's volume; the cast narrows the
            //           `f64` running level to the `f32` samples.
            // Why:      One factor applies to every channel of this frame, while the volume
            //           is applied at full strength without any rate limit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const multiplier = this.currentGain * volume;
            // ```
            let multiplier = (self.current_gain as f32) * volume;
            // What:     `for sample in frame.iter_mut()` walks each channel slot in the
            //           frame as a mutable reference; `*sample *= multiplier` writes through the
            //           reference (the `*` dereferences it, which looks like a pointer in TS terms
            //           but is safe Rust's borrow).
            // Why:      Scale every channel of the frame by the same gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let c = 0; c < channels; c++) frame[c] *= multiplier;
            // ```
            for sample in frame.iter_mut() {
                *sample *= multiplier;
            }
            // What:     `self.advance_one_frame();` moves the running gain by one frame's
            //           decibels toward the target, or holds it once reached.
            // Why:      Only played frames advance the level, so a paused output stays still.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.advanceOneFrame();
            // ```
            self.advance_one_frame();
        }
    }

    /// What:
    ///      `pub fn current_gain(&self) -> f32`.
    ///  Report the linear gain the next frame will use.
    ///  `&self` borrows read-only;
    ///      `f32` (sibling `f64`) matches the sample width so tests
    ///  and callers see the level actually applied.
    /// Why:
    ///       Tests and callers can observe the level without decoding a sample,
    ///      and the callback can show the saved level if it needs to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// currentGain(): number { return this.currentGain; }
    /// ```
    pub fn current_gain(&self) -> f32 {
        // What:     `return self.current_gain as f32;` narrows the stored `f64` level to
        //           the `f32` gain the output uses. Tail `return`.
        // Why:      Callers need the level in the same precision as applied samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.currentGain;
        // ```
        return self.current_gain as f32;
    }

    /// What:
    ///      `pub fn target_gain(&self) -> f32`.
    ///  Report the linear gain the level is moving toward or resting at.
    ///  `&self` borrows read-only;
    ///      `f32` (sibling `f64`) matches the gain callers passed in.
    /// Why:
    ///       Tests and callers can confirm which target is active,
    ///      including an ignored invalid target that left the old one in place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// targetGain(): number { return this.targetGain; }
    /// ```
    pub fn target_gain(&self) -> f32 {
        // What:     `return self.target_gain as f32;` narrows the stored `f64` target to
        //           `f32`. Tail `return`.
        // Why:      The target came from an `f32` gain, so this gives it back unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.targetGain;
        // ```
        return self.target_gain as f32;
    }

    /// What:
    ///      `fn advance_one_frame(&mut self)`.
    ///  Move `current_gain` one frame's decibels toward `target_gain`,
    ///  clamping exactly onto the target when the step reaches or passes it.
    ///  `&mut self` borrows the state for writing.
    /// Why:
    ///       The movement stays even in decibels because each frame multiplies by one fixed factor,
    ///  and the clamp makes arrival exact instead of stopping a tiny step short or running past the target.
    ///  The step factor is kept after arrival so a later rewind can recompute an earlier level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advanceOneFrame(): void {
    ///   this.changeFrames = Math.min(MAX_SAFE_INTEGER, this.changeFrames + 1);
    ///   if (this.currentGain < this.targetGain) {
    ///     this.currentGain *= this.stepFactor;
    ///     if (this.currentGain >= this.targetGain) { this.currentGain = this.targetGain; }
    ///   } else if (this.currentGain > this.targetGain) {
    ///     this.currentGain *= this.stepFactor;
    ///     if (this.currentGain <= this.targetGain) { this.currentGain = this.targetGain; }
    ///   }
    /// }
    /// ```
    fn advance_one_frame(&mut self) {
        // What:     `self.change_frames = self.change_frames.saturating_add(1);` counts this
        //           processed frame against the current change, moving or already settled.
        // Why:      A rewind measures frames from the change's start, including the plateau
        //           after arrival.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.changeFrames = Math.min(MAX_SAFE_INTEGER, this.changeFrames + 1);
        // ```
        self.change_frames = self.change_frames.saturating_add(1);
        // What:     `if self.current_gain < self.target_gain` is the rising case; the gain
        //           multiplies by `self.step_factor` (above one).
        // Why:      One multiplication moves the linear gain by exactly one frame's decibels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.currentGain < this.targetGain) {
        //   this.currentGain *= this.stepFactor;
        //   ...
        // }
        // ```
        if self.current_gain < self.target_gain {
            // What:     `self.current_gain *= self.step_factor;` applies the precomputed
            //           rise multiplier to the running `f64` level.
            // Why:      Even decibel steps without a logarithm or power per frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.currentGain *= this.stepFactor;
            // ```
            self.current_gain *= self.step_factor;
            // What:     `if self.current_gain >= self.target_gain` clamps the level exactly
            //           onto the target while keeping `step_factor` for a possible rewind into
            //           this change.
            // Why:      The last step may reach or slightly pass the target; clamping makes
            //           arrival exact and stops further movement, while the settled fast path
            //           ignores the retained factor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.currentGain >= this.targetGain) { this.currentGain = this.targetGain; }
            // ```
            if self.current_gain >= self.target_gain {
                self.current_gain = self.target_gain;
            }
            // What:     `return;` ends the rising branch without checking the falling one.
            // Why:      The two directions are mutually exclusive.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What:     `if self.current_gain > self.target_gain` is the falling case; the gain
        //           multiplies by `self.step_factor` (below one).
        // Why:      One multiplication moves the linear gain down by one frame's decibels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.currentGain > this.targetGain) {
        //   this.currentGain *= this.stepFactor;
        //   ...
        // }
        // ```
        if self.current_gain > self.target_gain {
            // What:     `self.current_gain *= self.step_factor;` applies the precomputed
            //           fall multiplier to the running `f64` level.
            // Why:      Even decibel steps downward without a logarithm or power per frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.currentGain *= this.stepFactor;
            // ```
            self.current_gain *= self.step_factor;
            // What:     `if self.current_gain <= self.target_gain` clamps the level exactly
            //           onto the target while keeping `step_factor` for a possible rewind into
            //           this change.
            // Why:      The last step may reach or slightly pass the target; clamping makes
            //           arrival exact and stops further movement, while the settled fast path
            //           ignores the retained factor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.currentGain <= this.targetGain) { this.currentGain = this.targetGain; }
            // ```
            if self.current_gain <= self.target_gain {
                self.current_gain = self.target_gain;
            }
        }
    }
}

/// What:
///      `#[cfg(test)] #[path = "late_gain_change_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///       Keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // late_gain_change.unit.test.ts
/// ```
#[cfg(test)]
#[path = "late_gain_change_tests.rs"]
mod tests;
