//! The write end of the sample ring and everything it needs to feed it:
//! the loaded format,
//! the samples not yet written,
//! whether the track plays,
//! the next song when it was staged behind the audible one,
//! and the slow change of the level.
//!
//! What:
//! `RingProducer` owns the ring's producer end,
//! the format (`AudioSpec`),
//! the carryover samples (`pending`,
//! `pending_pos`),
//! the play gate,
//! the staged next song as an opaque `u64` ticket,
//! and the `LateGainChange` of `truepeak-core`.
//! Why:
//! These pieces are one part that writes decoded samples into the ring;
//! it names no file,
//! no list and no song,
//! so the sound engine crate owns it and the desktop player drives it
//! (`doc/planning/music-player-desktop-the-sound-on-a-thread-of-its-own.md`,
//! section "Whether the sound engine could be a package of its own").

/// What:
///      `use std::sync::{Arc, Mutex};` brings the shared reference counter and the lock that guards an optional value.
///  `Arc` lets the player and the output share one home for the ring's read end;
///  `Mutex` guards the read end while a stream is closed or opened.
///  Their siblings `Rc` and `RefCell` stay on one thread and would not cross to the audio thread.
/// Why:
///       `new_ring` hands the read end home to the player's `OutputKeeper`,
///  which shares it with the output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: object references are shared; no lock needed.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///      `use ringbuf::traits::{Observer, Producer, Split};` brings the ring methods into scope.
///  `Split` cuts a ring into write and read ends,
///  `Producer` gives `push_slice`,
///  and `Observer` gives `occupied_len`.
///  A trait's methods are callable only when the trait is in scope.
/// Why:
///       This part makes the ring and pushes samples into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: methods live on the object.
/// ```
use ringbuf::traits::{
    Observer,
    Producer,
    Split,
};
/// What:
///      `use ringbuf::{HeapProd, HeapRb};` brings the heap ring and its write end.
///  `HeapRb<f32>` is a lock-free queue of fixed size;
///  `HeapProd<f32>` is its write half.
///  Their siblings `HeapCons<f32>` (the read half) and `LocalRb` (one thread) are not held here.
/// Why:
///       The producer writes samples the output callback reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a fixed-size lock-free Float32Array queue and its writer
/// ```
use ringbuf::{
    HeapProd,
    HeapRb,
};
/// What:
///     `use sound_output_recovery::RingHome;` brings the place the ring's read end goes home to.
/// Why:
///     `new_ring` returns that home for the player's keeper to store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RingHome } from "sound-output-recovery";
/// ```
use sound_output_recovery::RingHome;

/// What:
///     `use truepeak_core::{CEILING, LateGainChange};` brings the ceiling gain and the slow level-change state.
/// Why:
///     This part owns the level movement and starts a fresh one at the ceiling gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CEILING, LateGainChange } from "truepeak-core";
/// ```
use truepeak_core::{
    CEILING,
    LateGainChange,
};

/// What:
///     `use crate::audio_spec::AudioSpec;` brings the format of a decoded stream from this crate.
/// Why:
///     The part keeps the loaded format for the ring,
///     the clock and the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioSpec } from "./audio_spec";
/// ```
use crate::audio_spec::AudioSpec;
/// What:
///     `use crate::playback_clock::{PlaybackClock, frames_of_samples};` brings the audible frame counter and the sample-to-frame conversion.
/// Why:
///     `record_pushed` counts the frames this part just wrote into the ring,
///     and the ring counts samples while the clock counts frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaybackClock } from "./playback_clock";
/// ```
use crate::playback_clock::{
    PlaybackClock,
    frames_of_samples,
};
/// What:
///     `use crate::playback_math::process_sample;` brings the per-sample clamp.
/// Why:
///     Every pushed sample is clamped at unit gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processSample } from "./playback_math";
/// ```
use crate::playback_math::process_sample;
/// What:
///     `use crate::ring_producer_records::{AudibleNext, RingPush, StagedSong};` brings the plain records.
/// Why:
///     The part keeps one staged record and returns the other two by value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudibleNext, RingPush, StagedSong } from "./ring_producer_records";
/// ```
use crate::ring_producer_records::{
    AudibleNext,
    RingPush,
    StagedSong,
};

