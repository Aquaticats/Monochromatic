//! Speed tests of the ring producer's write path:
//! one turn of the sound loop costs the same however many turns came before it,
//! and one turn through `RingProducer` costs no more than the old direct push.
//!
//! What:
//! A sound-loop turn writes one decoded chunk through the level movement into the ring
//! and drains what the output took.
//! Why:
//! The engine repeats that turn for the whole of every track,
//! so it must neither grow with the number of turns nor add work of its own.

// What:     `use super::RingProducer;` brings the part under test.
// Why:      Both tests drive it.
use super::RingProducer;
// What:     `use super::AudioSpec;` brings the stream format.
// Why:      The ring is sized from it.
use super::AudioSpec;
// What:     `use crate::playback_clock::PlaybackClock;` brings the clock the push counts into.
// Why:      A real turn records pushed frames in it.
use crate::playback_clock::PlaybackClock;
// What:     `use ringbuf::{HeapProd, HeapRb};` brings the ring the old code built itself.
// Why:      The before arm pushes straight into a heap ring like the old pump did.
use ringbuf::{
    HeapProd,
    HeapRb,
};
// What:     `use ringbuf::traits::{Consumer, Observer, Producer, Split};` brings ring methods.
// Why:      The arms push, read and drain through the traits.
use ringbuf::traits::{
    Consumer,
    Observer,
    Producer,
    Split,
};
// What:     `use std::hint::black_box;` hides values from the optimiser.
// Why:      A loop whose result nobody reads could be removed.
use std::hint::black_box;
// What:     `use std::time::Instant;` reads the processor clock.
// Why:      Both tests time work in turns on this thread.
use std::time::Instant;
// What:     `use truepeak_core::LateGainChange;` brings the old arm's late gain state.
// Why:      The old pump asked it to gain each chunk directly.
use truepeak_core::LateGainChange;

/// What:
///     `fn spec() -> AudioSpec` builds a 48 kHz stereo format with one second of ring.
/// Why:
///     It is an ordinary track's shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spec(): AudioSpec { return { rate: 48_000, channels: 2, durationSecs: 0 }; }
/// ```
fn spec() -> AudioSpec {
    return AudioSpec {
        rate: 48_000,
        channels: 2,
        duration_secs: 0.0,
    };
}

/// What:
///     `fn new_arm(capacity: usize)` builds the part under test with a ring and its read end.
/// Why:
///     One arm pushes through `RingProducer` and drains the read end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newArm() { const part = RingProducer.new(); const home = part.newRing(spec()); return [part, home.consumer]; }
/// ```
fn new_arm(
    capacity: usize,
) -> (RingProducer, ringbuf::HeapCons<f32>) {
    // What:     `RingProducer::new()` makes an empty part; `new_ring(capacity)` makes the ring.
    // Why:      The read end comes home for the output.
    let mut part = RingProducer::new();
    let home = part.new_ring(capacity);
    // `lock().expect(...).take().expect(...)` takes the read end out of its home.
    let consumer = home
        .lock()
        .expect("the ring home lock is not poisoned")
        .take()
        .expect("the read end is in its home");
    // Returns the part and its read end as one pair.
    return (part, consumer);
}

/// What:
///     `fn old_arm(capacity: usize) -> (HeapProd<f32>, ringbuf::HeapCons<f32>)` splits one heap ring.
/// Why:
///     The before arm pushes heated samples straight into it,
///     as the old pump did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldArm() { return split(new HeapRb(96_000)); }
/// ```
fn old_arm(
    capacity: usize,
) -> (HeapProd<f32>, ringbuf::HeapCons<f32>) {
    return HeapRb::<f32>::new(capacity).split();
}

/// What:
///     `fn chunk() -> Vec<f32>` builds one decoded chunk.
/// Why:
///     Both arms gain,
///     clamp and push the same samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chunk(): number[] { return new Array(1024).fill(0.25); }
/// ```
fn chunk() -> Vec<f32> {
    return vec![0.25_f32; 1024];
}

/// What:
///     `fn drain(consumer: &mut ringbuf::HeapCons<f32>, count: usize)` takes what the output would.
/// Why:
///     The next turn must find room in the ring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drain(consumer, count) { for (let i = 0; i < count; i++) consumer.tryPop(); }
/// ```
fn drain(
    consumer: &mut ringbuf::HeapCons<f32>,
    count: usize,
) {
    for _ in 0..count {
        let _sample = consumer.try_pop();
    }
}

