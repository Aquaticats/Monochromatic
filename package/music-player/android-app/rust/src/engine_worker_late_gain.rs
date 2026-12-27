//! The audio callback's gain state while a late measured gain moves the level.
//!
//! What:
//! `CallbackGain` owns one `LateGainChange` from `truepeak-core` and the target bits it already handed to that state.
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
/// and the per-frame multiplier that moves one toward the other.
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

/// Import the ceiling gain an unmeasured track starts at.
/// What:
///     `CEILING` is the linear gain of -1 dBTP,
///     about `0.8912509`.
///     Its siblings in `truepeak-core` are the dB helpers `DBTP_SCALE` and `DB_BASE`;
///     only the ceiling is this module's initial level and target.
/// Why:
///     A fresh control block and an unusable starting gain both hold this level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CEILING } from "truepeak-core";
/// ```
use truepeak_core::CEILING;

/// Import the atomic cells that share one track's gain between threads.
/// What:
///     `AtomicBool` is a thread-safe boolean;
///     `AtomicU32` is a thread-safe 32-bit unsigned integer,
///     used here for the raw bits of a 32-bit float because Rust has no atomic float.
///     `Ordering` names the memory ordering of each load and store.
///     Their siblings `AtomicU64`/`AtomicUsize`/`AtomicI64` are wider or signed and unused here.
/// Why:
///     The worker stores gains and reads the heard flag while the realtime callback publishes the
///     level and marks the track heard,
/// all without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SharedArrayBuffer with Atomics; no lock is taken.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicU32,
    Ordering,
};

/// What:
///     `use crate::engine_worker_volume_ramp::VolumeRamp;` brings in the short app-volume ramp.
///     Its sibling `LateGainChange` moves a track's level slowly;
///     this one moves the slider quickly.
/// Why:
///     the callback applies the app volume itself so the track's level stays the same at every percentage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VolumeRamp } from "./engine_worker_volume_ramp";
/// ```
use crate::engine_worker_volume_ramp::VolumeRamp;

/// What:
///     `pub(crate) struct TrackGain { ... }` holds the shared normalization gain of the loaded track:
///     its target,
///     the level its callback last published,
///     and whether a sample of the track has been heard.
///     Its siblings a reader might expect are three separate fields on `Control`,
///     which cannot be host-tested because that block lives behind Android's cfg;
///     this value keeps the three cells together so host nextest drives the same stores and seeding.
/// Why:
///     A gain that arrives before the track's first sample must become the level it starts at,
///     while a gain after a heard sample moves at most one decibel per second,
///     so the heard state belongs beside the two gain slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackGain = { target: SharedU32; level: SharedU32; heard: SharedBool };
/// ```
pub(crate) struct TrackGain {
    /// What:
    ///     `target_bits: AtomicU32` is the raw bits of the gain the track should reach.
    ///     The sibling `AtomicU64` would waste half the cell,
    ///     and a plain `f32` has no atomic form.
    /// Why:
    ///     The worker stores an arriving measurement here while the callback reads it each block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// target: SharedU32;
    /// ```
    target_bits: AtomicU32,
    /// What:
    ///     `level_bits: AtomicU32` is the raw bits of the level the callback last used or a load published.
    ///     Its sibling `target_bits` holds where the level is going;
    ///     this one holds where playback actually is.
    /// Why:
    ///     A seek rebuild seeds its new callback from this level so the movement continues where the
    ///     heard sound left it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// level: SharedU32;
    /// ```
    level_bits: AtomicU32,
    /// What:
    ///     `level_heard: AtomicBool` is true once this track has played at least one complete frame.
    ///     Its sibling `ended` on `Control` marks the whole track finished;
    ///     this flag marks only whether any sound of the current track was heard.
    /// Why:
    ///     Before the first heard sample a late gain snaps to its value,
    ///     while after it the gain moves slowly,
    ///     and a rebuilt output needs the same answer without a lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heard: SharedBool;
    /// ```
    level_heard: AtomicBool,
}

