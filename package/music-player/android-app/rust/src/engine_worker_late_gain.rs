//! The audio callback's gain state while a late measured gain moves the level.
//!
//! What:
//! `CallbackGain` owns one `LateGainChange` from `truepeak-core` and the target bits it already handed
//! to that state.
//! Why:
//! A gain that lands after a track started must move at most one decibel per second without allocating,
//! locking,
//! or logging in the realtime callback;
//! keeping the state in one host-testable value lets the host nextest run check the movement,
//! the seek rebuild,
//! and the volume change without AAudio.

/// Import the caller-owned late gain state and its one-decibel-per-second limit.
/// What:
///     `LateGainChange` holds the current level,
/// the target gain,
/// and the per-frame multiplier that
///     moves one toward the other.
///     Its siblings in `truepeak-core` are the plain gain math (a single multiplication) and the meter;
///     `LateGainChange` is the one piece that keeps state between audio frames.
/// Why:
///     The Android callback owns this state by value,
/// so it needs no lock or allocation while frames play.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LateGainChange } from "truepeak-core";
/// ```
use truepeak_core::LateGainChange;

/// What:
///     `pub(crate) struct CallbackGain { ... }` is the audio callback's owned gain state for one output
///     stream.
///     It holds the shared `LateGainChange` plus the target bits last given to it,
///     so an unchanged
///     target costs no call.
///     Its sibling a reader might expect is a bare `LateGainChange` alone;
///     the remembered target bits stop the callback from recomputing the step factor on every block.
/// Why:
///     The realtime callback reads the control block's target atomic and passes it here;
///     this value keeps no lock,
///     allocates nothing,
///     and logs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallbackGain = { change: LateGainChange; targetBits: number };
/// ```
pub(crate) struct CallbackGain {
    /// What:
    ///     `change: LateGainChange` is the moving level state owned by this callback.
    ///     It is stored by value,
    ///     with no `Box`,
    ///     `Rc`,
    ///     or `Arc` wrapper.
    /// Why:
    ///     The callback is the only code that touches it,
    ///     so the state lives directly in the callback closure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// change: LateGainChange;
    /// ```
    change: LateGainChange,
    /// What:
    ///     `target_bits: u32` is the bit pattern of the target gain last handed to `change`.
    ///     The sibling `f32` would compare NaN as unequal to itself;
    ///     the raw bits make an unchanged target one integer comparison.
    /// Why:
    ///     The callback checks this each block and calls `set_target` only when the target changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// targetBits: number;
    /// ```
    target_bits: u32,
}

/// The gain operations the audio callback runs for one output stream.
impl CallbackGain {
    /// What:
    ///     `pub(crate) fn for_output(sample_rate: u32, channels: u16, current_level: f32, target_gain: f32) -> CallbackGain`
    ///     builds the state for a fresh output stream:
    ///     a new track's starting gain,
    ///     or a rebuilt output for the same track at its current level and target.
    ///     `sample_rate` and `channels` describe the frames of this stream;
    ///     `current_level` is the linear gain the first frame uses;
    ///     `target_gain` is the gain the level moves toward.
    ///     `f32` here (siblings `f64` and `u32`) matches the control block's stored gain bits and the
    ///     sample width.
    /// Why:
    ///     `reconfigure_output` seeds every new callback from the control block's published level and
    ///     target:
    ///     a new load stores both as its starting gain,
    ///     while a seek leaves a movement in progress,
    ///     so its rebuilt output resumes at the saved level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static forOutput(sampleRate, channels, currentLevel, targetGain) {
    ///   const change = LateGainChange.new(sampleRate, channels, currentLevel);
    ///   change.setTarget(targetGain);
    ///   return { change, targetBits: f32ToBits(targetGain) };
    /// }
    /// ```
    pub(crate) fn for_output(
        sample_rate: u32,
        channels: u16,
        current_level: f32,
        target_gain: f32,
    ) -> CallbackGain {
        // What:     `let mut change = LateGainChange::new(sample_rate, channels, current_level);` builds
        //           the settled state at the given level; `mut` lets the next call redirect its target.
        // Why:      A new track or a rebuilt output starts from the level the control block published.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const change = LateGainChange.new(sample_rate, channels, current_level);
        // ```
        let mut change = LateGainChange::new(sample_rate, channels, current_level);
        // What:     `change.set_target(target_gain);` starts a one-decibel-per-second movement from
        //           `current_level` toward `target_gain` when the two differ.
        // Why:      A seek during a movement keeps moving toward the same target, while a new track's
        //           equal level and target set no movement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // change.setTarget(target_gain);
        // ```
        change.set_target(target_gain);
        // What:     `return CallbackGain { change, target_bits: target_gain.to_bits() };` wraps the
        //           state and remembers the target bits already applied.
        // Why:      The first block then skips a redundant `set_target` call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { change, targetBits: f32ToBits(target_gain) };
        // ```
        return CallbackGain {
            change,
            target_bits: target_gain.to_bits(),
        };
    }

