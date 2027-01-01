//! The realtime callback of a playback stream and the state it owns.
//! PipeWire calls it on its own thread for every buffer it wants filled;
//! it must not allocate or lock.

/// Shared ownership across threads.
/// What:
///     `Arc` is a counted pointer several threads may hold.
/// Why:
///     The callback and the engine thread read the same flags and meter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // every object reference is shared
/// ```
use std::sync::Arc;

/// Lock-free flags.
/// What:
///     `AtomicBool` is a boolean two threads may touch at once;
/// `Ordering` says how the access is ordered.
/// Why:
///     The callback reads the play and drain flags without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics over a SharedArrayBuffer
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// The engine thread's handle.
/// What:
///     `Thread` is a handle that can wake that thread.
/// Why:
///     The callback wakes the engine when the ring has room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Thread = { unpark(): void };
/// ```
use std::thread::Thread;

/// Import the record of what PipeWire said about the output.
/// What:
///     `Watched` is that record;
/// `super::output_watch` is its module,
/// beside this one.
/// Why:
///     The callback reads its flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watched } from './output_pipewire_watch';
/// ```
use super::output_watch::Watched;

/// The PipeWire binding.
/// What:
///     `pw` is the short name of the binding the PipeWire project keeps.
/// Why:
///     The callback is handed one of its streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pw from "pipewire";
/// ```
use pipewire as pw;

/// What:
///      `use ringbuf::traits::{Consumer, Split};`.
///  These TRAITS bring methods into scope:
///  `Split::split` (cut a ring buffer into a producer and a consumer half)
///           and `Consumer::pop_slice` (drain samples out).
/// Why:
///       We split the buffer and the callback pops from the consumer half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: importing interfaces to unlock .split()/.popSlice()
/// ```
use ringbuf::traits::Consumer;

/// The ring on loan.
/// What:
///     `LentRing` hands the read end back when it is dropped.
/// Why:
///     The next output goes on with the next sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LentRing } from "sound-output-recovery";
/// ```
use sound_output_recovery::LentRing;

/// The underrun counters.
/// What:
///     `AudioMeter` counts short buffers,
///     from the sound engine crate (`package/sound-engine/core-rust`).
/// Why:
///     The callback is where they happen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioMeter } from "monochromatic-sound-engine";
/// ```
use monochromatic_sound_engine::{
    AppVolumeStage,
    AudioMeter,
};

/// The sample size and how much one call fills.
use super::{
    F32_BYTES,
    fill_frames_for,
};

/// What:
///      `struct ProcessData { ... }`.
///  The state the realtime callback owns.
///  It is moved INTO the stream listener;
///  the C loop hands it back to our callback as `&mut ProcessData` on every call.
/// Why:
///       The callback must not allocate or lock;
///  it keeps its consumer and a reusable scratch buffer here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessData = { consumer: RingConsumer; channels: number; scratch: Float32Array;
///   playing: { value: boolean }; worker: WorkerRef; meter: AudioMeter; draining: { value: boolean } };
/// ```
pub(super) struct ProcessData {
    /// What:
    ///      `ring: LentRing`:
    ///      the READ half of the ring buffer,
    ///      on loan.
    /// Why:
    ///       The callback pops decoded samples from it;
    ///      closing the stream sends it home with every sample not yet played,
    ///      for the next output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ring: LentRing;
    /// ```
    pub(super) ring: LentRing,
    /// What:
    ///      `channels: usize`.
    ///  Channel count of the current track (1 or 2...).
    ///  `usize`
    ///           for index/stride arithmetic without casts.
    /// Why:
    ///       Needed to compute the per-frame stride and how many samples fill a buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    pub(super) channels: usize,
    /// What:
    ///      `scratch: Vec<f32>`.
    ///  A reusable buffer the callback pops into before converting to little-endian bytes.
    /// Why:
    ///       Avoid allocating inside the realtime callback,
    ///       because this buffer is allocated in `reconfigure` for the ring's capacity,
    ///       and it is never resized.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scratch: Float32Array;
    /// ```
    pub(super) scratch: Vec<f32>,
    /// What:
    ///      `playing: Arc<AtomicBool>`.
    ///  A shared cross-thread flag:
    ///  `true` means feed real audio,
    ///  `false` means output silence.
    ///  This is a CLONE of the same cell the `Output` (and engine) hold.
    /// Why:
    ///       Lets pause take effect instantly:
    ///  the moment the engine flips the flag,
    ///  the very next realtime callback stops draining the ring buffer and emits silence,
    ///  instead of playing the ~1 second of audio already buffered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playing: { value: boolean };
    /// ```
    pub(super) playing: Arc<AtomicBool>,
    /// What:
    ///      `worker: Thread`.
    ///  A cloneable handle to the engine worker thread.
    ///  The callback calls `.unpark()` on it after popping samples.
    /// Why:
    ///       Popping frees space in the ring buffer;
    ///  waking the worker lets it decode more right away instead of waiting for a timeout.
    ///  This is what replaces the old busy-poll without re-introducing audio gaps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worker: WorkerRef;
    /// ```
    pub(super) worker: Thread,
    /// What:
    ///      `meter: Arc<AudioMeter>`.
    ///  The shared underrun counters this callback writes.
    /// Why:
    ///       Counting here and reporting from the engine thread keeps logging off the realtime path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// meter: AudioMeter;
    /// ```
    pub(super) meter: Arc<AudioMeter>,
    /// What:
    ///      `draining: Arc<AtomicBool>`.
    ///  Set by the engine once the decoder has pushed the last frame of the track;
    ///  the callback then stops counting a short buffer as an underrun.
    /// Why:
    ///       The last callbacks of a track always find the ring empty;
    ///  that is the end of the music,
    /// not a stutter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// draining: { value: boolean };
    /// ```
    pub(super) draining: Arc<AtomicBool>,
    /// The callback's count of silent frames,
    /// which lets a paused stream rest.
    pub(super) silence: super::paused_rest::Silence,
    /// What:
    ///     `watched: Arc<Watched>`,
    ///     the shared record of what PipeWire said about the output.
    /// Why:
    ///     Its `held` flag silences the stream from the moment the sink that played is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watched: { held: boolean };
    /// ```
    pub(super) watched: Arc<Watched>,
    /// The stage that lays the app's own volume on each block after the ring.
    pub(super) app_stage: AppVolumeStage,
    /// The shared gain target read once per block.
    pub(super) app_volume: crate::app_volume::AppVolumeTarget,
}