/// The shared gain stores and the host-testable callback pipeline over one track's gain.
impl TrackGain {
    /// What:
    ///     `pub(crate) fn new() -> TrackGain` builds an unheard track at the ceiling gain in both slots.
    /// Why:
    ///     The control block starts at -1 dBTP before any track loads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): TrackGain {
    ///   return { target: f32ToBits(CEILING), level: f32ToBits(CEILING), heard: false };
    /// }
    /// ```
    pub(crate) fn new() -> TrackGain {
        // What:     `TrackGain { target_bits: AtomicU32::new(CEILING.to_bits()), ... }` constructs the
        //           three atomic cells, each wrapping its initial value.
        // Why:      The ceiling is the unmeasured level and target, and nothing has been heard yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { target: f32ToBits(CEILING), level: f32ToBits(CEILING), heard: false };
        // ```
        return TrackGain {
            target_bits: AtomicU32::new(CEILING.to_bits()),
            level_bits: AtomicU32::new(CEILING.to_bits()),
            level_heard: AtomicBool::new(false),
        };
    }

    /// What:
    ///     `pub(crate) fn norm_gain(&self) -> f32` reads the target gain the callback moves toward.
    ///     `&self` borrows read-only;
    ///     `f32` (sibling `f64`) matches the 32-bit float samples and Kotlin's gain.
    /// Why:
    ///     The callback reads this target each block and a test confirms the stored gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// normGain(): number { return bitsToF32(Atomics.load(this.target, 0)); }
    /// ```
    pub(crate) fn norm_gain(&self) -> f32 {
        // What:     Read the target's raw bits with `Relaxed` ordering and reinterpret them as `f32`.
        // Why:      One scalar gain needs no ordering against other memory; the callback just needs a whole value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bitsToF32(Atomics.load(this.target, 0));
        // ```
        return f32::from_bits(self.target_bits.load(Ordering::Relaxed));
    }

    /// What:
    ///     `pub(crate) fn norm_level(&self) -> f32` reads the level the callback last published.
    ///     `&self` borrows read-only;
    ///     `f32` (sibling `f64`) matches the applied gain.
    /// Why:
    ///     A rebuilt callback starts from this level,
    ///     and a test observes what the heard sound reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// normLevel(): number { return bitsToF32(Atomics.load(this.level, 0)); }
    /// ```
    pub(crate) fn norm_level(&self) -> f32 {
        // What:     Read the level's raw bits with `Relaxed` ordering and reinterpret them as `f32`.
        // Why:      The callback and a seek rebuild only need one whole level value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bitsToF32(Atomics.load(this.level, 0));
        // ```
        return f32::from_bits(self.level_bits.load(Ordering::Relaxed));
    }

    /// What:
    ///     `pub(crate) fn level_heard(&self) -> bool` reports whether a sample of this track has played.
    ///     `&self` borrows read-only.
    /// Why:
    ///     A seek rebuild reads it to keep the slow movement after a heard sample and the immediate start
    ///     before one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// levelHeard(): boolean { return Atomics.load(this.heard, 0) !== 0; }
    /// ```
    pub(crate) fn level_heard(&self) -> bool {
        // What:     Load the boolean with `Acquire` ordering, pairing with the callback's `Release` mark.
        // Why:      A rebuilt output on the worker must see the mark once the sample was heard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Atomics.load(this.heard, 0) !== 0;
        // ```
        return self.level_heard.load(Ordering::Acquire);
    }

    /// What:
    ///     `pub(crate) fn store_normalization_gain(&self, gain: f32)` stores a late gain as the target only.
    ///     `gain: f32` is the measured linear gain the level moves toward at most one decibel per second.
    /// Why:
    ///     Once a sample was heard a late gain must not jump the level,
    ///     so only the target changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeNormalizationGain(gain: number): void { Atomics.store(this.target, 0, f32ToBits(gain)); }
    /// ```
    pub(crate) fn store_normalization_gain(
        &self,
        gain: f32,
    ) {
        // What:     Store the gain's raw bits into the target cell with `Relaxed` ordering.
        // Why:      The callback polls the target each block and starts its limited movement from the level it has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.target, 0, f32ToBits(gain));
        // ```
        self.target_bits.store(gain.to_bits(), Ordering::Relaxed);
    }