/// What:
///     `pub struct RingProducer` is the write end of the sample ring with its format,
///     carryover,
///     play gate,
///     staged next song and level movement.
/// Why:
///     One value holds the part that writes samples into the ring;
///     the player calls it on its own thread and reads plain values back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RingProducer {
///   producer: RingWriter | null = null;
///   spec: AudioSpec | null = null;
///   playing = false;
///   gainChange = new LateGainChange(0, 0, CEILING);
///   staged: StagedSong | null = null;
///   pending: number[] = [];
///   pendingPos = 0;
/// }
/// ```
pub struct RingProducer {
    /// What:
    ///     `producer: Option<HeapProd<f32>>` is the ring's write end,
    ///     or none while no stream is open.
    /// Why:
    ///     Samples go only where an output's ring exists.
    producer: Option<HeapProd<f32>>,
    /// What:
    ///     `spec: Option<AudioSpec>` is the loaded track's format,
    ///     or none with no track.
    /// Why:
    ///     Ring capacity,
    ///     frame counts and the player's seek bar need it.
    pub(crate) spec: Option<AudioSpec>,
    /// What:
    ///     `playing: bool` is whether the player is feeding sound.
    /// Why:
    ///     The play/pause gate of the sound path.
    playing: bool,
    /// What:
    ///     `gain_change: LateGainChange` is the running level and its slow movement toward the measured gain.
    /// Why:
    ///     A late measured gain moves by at most one decibel per second.
    gain_change: LateGainChange,
    /// What:
    ///     `app_volume: AppVolumeStage` is the app's own volume gain and its short ramp.
    /// Why:
    ///     Settings' slider scales the samples after the song's level and clamp.
    pub(crate) app_volume: crate::app_volume_stage::AppVolumeStage,
    /// What:
    ///     `staged: Option<StagedSong>` is the next song opened behind the audible one,
    ///     if any.
    /// Why:
    ///     A same-format next song plays on in the same ring with no gap.
    staged: Option<StagedSong>,
    /// What:
    ///     `pending: Vec<f32>` is the gained samples a full ring did not take yet.
    /// Why:
    ///     They are pushed next turn instead of being dropped or decoded again.
    pending: Vec<f32>,
    /// What:
    ///     `pending_pos: usize` is how many of `pending` are already in the ring.
    /// Why:
    ///     The next push resumes at the first unpushed sample.
    pending_pos: usize,
}

/// Starting a part and reading or storing its simple state.
impl RingProducer {
    /// What:
    ///     `pub fn new() -> RingProducer` builds a part with no ring,
    ///     no track and no sound.
    /// Why:
    ///     The player starts with nothing loaded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): RingProducer { return new RingProducer(); }
    /// ```
    pub fn new() -> RingProducer {
        return RingProducer {
            producer: None,
            spec: None,
            playing: false,
            gain_change: LateGainChange::new(0, 0, CEILING),
            app_volume: crate::app_volume_stage::AppVolumeStage::new(),
            staged: None,
            pending: Vec::new(),
            pending_pos: 0,
        };
    }

    /// What:
    ///     `pub fn is_playing(&self) -> bool` reports whether the part may feed samples.
    /// Why:
    ///     The player mirrors the play/pause button and the keeper asks before opening an output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isPlaying(): boolean { return this.playing; }
    /// ```
    pub fn is_playing(&self) -> bool {
        return self.playing;
    }

    /// What:
    ///     `pub fn set_playing(&mut self, on: bool)` sets the play/pause gate.
    /// Why:
    ///     Play and pause,
    ///     a pulled-out plug and a restore all set it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPlaying(on: boolean): void { this.playing = on; }
    /// ```
    pub fn set_playing(
        &mut self,
        on: bool,
    ) {
        self.playing = on;
    }

    /// What:
    ///     `pub fn spec(&self) -> Option<AudioSpec>` reports the loaded track's format.
    /// Why:
    ///     The player's duration,
    ///     seek and frame math read it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec | null { return this.spec; }
    /// ```
    pub fn spec(&self) -> Option<AudioSpec> {
        return self.spec;
    }