    /// What:
    ///     `pub(crate) fn process_block(&mut self, samples: &mut [f32], volume: f32, target_gain: f32)`
    ///     applies the current gain times `volume` to interleaved `samples`,
    ///     moves the level toward `target_gain` at most one decibel per played second,
    ///     and adopts `target_gain` when it differs from the last one used.
    ///     `samples: &mut [f32]` borrows the callback's output buffer for writing;
    ///     `volume: f32` is the user's volume,
    ///     applied at full strength without any rate limit;
    ///     `target_gain: f32` is the control block's current target value.
    /// Why:
    ///     The audio callback owns one of these and calls this for every played block,
    ///     so a late gain moves smoothly and a volume or duck change takes effect on the next block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processBlock(samples, volume, targetGain) {
    ///   if (f32ToBits(targetGain) !== this.targetBits) {
    ///     this.change.setTarget(targetGain);
    ///     this.targetBits = f32ToBits(targetGain);
    ///   }
    ///   this.change.process(samples, volume);
    /// }
    /// ```
    pub(crate) fn process_block(
        &mut self,
        samples: &mut [f32],
        volume: f32,
        target_gain: f32,
    ) {
        // What:     `if target_gain.to_bits() != self.target_bits` compares the raw float bits without
        //           floating-point equality rules. `!=` is the inequality operator.
        // Why:      The callback polls the atomic target each block and calls `set_target` only when the
        //           worker stored a different gain, so the common settled block pays one comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (f32ToBits(targetGain) !== this.targetBits) { ... }
        // ```
        if target_gain.to_bits() != self.target_bits {
            // What:     `self.change.set_target(target_gain);` gives the shared state the new target,
            //           starting a movement from the current level when it differs.
            // Why:      A late measured gain redirects the level without jumping it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.change.setTarget(targetGain);
            // ```
            self.change.set_target(target_gain);
            // What:     `self.target_bits = target_gain.to_bits();` remembers the applied target.
            // Why:      The next block skips `set_target` until the worker writes another gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.targetBits = f32ToBits(targetGain);
            // ```
            self.target_bits = target_gain.to_bits();
        }
        // What:     `self.change.process(samples, volume);` scales every whole frame by the current
        //           gain times the volume and advances one frame's decibels toward the target.
        // Why:      One call applies the settled or moving level and the immediate volume to this block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.change.process(samples, volume);
        // ```
        self.change.process(samples, volume);
    }

    /// What:
    ///     `pub(crate) fn current_gain(&self) -> f32` reports the linear gain the next played frame uses.
    ///     `&self` borrows read-only;
    ///     `f32` (sibling `f64`) matches the level the audio callback publishes and the gain the engine
    ///     reports.
    /// Why:
    ///     After each processed block the callback stores this into the control block,
    ///     so a rebuilt
    ///     output for the same track starts from the level playback actually reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// currentGain(): number { return this.change.currentGain(); }
    /// ```
    pub(crate) fn current_gain(&self) -> f32 {
        // What:     Return the inner state's current gain narrowed to `f32`.
        // Why:      The control block stores an `f32` gain and the next callback seeds from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.change.currentGain();
        // ```
        return self.change.current_gain();
    }

    /// What:
    ///     `pub(crate) fn target_gain(&self) -> f32` reports the gain the level moves toward or rests at.
    ///     `&self` borrows read-only;
    ///     `f32` (sibling `f64`) matches the gain the worker stored.
    /// Why:
    ///     Host tests check that a late gain reached the target and that a new track replaced the target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// targetGain(): number { return this.change.targetGain(); }
    /// ```
    #[cfg(test)]
    pub(crate) fn target_gain(&self) -> f32 {
        // What:     Return the inner state's current target widened or narrowed to `f32`.
        // Why:      It is the value the worker last stored as the track's normalization gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.change.targetGain();
        // ```
        return self.change.target_gain();
    }
}

/// What:
///     `#[cfg(test)] #[path = "engine_worker_late_gain_tests.rs"] mod tests;` attaches the sibling host tests.
/// Why:
///     Tests stay in a sidecar file,
///     so this module holds production code only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // engine_worker_late_gain.unit.test.ts
/// ```
#[cfg(test)]
#[path = "engine_worker_late_gain_tests.rs"]
mod tests;