    /// What:
    ///     `pub(crate) fn store_track_starting_gain(&self, gain: f32)` makes a new track start unheard at `gain`:
    ///     both level and target become `gain`,
    ///     and the heard flag clears.
    ///     `gain: f32` is the new track's starting gain.
    /// Why:
    ///     The new track begins at its own level at once and must not inherit the previous track's heard state,
    ///     which would make its own first arriving gain slide instead of starting it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeTrackStartingGain(gain: number): void {
    ///   Atomics.store(this.level, 0, f32ToBits(gain));
    ///   Atomics.store(this.target, 0, f32ToBits(gain));
    ///   Atomics.store(this.heard, 0, 0);
    /// }
    /// ```
    pub(crate) fn store_track_starting_gain(
        &self,
        gain: f32,
    ) {
        // What:     Store the starting gain into the level cell so a seek rebuild after this load sees it.
        // Why:      The published level must match the new track before its output starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.level, 0, f32ToBits(gain));
        // ```
        self.level_bits.store(gain.to_bits(), Ordering::Relaxed);
        // What:     Store the starting gain into the target cell too.
        // Why:      Level and target equal means the new callback starts settled with no movement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.target, 0, f32ToBits(gain));
        // ```
        self.target_bits.store(gain.to_bits(), Ordering::Relaxed);
        // What:     Clear the heard flag with `Release` ordering.
        // Why:      A gain arriving before this new track's first sample must snap it to that gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.heard, 0, 0);
        // ```
        self.level_heard.store(false, Ordering::Release);
    }

    /// What:
    ///     `pub(crate) fn publish_level(&self, level: f32)` stores the level the callback's next frame will use.
    ///     `level: f32` is that linear gain.
    /// Why:
    ///     A seek rebuild for the same track seeds its new callback from this level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// publishLevel(level: number): void { Atomics.store(this.level, 0, f32ToBits(level)); }
    /// ```
    pub(crate) fn publish_level(
        &self,
        level: f32,
    ) {
        // What:     Store the level's raw bits with `Relaxed` ordering.
        // Why:      One scalar level needs no ordering against other memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.level, 0, f32ToBits(level));
        // ```
        self.level_bits.store(level.to_bits(), Ordering::Relaxed);
    }

    /// What:
    ///     `pub(crate) fn mark_level_heard(&self)` records that a sample of the loaded track has played.
    /// Why:
    ///     A late gain after this mark moves slowly,
    ///     and a seek rebuild keeps that behavior.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// markLevelHeard(): void { Atomics.store(this.heard, 0, 1); }
    /// ```
    pub(crate) fn mark_level_heard(&self) {
        // What:     Store `true` with `Release` ordering so a rebuild's `Acquire` load sees it.
        // Why:      The heard state must survive the seek that rebuilds the output on another thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.heard, 0, 1);
        // ```
        self.level_heard.store(true, Ordering::Release);
    }

    /// What:
    ///     `pub(crate) fn callback_for_output(&self, sample_rate: u32, channels: u16) -> CallbackGain`
    ///     seeds a callback's gain state from this track's current level,
    ///     target and heard flag.
    ///     `sample_rate` and `channels` describe the new output's frames.
    /// Why:
    ///     A load and a seek both rebuild the output through the same seeding,
    ///     so a rebuilt callback knows both where the heard level was and whether the track has been heard at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// callbackForOutput(sampleRate, channels) {
    ///   return CallbackGain.forOutput(sampleRate, channels, this.normLevel(), this.normGain(), this.levelHeard());
    /// }
    /// ```
    pub(crate) fn callback_for_output(
        &self,
        sample_rate: u32,
        channels: u16,
    ) -> CallbackGain {
        // What:     Return a `CallbackGain` built from the published level, target and heard flag.
        // Why:      One seeding path keeps the rebuilt callback and the heard state in agreement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return CallbackGain.forOutput(sample_rate, channels, this.normLevel(), this.normGain(), this.levelHeard());
        // ```
        return CallbackGain::for_output(
            sample_rate,
            channels,
            self.norm_level(),
            self.norm_gain(),
            self.level_heard(),
        );
    }