/// What:
/// `process_stream_buffer` is the realtime callback that fills PipeWire's buffer from the ring buffer.
/// Why:
/// PipeWire pulls samples from this callback on its own thread,
/// so it must not block or allocate;
/// the callback keeps all its state in `ProcessData`,
/// which the stream hands back on every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processStreamBuffer = (stream: Stream, pd: ProcessData): void => { /* fill the buffer */ };
/// ```
pub(super) fn process_stream_buffer(
    stream_ref: &pw::stream::Stream,
    pd: &mut ProcessData,
) {
    // What:     `match stream_ref.dequeue_buffer() { ... }`. Ask the stream for a
    //           buffer to fill. Returns `Option<Buffer>`: `Some(buffer)` if one
    //           is available, else `None`.
    // Why:      We can only write when PipeWire gives us a buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = stream.dequeueBuffer(); if (!buffer) return;
    // ```
    match stream_ref.dequeue_buffer() {
        // What:     `None => {}`. No buffer right now: do nothing.
        // Why:      Skip this cycle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // no buffer: skip
        // ```
        None => {}
        // What:     `Some(mut buffer) => { ... }`. We got a buffer; `mut` because
        //           we write into it.
        // Why:      Fill it with samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else { ... }
        // ```
        Some(mut buffer) => {
            // What:     `let requested_frames = buffer.requested();`. The frame count
            //           the graph asks for in this cycle (0 when it has not set one).
            // Why:      Recorded with the buffer size so the log shows the quantum.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const requestedFrames = buffer.requested;
            // ```
            let requested_frames = buffer.requested();

            // What:     `let datas = buffer.datas_mut();`. A buffer can hold
            //           several data planes; `datas_mut()` borrows them mutably
            //           as a slice.
            // Why:      Interleaved audio uses plane 0.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const datas = buffer.datas;
            // ```
            let datas = buffer.datas_mut();

            // What:     `if datas.is_empty() { return; }`. Defensive: no planes
            //           means nothing to fill. `return` exits the callback (the
            //           buffer is queued back on drop).
            // Why:      Avoid indexing an empty slice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (datas.length === 0) return;
            // ```
            if datas.is_empty() {
                return;
            }

            // What:     `let bdata = &mut datas[0];`. Mutable reference to the
            //           first data plane.
            // Why:      The interleaved samples go here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bdata = datas[0];
            // ```
            let bdata = &mut datas[0];

            // What:     `let stride = F32_BYTES * pd.channels;`. Bytes per audio
            //           frame (one sample per channel).
            // Why:      Used to size and tag the chunk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stride = 4 * pd.channels;
            // ```
            let stride = F32_BYTES * pd.channels;

            // What:     `let n_frames = match bdata.data() { ... };`.
            //           `bdata.data()` returns `Option<&mut [u8]>`: the mapped
            //           byte buffer to write, or `None`.
            // Why:      Fill the bytes and report how many frames we wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const slice = bdata.data; const nFrames = slice ? fill(slice) : 0;
            // ```
            let n_frames = match bdata.data() {
                // What:     `Some(slice) => { ... }`. `slice: &mut [u8]` is the
                //           writable hardware buffer bytes.
                // Why:      Copy decoded samples into it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (slice) { ... }
                // ```
                Some(slice) => {
                    // What:     `let avail_frames = slice.len() / stride;`. How
                    //           many whole frames fit in this buffer.
                    // Why:      The upper bound for the frames this callback fills.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const availFrames = Math.floor(slice.length / stride);
                    // ```
                    let avail_frames = slice.len() / stride;

                    // What:     `let fill_frames = fill_frames_for(avail_frames, requested_frames,
                    //           pd.scratch.len() / pd.channels);`. Fill what the graph asks for this
                    //           cycle, but at least `FILL_FRAMES_FLOOR` frames, never more than fits in the
                    //           buffer, and never more than the preallocated scratch holds.
                    // Why:      The buffer PipeWire hands over holds about a quarter of a second.
                    //           Filling all of it moved that much audio out of the ring in one
                    //           callback, so the audible position trailed what was taken from
                    //           the ring by up to that much, and a stream that started with an
                    //           empty ring committed a quarter second of silence at once.
                    //           Filling only one graph cycle would make every missed deadline of
                    //           this thread an audible skip; the floor keeps tens of milliseconds
                    //           of margin while the position error stays below the floor.
                    //           The scratch bound keeps a graph quantum change from reallocating
                    //           on the realtime thread.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const fillFrames = fillFramesFor(availFrames, requestedFrames, pd.scratch.length / pd.channels);
                    // ```
                    let fill_frames = fill_frames_for(
                        avail_frames,
                        requested_frames,
                        pd.scratch.len() / pd.channels,
                    );

                    // What:     `let want = fill_frames * pd.channels;`.
                    //           Interleaved sample count to produce.
                    // Why:      Total f32 values to pop/convert.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const want = fillFrames * pd.channels;
                    // ```
                    let want = fill_frames * pd.channels;

                    // What:     `pd.meter.record_buffer(requested_frames, fill_frames as u64);`.
                    //           Store the requested and filled frame counts.
                    // Why:      The engine thread logs them, so the quantum and the
                    //           frames actually filled can be checked against each other.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // meter.recordBuffer(requestedFrames, fillFrames);
                    // ```
                    pd.meter.record_buffer(requested_frames, fill_frames as u64);

                    // What:     `let playing = pd.playing.load(Ordering::Relaxed);`.
                    //           Read the shared pause/play flag. `.load(...)` is
                    //           the atomic READ; `Relaxed` is the loosest
                    //           ordering (we only need the value itself to be
                    //           read indivisibly, with no ordering guarantee
                    //           against other memory, which is correct for a lone
                    //           flag).
                    // Why:      Decide, on the realtime thread, whether to feed
                    //           real audio or silence this cycle.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const playing = Atomics.load(playingFlag, 0) !== 0;
                    // ```
                    // Silent too while it is in doubt whether the output was pulled out.
                    let wants_play = pd.playing.load(Ordering::Relaxed);
                    // Enough silence since the pause: wake the engine thread, which sets the stream inactive.
                    if pd.silence.note(wants_play, fill_frames as u64) {
                        pd.worker.unpark();
                    }
                    let playing = wants_play && !pd.watched.held.load(Ordering::Acquire);

                    // What:     `let got = if playing { pd.consumer.pop_slice(&mut pd.scratch[..want]) } else { 0 };`.
                    //           When playing, pop up to `want` samples from the
                    //           ring buffer (returns how many were available, a
                    //           `usize`). When paused, pop NOTHING (`0`) so the
                    //           buffered audio is preserved for a seamless
                    //           resume.
                    // Why:      Pausing must stop draining the buffer at once;
                    //           otherwise the ~1 second already queued keeps
                    //           playing (the pause-delay bug).
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const got = playing ? pd.consumer.popSlice(pd.scratch.subarray(0, want)) : 0;
                    // ```
                    let got = if playing {
                        // The read end is here until the stream closes.
                        match pd.ring.consumer.as_mut() {
                            Some(consumer) => consumer.pop_slice(&mut pd.scratch[..want]),
                            None => 0,
                        }
                    } else {
                        0
                    };

                    // What:     `if got > 0 { pd.worker.unpark(); }`. When we
                    //           popped at least one sample we freed space in the
                    //           ring buffer; `unpark()` wakes the engine worker
                    //           (or leaves a one-shot permit if it is not parked
                    //           yet) so it decodes more to refill that space.
                    // Why:      This is the backpressure signal that lets the
                    //           worker BLOCK when the buffer is full instead of
                    //           busy-looping. `unpark` is wait-free (an atomic
                    //           plus a futex wake on Linux): no lock, no
                    //           allocation, so it is safe to call from this
                    //           realtime callback.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (got > 0) worker.postWakeUp();
                    // ```
                    if got > 0 {
                        pd.worker.unpark();
                    }

                    // What:     `if playing && got < want { pd.meter.record_short(...); }`.
                    //           When audio should be flowing but the ring buffer held
                    //           fewer samples than this buffer needs, count the callback
                    //           and the silent frames that will be written below.
                    // Why:      This is the ring-buffer underrun that the stutter
                    //           analysis is built on.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (playing && got < want) meter.recordShort((want - got) / channels);
                    // ```
                    //
                    // What:     `&& !pd.draining.load(Ordering::Relaxed)`. After the engine
                    //           pushed the last frame of the track, a short buffer is the end
                    //           of the music, so it is not counted.
                    // Why:      Otherwise every track end would log "audio output underran".
                    if playing && got < want && !pd.draining.load(Ordering::Relaxed) {
                        pd.meter.record_short(((want - got) / pd.channels) as u64);
                    }

                    // What:     `for s in pd.scratch[got..want].iter_mut() { *s = 0.0; }`.
                    //           Zero every sample we did NOT fill. `iter_mut`
                    //           yields mutable references `s`; `*s` writes
                    //           through the reference. When paused `got` is `0`,
                    //           so this zeroes the WHOLE range: the callback
                    //           emits pure silence.
                    // Why:      Output silence on underrun (and while paused)
                    //           instead of stale/garbage data.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (let i = got; i < want; i++) pd.scratch[i] = 0;
                    // ```
                    for s in pd.scratch[got..want].iter_mut() {
                        *s = 0.0;
                    }
                    pd.app_stage.apply(
                        &mut pd.scratch[..want],
                        pd.channels as u16,
                        pd.app_volume.gain(),
                    );

                    // What:     `for (i, sample) in pd.scratch[..want].iter().enumerate() { ... }`.
                    //           Iterate the samples with their index `i`.
                    //           `.iter()` borrows them read-only; `.enumerate()`
                    //           pairs each with its index.
                    // Why:      Write each f32 as 4 little-endian bytes into the
                    //           hardware buffer.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // pd.scratch.slice(0, want).forEach((sample, i) => { ... });
                    // ```
                    for (i, sample) in pd.scratch[..want].iter().enumerate() {
                        // What:     `let bytes = sample.to_le_bytes();`.
                        //           `to_le_bytes()` converts the `f32` into a
                        //           `[u8; 4]` in little-endian order.
                        // Why:      The buffer format is F32LE bytes.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // dataView.setFloat32(off, sample, true);
                        // ```
                        let bytes = sample.to_le_bytes();

                        // What:     `let off = i * F32_BYTES;`. Byte offset of
                        //           this sample in the buffer.
                        // Why:      Where to write the 4 bytes.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const off = i * 4;
                        // ```
                        let off = i * F32_BYTES;

                        // What:     `slice[off..off + F32_BYTES].copy_from_slice(&bytes);`.
                        //           Copy the 4 bytes into the buffer at `off`.
                        //           `&bytes` lends the array.
                        // Why:      Place the sample.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // slice.set(bytes, off);
                        // ```
                        slice[off..off + F32_BYTES].copy_from_slice(&bytes);
                    }

                    // What:     `fill_frames`. Tail of the arm: the number of
                    //           frames we filled becomes `n_frames`.
                    // Why:      Report the frame count.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return fillFrames;
                    // ```
                    fill_frames
                }
                // What:     `None => 0`. No mapped buffer: zero frames.
                // Why:      Nothing written.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else nFrames = 0;
                // ```
                None => 0,
            };

            // What:     `let chunk = bdata.chunk_mut();`. The "chunk" is the
            //           metadata describing the valid region of the buffer;
            //           `chunk_mut()` borrows it mutably.
            // Why:      We must tell PipeWire how much we wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const chunk = bdata.chunk;
            // ```
            let chunk = bdata.chunk_mut();

            // What:     `*chunk.offset_mut() = 0;`. `offset_mut()` returns a
            //           mutable reference to the offset field; `*... =` writes
            //           through it. Data starts at byte 0.
            // Why:      No leading padding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // chunk.offset = 0;
            // ```
            *chunk.offset_mut() = 0;

            // What:     `*chunk.stride_mut() = stride as _;`. Set the per-frame
            //           byte stride. `as _` lets the compiler infer the exact
            //           integer type the field needs.
            // Why:      PipeWire needs the frame size.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // chunk.stride = stride;
            // ```
            *chunk.stride_mut() = stride as _;

            // What:     `*chunk.size_mut() = (stride * n_frames) as _;`. Total
            //           valid bytes = stride times frames written.
            // Why:      Tells PipeWire how many bytes to play.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // chunk.size = stride * nFrames;
            // ```
            *chunk.size_mut() = (stride * n_frames) as _;
        }
    }
}