    /// What:
    ///     `pub fn set_spec(&mut self, spec: AudioSpec)` stores the loaded track's format.
    /// Why:
    ///     Loading a track and staging the next one set it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setSpec(spec: AudioSpec): void { this.spec = spec; }
    /// ```
    pub fn set_spec(
        &mut self,
        spec: AudioSpec,
    ) {
        self.spec = Some(spec);
    }

    /// What:
    ///     `pub fn clear_track(&mut self)` forgets the format,
    ///     staged song,
    ///     ring and carryover.
    /// Why:
    ///     Unloading a track drops its decoder,
    ///     its ring and its queued samples together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearTrack(): void { this.spec = null; this.staged = null; this.producer = null; this.pending = []; this.pendingPos = 0; }
    /// ```
    pub fn clear_track(&mut self) {
        self.spec = None;
        self.staged = None;
        self.producer = None;
        self.pending.clear();
        self.pending_pos = 0;
    }

    /// What:
    ///     `pub fn clear_staged(&mut self)` forgets a staged next song and keeps the rest.
    /// Why:
    ///     Loading a track rebuilds the output,
    ///     so whatever waited behind the old one is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearStaged(): void { this.staged = null; }
    /// ```
    pub fn clear_staged(&mut self) {
        self.staged = None;
    }

    /// What:
    ///     `pub fn clear_pending(&mut self)` drops the carryover samples.
    /// Why:
    ///     A seek and a load discard decoded samples that belong to the old place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearPending(): void { this.pending = []; this.pendingPos = 0; }
    /// ```
    pub fn clear_pending(&mut self) {
        self.pending.clear();
        self.pending_pos = 0;
    }

    /// What:
    ///     `pub fn new_ring(&mut self, capacity_samples: usize) -> RingHome` makes an empty ring of the given
    ///     capacity in samples,
    ///     keeps its write end here and returns the read end's home.
    ///  `capacity_samples` belongs to the caller:
    ///  the desktop player asks for one second of the format and Android for its floor too.
    ///  `RingHome` is the shared place the player's keeper stores for the next output.
    /// Why:
    ///     A load,
    ///     a seek and an attached output all rebuild the ring the same way,
    ///     while only the caller knows which size its player needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// newRing(capacitySamples: number): RingHome {
    ///   const [producer, consumer] = split(new HeapRb(capacitySamples));
    ///   this.producer = producer;
    ///   return { consumer };
    /// }
    /// ```
    pub fn new_ring(
        &mut self,
        capacity_samples: usize,
    ) -> RingHome {
        // What:     `HeapRb::<f32>::new(capacity_samples).split()` builds the ring and
        //           cuts it into write and read ends.
        //           `split()` is the trait method imported above.
        // Why:      The write end stays here and the read end goes home for the output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [producer, consumer] = split(new HeapRb(capacitySamples));
        // ```
        let (producer, consumer) = HeapRb::<f32>::new(capacity_samples).split();
        // What:     `Some(producer)` wraps the write end; the field now holds it.
        // Why:      Samples go here until the ring is replaced or dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.producer = producer;
        // ```
        self.producer = Some(producer);
        // What:     `Arc::new(Mutex::new(Some(consumer)))` shares the read end behind a lock as the keeper's `RingHome`.
        //           `Some(...)` keeps the read end until an output takes it.
        // Why:      An output lends it and returns it when it closes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { consumer };
        // ```
        return Arc::new(Mutex::new(Some(consumer)));
    }

    /// What:
    ///     `pub fn set_producer(&mut self, producer: Option<HeapProd<f32>>)` stores or drops the write end.
    /// Why:
    ///     Tests install a ring of their own and the keeper drops the write end when no opener is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setProducer(producer: RingWriter | null): void { this.producer = producer; }
    /// ```
    pub fn set_producer(
        &mut self,
        producer: Option<HeapProd<f32>>,
    ) {
        self.producer = producer;
    }

    /// What:
    ///     `pub fn drop_producer(&mut self)` drops the write end and keeps everything else.
    /// Why:
    ///     No opener is known,
    ///     so an output opened later gets no ring.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dropProducer(): void { this.producer = null; }
    /// ```
    pub fn drop_producer(&mut self) {
        self.producer = None;
    }