    /// What:
    ///     `pub(crate) fn process_block(&self, gain_state: &mut CallbackGain, samples: &mut [f32], volume: f32)`
    ///     applies the track's current target to one played block through `gain_state`,
    ///     publishes the level the next frame will use,
    ///     and marks the track heard once a whole frame played.
    ///     `samples: &mut [f32]` is the callback's output buffer;
    ///     `volume: f32` is the user's volume applied without a rate limit.
    /// Why:
    ///     The realtime callback runs this one host-tested path,
    ///     so a snap before the first sample,
    ///     the slow late movement and the heard mark cannot drift apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processBlock(gainState, samples, volume) {
    ///   gainState.processBlock(samples, volume, this.normGain());
    ///   this.publishLevel(gainState.currentGain());
    ///   if (gainState.hasHeard()) this.markLevelHeard();
    /// }
    /// ```
    pub(crate) fn process_block(
        &self,
        gain_state: &mut CallbackGain,
        samples: &mut [f32],
        volume: f32,
    ) {
        // What:     `let target_gain = self.norm_gain();` reads the current target gain atomically.
        // Why:      A late measurement updates this target and the callback's gain state moves toward it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const targetGain = this.normGain();
        // ```
        let target_gain = self.norm_gain();
        // What:     `gain_state.process_block(samples, volume, target_gain);` scales the played frames and
        //           snaps or moves the level according to whether a sample was heard.
        // Why:      One call applies the level and the immediate volume to this block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // gainState.processBlock(samples, volume, targetGain);
        // ```
        gain_state.process_block(samples, volume, target_gain);
        // What:     `self.publish_level(gain_state.current_gain());` stores the level the next frame will use.
        // Why:      A seek rebuild seeds its new callback from this value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.publishLevel(gainState.currentGain());
        // ```
        self.publish_level(gain_state.current_gain());
        // What:     `if gain_state.has_heard()` tests whether any complete frame has now played.
        // Why:      Only after a heard sample may a late gain move slowly rather than snap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (gainState.hasHeard()) { ... }
        // ```
        if gain_state.has_heard() {
            // What:     `self.mark_level_heard();` records the heard state in the shared cell.
            // Why:      A rebuilt output after a seek reads this mark and continues the slow movement.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.markLevelHeard();
            // ```
            self.mark_level_heard();
        }
    }
}

/// What:
///     `pub(crate) struct CallbackGain { ... }` is the audio callback's owned gain state for one output stream.
///     It holds the shared `LateGainChange` plus the target bits last given to it,
///     so an unchanged target costs no call,
///     the stream's sample rate and channels for a snap before the first sample,
///     and whether a complete frame has played.
///     Its sibling a reader might expect is a bare `LateGainChange` alone;
///     the remembered target bits stop the callback from recomputing the step factor on every block,
///     and the other fields let it know whether a late gain is the track's start or a mid-song change.
/// Why:
///     The realtime callback reads the control block's target atomic and passes it here;
///     this value keeps no lock,
///     allocates nothing,
///     and logs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallbackGain = { change: LateGainChange; targetBits: number; sampleRate: number; channels: number; heard: boolean };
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
    /// What:
    ///     `sample_rate: u32` is the stream's frames per second.
    ///     The sibling `u16` is too narrow at 192000 and `u64` is needless;
    ///     `u32` matches `AudioSpec::rate`.
    /// Why:
    ///     Snapping an unheard track to its target rebuilds the movement state at this rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number;
    /// ```
    sample_rate: u32,
    /// What:
    ///     `channels: u16` is the stream's interleaved channel count.
    ///     The sibling `usize` would invite width confusion and `u8` caps too low;
    ///     `u16` matches `AudioSpec::channels`.
    /// Why:
    ///     Snapping an unheard track rebuilds the movement state with this frame width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    channels: u16,
    /// What:
    ///     `heard: bool` is true once this output played a complete frame of the loaded track.
    ///     Its sibling a plain counter would cost an atomic or extra field for one bit;
    ///     a boolean answers the only question the callback asks.
    /// Why:
    ///     Before the first heard sample a late gain snaps to its value,
    ///     and after it the level moves slowly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heard: boolean;
    /// ```
    heard: bool,
    /// What:
    ///     `volume_ramp: VolumeRamp` is the app-volume multiplier applied to this output.
    ///     Its sibling `change` is the slow per-track level and stays independent of it.
    /// Why:
    ///     the slider is heard on the next block and never changes a track's measured level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// volumeRamp: VolumeRamp;
    /// ```
    volume_ramp: VolumeRamp,
}