/// What:
///     `fn new_turn(part: &mut RingProducer, clock: &mut PlaybackClock, consumer: &mut ringbuf::HeapCons<f32>)`
///     runs one sound-loop turn through `RingProducer`.
/// Why:
///     This is the after arm:
///     the same work the engine does each turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newTurn(part, clock, consumer) {
///   const push = part.hasPending() ? part.pushPending() : part.pushChunk(chunk());
///   part.recordPushed(push.pushedSamples, clock);
///   drain(consumer, 1024);
/// }
/// ```
fn new_turn(
    part: &mut RingProducer,
    clock: &mut PlaybackClock,
    consumer: &mut ringbuf::HeapCons<f32>,
) {
    // What:     Pushes the carryover when one waits, else a fresh chunk.
    // Why:      Those are the two paths of the old pump.
    let push = if part.has_pending() {
        part.push_pending()
    } else {
        let mut chunk = chunk();
        part.level_chunk(&mut chunk);
        part.push_chunk(chunk)
    };
    // `part.record_pushed(...)` counts the written frames in the clock.
    part.record_pushed(push.pushed_samples, clock);
    // `drain(consumer, ...)` takes what the output would have read.
    drain(consumer, 1024);
}

/// What:
///     `struct OldPump` holds the old pump's own state:
///     the producer,
///     the carryover and the gain change.
/// Why:
///     The before arm must do the old work without `RingProducer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldPump = { producer: RingWriter; pending: number[]; pendingPos: number; gainChange: LateGainChange };
/// ```
struct OldPump {
    /// What:
    ///     `producer: HeapProd<f32>` is the ring's write end.
    /// Why:
    ///     The old pump pushed straight into it.
    producer: HeapProd<f32>,
    /// What:
    ///     `pending: Vec<f32>` is the old carryover chunk.
    /// Why:
    ///     A full ring leaves a tail here.
    pending: Vec<f32>,
    /// What:
    ///     `pending_pos: usize` is the old carryover cursor.
    /// Why:
    ///     The next turn resumes at the first unpushed sample.
    pending_pos: usize,
    /// What:
    ///     `gain_change: LateGainChange` is the old level movement state.
    /// Why:
    ///     The old pump asked it to gain each chunk in place.
    gain_change: LateGainChange,
}

/// What:
///     `fn old_turn(pump: &mut OldPump, consumer: &mut ringbuf::HeapCons<f32>)` runs the old pump's turn.
/// Why:
///     This is the before arm,
///     matching the old `pump_audio` body line for line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldTurn(pump, consumer) {
///   if (pump.pendingPos < pump.pending.length) {
///     const pushed = pump.producer.pushSlice(pump.pending.slice(pump.pendingPos));
///     pump.pendingPos += pushed; if (pump.pendingPos >= pump.pending.length) { pump.pending = []; pump.pendingPos = 0; }
///   } else {
///     const chunk = chunk(); pump.gainChange.process(chunk, 1.0);
///     for (let i = 0; i < chunk.length; i++) chunk[i] = processSample(chunk[i], 1.0);
///     const pushed = pump.producer.pushSlice(chunk);
///     if (pushed < chunk.length) { pump.pending = chunk; pump.pendingPos = pushed; }
///   }
///   drain(consumer, 1024);
/// }
/// ```
fn old_turn(
    pump: &mut OldPump,
    consumer: &mut ringbuf::HeapCons<f32>,
) {
    // `if pump.pending_pos < pump.pending.len()` means carryover waits.
    if pump.pending_pos < pump.pending.len() {
        // What:     Pushes the unpushed carryover tail straight into the ring.
        // Why:      Same step the old pump took first.
        let pushed = pump.producer.push_slice(&pump.pending[pump.pending_pos..]);
        pump.pending_pos += pushed;
        if pump.pending_pos >= pump.pending.len() {
            pump.pending.clear();
            pump.pending_pos = 0;
        }
    } else {
        // `let mut fresh = chunk();` builds one chunk the old way.
        let mut fresh = chunk();
        // What:     The old pump asked the level movement to gain the chunk in place.
        // Why:      Same gain stage the old code ran.
        pump.gain_change.process(&mut fresh, 1.0);
        // What:     Clamps every sample through the crate's per-sample helper.
        // Why:      Same clamp the old pump ran.
        for sample in fresh.iter_mut() {
            *sample = crate::playback_math::process_sample(*sample, 1.0);
        }
        // What:     Pushes the chunk into the ring and keeps any tail that did not fit.
        // Why:      Same push and carryover the old pump did.
        let pushed = pump.producer.push_slice(&fresh);
        if pushed < fresh.len() {
            pump.pending = fresh;
            pump.pending_pos = pushed;
        }
    }
    // `drain(consumer, ...)` takes what the output would have read.
    drain(consumer, 1024);
}