    /// What:
    ///     `pub fn has_producer(&self) -> bool` says whether the write end is held.
    /// Why:
    ///     The player pumps only with a ring and reports whether it can.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasProducer(): boolean { return this.producer !== null; }
    /// ```
    pub fn has_producer(&self) -> bool {
        return self.producer.is_some();
    }

    /// What:
    ///     `pub fn pending_len(&self) -> usize` is the length of the carryover chunk.
    /// Why:
    ///     Tests check that a full ring leaves the tail waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingLen(): number { return this.pending.length; }
    /// ```
    pub fn pending_len(&self) -> usize {
        return self.pending.len();
    }

    /// What:
    ///     `pub fn pending_pos(&self) -> usize` is the cursor into the carryover chunk.
    /// Why:
    ///     Tests check that a seek leaves the carryover untouched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingPos(): number { return this.pendingPos; }
    /// ```
    pub fn pending_pos(&self) -> usize {
        return self.pending_pos;
    }

    /// What:
    ///     `pub fn queued_frames(&self) -> u64` counts frames pushed that the output has not taken yet.
    /// Why:
    ///     The audible position is pushed minus queued,
    ///     and the player's clock subtracts it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queuedFrames(): number {
    ///   const channels = this.spec?.channels ?? 0;
    ///   return framesOfSamples(this.producer?.occupiedLen() ?? 0, channels);
    /// }
    /// ```
    pub fn queued_frames(&self) -> u64 {
        // What:     `match self.spec { Some(spec) => spec.channels, None => 0 }` reads the channel count.
        // Why:      Frames are samples divided by channels.
        let channels: u16 = match self.spec {
            Some(spec) => spec.channels,
            None => 0,
        };
        // What:     `match self.producer.as_ref() { Some(producer) => producer.occupied_len(), None => 0 }`
        //           reads how many samples wait, with no lock, from the write end.
        // Why:      The read end belongs to the output callback and is never locked here.
        let queued_samples: usize = match self.producer.as_ref() {
            Some(producer) => producer.occupied_len(),
            None => 0,
        };
        // What:     The tail expression hands the whole-frame count to the caller.
        // Why:      The clock and the audible position are counted in frames.
        return frames_of_samples(queued_samples, channels);
    }

    /// What:
    ///     `pub fn pending_unpushed_frames(&self) -> u64` counts whole frames in the carryover not yet pushed.
    /// Why:
    ///     A seek discards the carryover and must rewind the level by those unheard frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingUnpushedFrames(): number {
    ///   const channels = this.spec?.channels ?? 0;
    ///   return framesOfSamples(this.pending.length - this.pendingPos, channels);
    /// }
    /// ```
    pub fn pending_unpushed_frames(&self) -> u64 {
        // What:     `match self.spec` reads the channel count, as in `queued_frames`.
        // Why:      The carryover is counted in whole frames too.
        let channels: u16 = match self.spec {
            Some(spec) => spec.channels,
            None => 0,
        };
        // What:     `self.pending.len().saturating_sub(self.pending_pos)` is the unpushed sample tail,
        //           never below zero.
        // Why:      The pushed prefix was already heard or is in the ring.
        let remaining_samples: usize = self.pending.len().saturating_sub(self.pending_pos);
        // What:     The tail expression converts the tail to frames.
        // Why:      The caller adds it to the ring's queued frames.
        return frames_of_samples(remaining_samples, channels);
    }

    /// What:
    ///     `pub fn unheard_frames(&self) -> u64` counts frames already gained and buffered that nobody heard yet.
    /// Why:
    ///     A seek discards both buffers and rewinds the level by their sum.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unheardFrames(): number { return this.queuedFrames() + this.pendingUnpushedFrames(); }
    /// ```
    pub fn unheard_frames(&self) -> u64 {
        return self.queued_frames() + self.pending_unpushed_frames();
    }