/// The gain operations the audio callback runs for one output stream.
impl CallbackGain {
    /// What:
    ///     `pub(crate) fn for_output(sample_rate: u32, channels: u16, current_level: f32, target_gain: f32, heard: bool) -> CallbackGain`
    ///     builds the state for a fresh output stream:
    ///     a new track's starting gain,
    ///     or a rebuilt output for the same track at its current level and target.
    ///     `sample_rate` and `channels` describe the frames of this stream;
    ///     `current_level` is the linear gain the first frame uses;
    ///     `target_gain` is the gain the level moves toward;
    ///     `heard` says whether any sample of the track has already played.
    ///     `f32` here (siblings `f64` and `u32`) matches the control block's stored gain bits and the sample width.
    /// Why:
    ///     `reconfigure_output` seeds every new callback from the control block's published level,
    ///     target and heard flag:
    ///     a new load stores both gains as its starting gain and clears heard,
    ///     while a seek leaves a movement or an unseen start in progress,
    ///     so its rebuilt output resumes at the saved level or snaps to the gain it never heard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static forOutput(sampleRate, channels, currentLevel, targetGain, heard) {
    ///   const change = LateGainChange.new(sampleRate, channels, currentLevel);
    ///   change.setTarget(targetGain);
    ///   return { change, targetBits: f32ToBits(targetGain), sampleRate, channels, heard };
    /// }
    /// ```
    pub(crate) fn for_output(
        sample_rate: u32,
        channels: u16,
        current_level: f32,
        target_gain: f32,
        heard: bool,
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
        // What:     `return CallbackGain { change, target_bits: target_gain.to_bits(), ... };` wraps the
        //           state and remembers the target bits already applied, the stream shape and heard flag.
        // Why:      The first block then skips a redundant `set_target` call, can snap an unheard gain at the
        //           right frame width, and knows whether the level may move slowly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { change, targetBits: f32ToBits(target_gain), sampleRate, channels, heard };
        // ```
        return CallbackGain {
            change,
            target_bits: target_gain.to_bits(),
            sample_rate,
            channels,
            heard,
            volume_ramp: VolumeRamp::new(sample_rate, 1.0),
        };
    }

    /// What:
    ///     `pub(crate) fn seed_volume(&mut self, volume: f32)` starts a rebuilt output at the volume the control
    ///     block holds now.
    /// Why:
    ///     a load or seek rebuilds the callback and its first sample already carries the kept app volume.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seedVolume(volume: number): void { this.volumeRamp.seed(volume); }
    /// ```
    pub(crate) fn seed_volume(
        &mut self,
        volume: f32,
    ) {
        // What:     seed the ramp settled at the control block's volume.
        // Why:      no frame of the rebuilt output has played, so it must not slide from a default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.volumeRamp.seed(volume);
        // ```
        self.volume_ramp.seed(volume);
    }