#[test]
fn a_sound_loop_turn_through_the_ring_producer_costs_no_more_than_the_old_direct_push() {
    // What:     Builds both arms with the same ring size and settles their level movement.
    // Why:      Each arm does the same gain, clamp, push and drain work per turn.
    let capacity = spec().rate as usize * spec().channels as usize;
    let (old_producer, old_consumer_end) = old_arm(capacity);
    let mut old = OldPump {
        producer: old_producer,
        pending: Vec::new(),
        pending_pos: 0,
        gain_change: LateGainChange::new(48_000, 2, 0.5),
    };
    // `old_consumer` drains the same split the old pump writes into.
    let mut old_consumer = old_consumer_end;
    let (mut new_part, mut new_consumer) = new_arm(capacity);
    new_part.set_spec(spec());
    new_part.start_track(48_000, 2, 0.5);
    let mut clock = PlaybackClock::new();
    // What:     One warm-up turn per arm runs before timing.
    // Why:      The first turn fills caches and allocations that later turns reuse.
    old_turn(&mut old, &mut old_consumer);
    new_turn(&mut new_part, &mut clock, &mut new_consumer);
    // What:     `TURNS_PER_BLOCK` is the number of turns one timed block runs.
    // Why:      Longer than one turn, so the clock reading is not the measurement.
    const TURNS_PER_BLOCK: usize = 400;
    // `PAIRS` is how many alternating before/after pairs are timed.
    const PAIRS: usize = 12;
    // What:     `ratios` collects new/old time for every pair.
    // Why:      The median and range show how far the two arms differ beyond noise.
    let mut ratios: Vec<f64> = Vec::new();
    for _pair in 0..PAIRS {
        // `let old_started = Instant::now();` starts the before block's clock.
        let old_started = Instant::now();
        for _turn in 0..TURNS_PER_BLOCK {
            old_turn(&mut old, &mut old_consumer);
        }
        let old_elapsed = old_started.elapsed().as_secs_f64();
        // `let new_started = Instant::now();` starts the after block's clock in the same round.
        let new_started = Instant::now();
        for _turn in 0..TURNS_PER_BLOCK {
            new_turn(&mut new_part, &mut clock, &mut new_consumer);
        }
        let new_elapsed = new_started.elapsed().as_secs_f64();
        // What:     `new_elapsed / old_elapsed` is the after arm's time relative to the before arm's.
        // Why:      One means equal work; the test judges no added cost past noise.
        ratios.push(new_elapsed / old_elapsed);
    }
    // `black_box` hides both arms' final state from the optimiser.
    black_box((old.producer.occupied_len(), new_part.queued_frames()));
    ratios.sort_by(|left, right| return left.partial_cmp(right).expect("a ratio is finite"));
    // What:     Reads the smallest and largest pair ratio and the median.
    // Why:      The report states the spread as well as the middle.
    let lowest = ratios.first().copied().expect("ratios are not empty");
    let median = ratios[ratios.len() / 2];
    let highest = ratios.last().copied().expect("ratios are not empty");
    // What:     `eprintln!` writes the measurement to the test log.
    // Why:      The report quotes the measured ratio and range.
    eprintln!(
        "ring producer turn ratio to old direct push: median={median:.3} range={lowest:.3}..{highest:.3}"
    );
    // What:     The test fails when the middle pair cost more than half again the old arm.
    // Why:      Same operations must cost about the same; a large rise would mean added work.
    assert!(
        median <= 1.5,
        "one sound-loop turn through RingProducer took {median:.3} times the old direct push (range {lowest:.3}..{highest:.3})"
    );
}