    /// What:
    ///     `pub fn record_pushed(&mut self, samples_pushed: usize, clock: &mut PlaybackClock)`
    ///     counts the samples just written as frames in the clock.
    /// Why:
    ///     The clock's audible position is pushed frames minus still-queued frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordPushed(samplesPushed: number, clock: PlaybackClock): void {
    ///   clock.recordPushed(framesOfSamples(samplesPushed, this.spec?.channels ?? 0));
    /// }
    /// ```
    pub fn record_pushed(
        &mut self,
        samples_pushed: usize,
        clock: &mut PlaybackClock,
    ) {
        // What:     `match self.spec` reads the channel count.
        // Why:      The frame count depends on it.
        let channels: u16 = match self.spec {
            Some(spec) => spec.channels,
            None => 0,
        };
        // What:     `frames_of_samples` turns the accepted samples into frames and the clock adds them.
        // Why:      The audible position follows the output's consumption.
        clock.record_pushed(frames_of_samples(samples_pushed, channels));
    }
}

/// Pushing samples into the ring.
impl RingProducer {
    /// What:
    ///     `pub fn has_pending(&self) -> bool` says the carryover still holds unpushed samples.
    /// Why:
    ///     The player pushes the carryover before decoding a fresh chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasPending(): boolean { return this.pendingPos < this.pending.length; }
    /// ```
    pub fn has_pending(&self) -> bool {
        return self.pending_pos < self.pending.len();
    }

    /// What:
    ///     `pub fn push_pending(&mut self) -> RingPush` pushes the carryover tail into the ring.
    /// Why:
    ///     A full ring left samples waiting to be finished before new decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pushPending(): RingPush {
    ///   if (this.pendingPos >= this.pending.length || !this.producer) return { pushedSamples: 0, ringIsFull: false };
    ///   const pushed = this.producer.pushSlice(this.pending.slice(this.pendingPos));
    ///   this.pendingPos += pushed;
    ///   const full = this.pendingPos < this.pending.length;
    ///   if (!full) { this.pending = []; this.pendingPos = 0; }
    ///   return { pushedSamples: pushed, ringIsFull: full };
    /// }
    /// ```
    pub fn push_pending(&mut self) -> RingPush {
        // What:     `RingPush { pushed_samples: 0, ring_is_full: false }` is the empty answer.
        // Why:      Nothing to push or no ring gives the same plain answer.
        let mut push: RingPush = RingPush {
            pushed_samples: 0,
            ring_is_full: false,
        };
        // `if self.pending_pos >= self.pending.len()` leaves with the empty answer when nothing waits.
        if self.pending_pos >= self.pending.len() {
            return push;
        }
        // What:     `let Some(producer) = self.producer.as_mut() else { return push; }` borrows the write end
        //           mutably, or returns the empty answer.
        // Why:      Without a ring there is nowhere to push.
        let Some(producer) = self.producer.as_mut() else {
            return push;
        };
        // What:     `producer.push_slice(&self.pending[self.pending_pos..])` copies as many samples as fit
        //           and returns how many it took; `[a..]` slices from `a` to the end.
        // Why:      The ring is lock-free and allocates nothing here.
        let pushed: usize = producer.push_slice(&self.pending[self.pending_pos..]);
        // `self.pending_pos += pushed;` advances the cursor by the accepted count.
        self.pending_pos += pushed;
        // What:     `if self.pending_pos < self.pending.len()` says samples still wait.
        // Why:      The ring filled up mid-carryover and the player clears its heard-first sign.
        if self.pending_pos < self.pending.len() {
            push.ring_is_full = true;
        } else {
            // `self.pending.clear(); self.pending_pos = 0;` frees the finished carryover.
            self.pending.clear();
            self.pending_pos = 0;
        }
        // What:     Stores the accepted count in the answer.
        // Why:      The player counts those frames as pushed.
        push.pushed_samples = pushed;
        // The answer returned by value to the caller on the same thread.
        return push;
    }