    /// What:
    ///     `pub(crate) fn process_block(&mut self, samples: &mut [f32], volume: f32, target_gain: f32)`
    ///     applies the current gain times `volume` to interleaved `samples`,
    ///     snaps the level to `target_gain` when no sample of the track has been heard yet,
    ///     otherwise moves the level toward `target_gain` at most one decibel per played second,
    ///     and adopts `target_gain` when it differs from the last one used.
    ///     `samples: &mut [f32]` borrows the callback's output buffer for writing;
    ///     `volume: f32` is the control block's current app volume,
    ///     snapped before the first heard sample and moved over the short de-click ramp after it;
    ///     `target_gain: f32` is the control block's current track-level target.
    /// Why:
    ///     The audio callback owns one of these and calls this for every played block,
    ///     so a gain that arrived before the first sample is the track's starting level,
    ///     a late gain moves smoothly,
    ///     and a volume or duck change takes effect on the next block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processBlock(samples, volume, targetGain) {
    ///   if (!this.heard) {
    ///     this.change.startTrack(this.sampleRate, this.channels, targetGain);
    ///     this.targetBits = f32ToBits(targetGain);
    ///   } else if (f32ToBits(targetGain) !== this.targetBits) {
    ///     this.change.setTarget(targetGain);
    ///     this.targetBits = f32ToBits(targetGain);
    ///   }
    ///   this.volumeRamp.setTarget(volume, !this.heard);
    ///   this.change.process(samples, 1.0);
    ///   this.volumeRamp.apply(samples, this.channels);
    ///   if (this.channels !== 0 && samples.length >= this.channels) this.heard = true;
    /// }
    /// ```
    pub(crate) fn process_block(
        &mut self,
        samples: &mut [f32],
        volume: f32,
        target_gain: f32,
    ) {
        // What:     `if !self.heard` tests whether no complete frame of this track has played yet.
        // Why:      A gain arriving before the first heard sample must be the level the track starts at,
        //           not a slide from the ceiling gain nobody heard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.heard) { ... }
        // ```
        if !self.heard {
            // What:     `self.change.start_track(self.sample_rate, self.channels, target_gain);` resets
            //           `LateGainChange` to settle exactly at the current target.
            // Why:      The first played frame must already carry the arrived gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.change.startTrack(this.sampleRate, this.channels, targetGain);
            // ```
            self.change
                .start_track(self.sample_rate, self.channels, target_gain);
            // What:     `self.target_bits = target_gain.to_bits();` remembers the target already applied.
            // Why:      Once the track is heard, the next block compares against this stored value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.targetBits = f32ToBits(targetGain);
            // ```
            self.target_bits = target_gain.to_bits();
        } else if target_gain.to_bits() != self.target_bits {
            // What:     `else if target_gain.to_bits() != self.target_bits` runs only after a heard sample and
            //           compares raw float bits without floating-point equality rules.
            // Why:      A late measured gain after sound was heard redirects the level without jumping it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else if (f32ToBits(targetGain) !== this.targetBits) { ... }
            // ```
            // What:     `self.change.set_target(target_gain);` gives the shared state the new target,
            //           starting a movement from the current level when it differs.
            // Why:      A late measured gain moves toward the target at the limited rate.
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
        // What:     Aim the volume ramp at this block's control volume, apply only the track's own
        //           level, then multiply by the app volume.
        // Why:      The first sample after a start carries the kept volume, a later change ramps only
        //           long enough not to click, 100% multiplies by exactly one and 0% writes positive zeros.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.volumeRamp.setTarget(volume, !this.heard);
        // this.change.process(samples, 1.0);
        // this.volumeRamp.apply(samples, this.channels);
        // ```
        self.volume_ramp.set_target(volume, !self.heard);
        self.change.process(samples, 1.0);
        self.volume_ramp.apply(samples, self.channels);
        // What:     `if self.channels != 0 && samples.len() >= usize::from(self.channels)` tests whether the
        //           block held at least one whole frame; `usize::from` widens the channel count for the comparison.
        // Why:      Only a played frame counts as heard; a paused or underrun empty block leaves the track unheard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.channels !== 0 && samples.length >= this.channels) this.heard = true;
        // ```
        if self.channels != 0 && samples.len() >= usize::from(self.channels) {
            // What:     `self.heard = true;` marks that at least one complete frame has been heard.
            // Why:      Later gains must move slowly rather than snap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.heard = true;
            // ```
            self.heard = true;
        }
    }

    /// What:
    ///     `pub(crate) fn has_heard(&self) -> bool` reports whether this output has played a complete frame.
    ///     `&self` borrows read-only.
    /// Why:
    ///     The shared track gain reads this after each block to remember the heard state across a seek rebuild.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasHeard(): boolean { return this.heard; }
    /// ```
    pub(crate) fn has_heard(&self) -> bool {
        // What:     Return the callback's own heard boolean.
        // Why:      A rebuild reads the shared copy that this value updates through.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.heard;
        // ```
        return self.heard;
    }

    /// What:
    ///     `pub(crate) fn current_gain(&self) -> f32` reports the linear gain the next played frame uses.
    ///     `&self` borrows read-only;
    ///     `f32` (sibling `f64`) matches the level the audio callback publishes and the gain the engine reports.
    /// Why:
    ///     After each processed block the callback stores this into the control block,
    ///     so a rebuilt output for the same track starts from the level playback actually reached.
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