    /// What:
    ///     `pub fn level_chunk(&mut self, chunk: &mut [f32])` applies the running level movement
    ///     and the hard clamp to a decoded chunk in place.
    /// Why:
    ///     The desktop player levels each chunk here before `push_chunk`;
    ///     Android applies its late gain in the audio callback instead,
    ///     so it calls `push_chunk` alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// levelChunk(chunk: number[]): void {
    ///   this.gainChange.process(chunk, 1.0);
    ///   for (let i = 0; i < chunk.length; i++) chunk[i] = processSample(chunk[i], 1.0);
    /// }
    /// ```
    pub fn level_chunk(
        &mut self,
        chunk: &mut [f32],
    ) {
        // What:     `self.gain_change.process(chunk, 1.0)` scales every whole frame by the running level,
        //           moving it at most one decibel per second, at unit user volume.
        // Why:      The late measured gain applies before the chunk reaches the ring.
        self.gain_change.process(chunk, 1.0);
        // What:     `for sample in chunk.iter_mut() { *sample = process_sample(*sample, 1.0); }` clamps each sample.
        // Why:      The hard clamp against measurement error stays in this crate's tested helper.
        for sample in chunk.iter_mut() {
            *sample = process_sample(*sample, 1.0);
        }
        // What:     `let channels = ...` reads the loaded format's channel count, or zero with no track.
        // Why:      The app-volume stage advances its short ramp once per whole frame.
        let channels: u16 = match self.spec {
            Some(spec) => spec.channels,
            None => 0,
        };
        self.app_volume.apply(chunk, channels);
    }

    /// What:
    ///     `pub fn push_chunk(&mut self, chunk: Vec<f32>) -> RingPush` pushes a chunk into the ring as it is,
    ///     keeping the tail a full ring did not take as the carryover.
    /// Why:
    ///     Both players write decoded samples through this one push;
    ///     the desktop player levels the chunk first and Android levels it in its callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pushChunk(chunk: number[]): RingPush {
    ///   if (!this.producer) return { pushedSamples: 0, ringIsFull: false };
    ///   const pushed = this.producer.pushSlice(chunk);
    ///   const full = pushed < chunk.length;
    ///   if (full) { this.pending = chunk; this.pendingPos = pushed; }
    ///   return { pushedSamples: pushed, ringIsFull: full };
    /// }
    /// ```
    pub fn push_chunk(
        &mut self,
        chunk: Vec<f32>,
    ) -> RingPush {
        // What:     `RingPush { pushed_samples: 0, ring_is_full: false }` is the empty answer.
        // Why:      With no ring the chunk is dropped and nothing is counted.
        let mut push: RingPush = RingPush {
            pushed_samples: 0,
            ring_is_full: false,
        };
        // `if self.producer.is_none()` leaves with the empty answer.
        if self.producer.is_none() {
            return push;
        }
        // What:     `producer.push_slice(&chunk)` copies as many samples as the ring has room for.
        // Why:      This is the write into the ring the output callback reads.
        let pushed: usize = match self.producer.as_mut() {
            Some(producer) => producer.push_slice(&chunk),
            None => 0,
        };
        // What:     `if pushed < chunk.len()` means the ring filled up mid-chunk.
        // Why:      The tail is kept as the carryover for the next push.
        if pushed < chunk.len() {
            push.ring_is_full = true;
            // What:     `self.pending = chunk;` moves the whole chunk into the carryover field.
            // Why:      The next push resumes from `pending_pos`.
            self.pending = chunk;
            // What:     `self.pending_pos = pushed;` starts the cursor at the first unpushed sample.
            // Why:      Samples already in the ring must not be pushed twice.
            self.pending_pos = pushed;
        }
        // What:     Stores the accepted count in the answer.
        // Why:      The player counts those frames as pushed.
        push.pushed_samples = pushed;
        // The answer returned by value to the caller on the same thread.
        return push;
    }
}

/// The level movement the part owns,
/// and the staged next song.
impl RingProducer {
    /// What:
    ///     `pub fn start_track(&mut self, rate: u32, channels: u16, gain: f32)` begins a track at its own level.
    ///  `rate` and `channels` are the track's sample rate and channel count.
    /// Why:
    ///     A new track plays at its measured gain at once,
    ///     even while the previous one was still moving.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startTrack(rate: number, channels: number, gain: number): void {
    ///   this.gainChange.startTrack(rate, channels, gain);
    /// }
    /// ```
    pub fn start_track(
        &mut self,
        rate: u32,
        channels: u16,
        gain: f32,
    ) {
        self.gain_change.start_track(rate, channels, gain);
        // What:     `self.app_volume.start_track();` lands the app volume on its kept target for this track's first sample.
        // Why:      The app's own volume holds from the first sound after a start.
        self.app_volume.start_track();
    }

    /// What:
    ///     `pub fn set_measured_gain(&mut self, gain: f32)` hands a late measured gain to the level movement.
    /// Why:
    ///     A measurement that arrives while no frame played takes the level at once;
    ///     after sound plays it becomes a slow movement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setMeasuredGain(gain: number): void { this.gainChange.setMeasuredGain(gain); }
    /// ```
    pub fn set_measured_gain(
        &mut self,
        gain: f32,
    ) {
        self.gain_change.set_measured_gain(gain);
    }

    /// What:
    ///     `pub fn set_target(&mut self, gain: f32)` gives the level a target to move toward slowly.
    /// Why:
    ///     A seek or a test redirects a movement that is already running.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setTarget(gain: number): void { this.gainChange.setTarget(gain); }
    /// ```
    pub fn set_target(
        &mut self,
        gain: f32,
    ) {
        self.gain_change.set_target(gain);
    }

    /// What:
    ///     `pub fn process(&mut self, samples: &mut [f32], volume: f32)` scales the samples through the level movement.
    /// Why:
    ///     Tests step the level by one frame without a ring.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process(samples: number[], volume: number): void { this.gainChange.process(samples, volume); }
    /// ```
    pub fn process(
        &mut self,
        samples: &mut [f32],
        volume: f32,
    ) {
        self.gain_change.process(samples, volume);
    }

    /// What:
    ///     `pub fn current_gain(&self) -> f32` reports the level the next frame uses.
    /// Why:
    ///     The player and its tests read the running level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// currentGain(): number { return this.gainChange.currentGain(); }
    /// ```
    pub fn current_gain(&self) -> f32 {
        return self.gain_change.current_gain();
    }

    /// What:
    ///     `pub fn target_gain(&self) -> f32` reports the gain the level moves toward.
    /// Why:
    ///     The player checks whether a table gain is the target already.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// targetGain(): number { return this.gainChange.targetGain(); }
    /// ```
    pub fn target_gain(&self) -> f32 {
        return self.gain_change.target_gain();
    }

    /// What:
    ///     `pub fn rewind_frames(&mut self, frames: u64)` goes back along the current change by unheard frames.
    /// Why:
    ///     A seek discards decoded audio and must return the level to what was heard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rewindFrames(frames: number): void { this.gainChange.rewindFrames(frames); }
    /// ```
    pub fn rewind_frames(
        &mut self,
        frames: u64,
    ) {
        self.gain_change.rewind_frames(frames);
    }

    /// What:
    ///     `pub fn clone_gain_change(&self) -> LateGainChange` copies the running level state.
    /// Why:
    ///     Staging the next song saves the audible track's level before the next one starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cloneGainChange(): LateGainChange { return this.gainChange.clone(); }
    /// ```
    pub fn clone_gain_change(&self) -> LateGainChange {
        return self.gain_change.clone();
    }

    /// What:
    ///     `pub fn stage_next(&mut self, song: u64, spec: AudioSpec, previous_gain_change: LateGainChange) -> bool`
    ///     records the next song behind the audible one and makes its format current.
    /// Why:
    ///     A same-format next song follows in the same ring;
    ///     the old format and level are kept so a seek can return to the audible track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stageNext(song: number, spec: AudioSpec, previousGainChange: LateGainChange): boolean {
    ///   if (!this.spec) return false;
    ///   const previousSpec = this.spec;
    ///   this.staged = { song, spec, previousSpec, previousGainChange };
    ///   this.spec = spec;
    ///   return true;
    /// }
    /// ```
    pub fn stage_next(
        &mut self,
        song: u64,
        spec: AudioSpec,
        previous_gain_change: LateGainChange,
    ) -> bool {
        // What:     `let Some(previous_spec) = self.spec else { return false; };` takes the audible format,
        //           or refuses when no track is loaded.
        // Why:      There is no previous track to return to without a format.
        let Some(previous_spec) = self.spec else {
            return false;
        };
        // What:     `Some(StagedSong { ... })` stores the ticket, the next format, the previous format and gain state.
        // Why:      The player resolves the ticket and a seek restores the old track from these.
        self.staged = Some(StagedSong {
            song,
            spec,
            previous_spec,
            previous_gain_change,
        });
        // What:     `self.spec = Some(spec)` makes the staged song's format current.
        // Why:      The ring is now filled with the next song's frames.
        self.spec = Some(spec);
        // What:     `true` tells the caller the staging happened.
        // Why:      The player marks its clock boundary in step.
        return true;
    }

    /// What:
    ///     `pub fn has_staged(&self) -> bool` says a next song waits behind the audible one.
    /// Why:
    ///     A seek inside the last second applies to the audible track;
    ///     the clock must not mark a second boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasStaged(): boolean { return this.staged !== null; }
    /// ```
    pub fn has_staged(&self) -> bool {
        return self.staged.is_some();
    }

    /// What:
    ///     `pub fn audible_spec(&self) -> Option<AudioSpec>` is the format of the track the listener hears.
    /// Why:
    ///     The seek bar and the position updates belong to the audible track while the next is staged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// audibleSpec(): AudioSpec | null { return this.staged?.previousSpec ?? this.spec; }
    /// ```
    pub fn audible_spec(&self) -> Option<AudioSpec> {
        // What:     `match self.staged.as_ref()` picks the previous format when staged, else the current one.
        // Why:      The queue still names the audible track until its last frame was consumed.
        return match self.staged.as_ref() {
            Some(staged) => Some(staged.previous_spec),
            None => self.spec,
        };
    }

    /// What:
    ///     `pub fn take_staged_crossing(&mut self) -> Option<AudibleNext>`
    ///     takes the staged song out and hands its ticket and format back.
    /// Why:
    ///     The output consumed the old track's last frame,
    ///     so the player moves its queue and announces the song.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeStagedCrossing(): AudibleNext | null {
    ///   const staged = this.staged; this.staged = null;
    ///   return staged ? { song: staged.song, spec: staged.spec } : null;
    /// }
    /// ```
    pub fn take_staged_crossing(&mut self) -> Option<AudibleNext> {
        // What:     `self.staged.take()?` removes the record, or returns `None` when nothing is staged.
        // Why:      The crossing is announced once.
        let staged = self.staged.take()?;
        // What:     `Some(AudibleNext { ... })` hands the ticket and format back.
        // Why:      The player resolves the ticket and announces the song.
        return Some(AudibleNext {
            song: staged.song,
            spec: staged.spec,
        });
    }

    /// What:
    ///     `pub fn return_to_previous(&mut self, unheard_frames: u64) -> Option<AudioSpec>`
    ///     returns to the audible track after staging:
    ///     restores its level,
    ///     rewinds it by unheard frames and its format.
    /// Why:
    ///     A seek while the next song is staged discards the old track's tail and must keep its level continuous.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// returnToPrevious(unheardFrames: number): AudioSpec | null {
    ///   const staged = this.staged; this.staged = null;
    ///   if (!staged) return null;
    ///   this.gainChange = staged.previousGainChange;
    ///   this.gainChange.rewindFrames(unheardFrames);
    ///   this.spec = staged.previousSpec;
    ///   return staged.previousSpec;
    /// }
    /// ```
    pub fn return_to_previous(
        &mut self,
        unheard_frames: u64,
    ) -> Option<AudioSpec> {
        // What:     `self.staged.take()?` removes the staged record, or returns `None` at once.
        // Why:      A return with nothing staged changes nothing.
        let staged = self.staged.take()?;
        // What:     `self.gain_change = staged.previous_gain_change` restores the audible track's movement.
        // Why:      Its level continues from where it was toward its late target.
        self.gain_change = staged.previous_gain_change;
        // `self.gain_change.rewind_frames(unheard_frames);` returns the level to the last frame heard.
        self.gain_change.rewind_frames(unheard_frames);
        // What:     `self.spec = Some(staged.previous_spec)` makes the audible format current again.
        // Why:      The player's seek math and the ring follow the audible track.
        self.spec = Some(staged.previous_spec);
        // What:     `Some(staged.previous_spec)` hands the format back.
        // Why:      The player rebuilds the output for it.
        return Some(staged.previous_spec);
    }
}

/// Unit tests of the ring producer,
/// in the sidecar file `ring_producer_tests.rs`.
#[cfg(test)]
#[path = "ring_producer_tests.rs"]
mod tests;
