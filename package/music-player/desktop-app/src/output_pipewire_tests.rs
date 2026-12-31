// What:     Tests for the PipeWire output's realtime scratch sizing and fill bound.
// Why:      the process callback must not allocate: the scratch is allocated in reconfigure and a
//           later, larger quantum is bounded by it instead of calling Vec::resize on the audio thread.

use super::*;
use crate::private_server::in_a_private_server;
use pipewire::stream::StreamState;
use ringbuf::HeapRb;
use ringbuf::traits::Split;
use std::sync::Mutex;

/// What:
/// `a_callback_never_grows_its_scratch` checks the scratch is allocated for the whole ring capacity before
/// the callback runs.
/// Why:
/// the old callback started with `Vec::new()` and grew it with `resize` inside PipeWire's realtime thread.
#[test]
fn a_callback_never_grows_its_scratch() {
    let capacity_frames: usize = FILL_FRAMES_FLOOR * 4;
    let channels: usize = 2;
    let scratch: Vec<f32> = scratch_for(capacity_frames, channels);
    assert_eq!(scratch.len(), capacity_frames * channels);
}

/// What:
/// `a_larger_later_quantum_is_bounded_by_the_preallocated_scratch` checks a request larger than the scratch is
/// clamped instead of resizing it.
/// Why:
/// a graph quantum change on PipeWire's realtime thread used to call `Vec::resize` on the audio thread.
#[test]
fn a_larger_later_quantum_is_bounded_by_the_preallocated_scratch() {
    let scratch_frames: usize = FILL_FRAMES_FLOOR * 4;
    let larger_request: usize = scratch_frames * 2;
    let requested_frames: u64 = u64::try_from(larger_request).expect("the frame count fits in u64");
    assert_eq!(
        fill_frames_for(larger_request, requested_frames, scratch_frames),
        scratch_frames
    );
}

/// What:
/// `a_small_request_still_gets_the_fill_floor_when_the_buffer_has_room` checks the existing floor rule is kept.
/// Why:
/// the scratch clamp must not replace the latency-versus-underrun choice already tested by the audio path.
#[test]
fn a_small_request_still_gets_the_fill_floor_when_the_buffer_has_room() {
    let scratch_frames: usize = FILL_FRAMES_FLOOR * 4;
    assert_eq!(
        fill_frames_for(scratch_frames, 1, scratch_frames),
        FILL_FRAMES_FLOOR
    );
}

/// A stream's error callback runs,
/// and a load or a seek asks for a new stream before the engine's loop looked at the flag.
#[test]
#[ignore = "starts a private sound server of its own: the desktop sound tests job runs it"]
fn an_output_that_was_lost_opens_no_further_stream() {
    in_a_private_server(
        module_path!(),
        "an_output_that_was_lost_opens_no_further_stream",
        || {
            let home: RingHome = Arc::new(Mutex::new(Some(HeapRb::<f32>::new(96_000).split().1)));
            let mut output = Output::new(
                std::thread::current(),
                crate::app_volume::AppVolumeTarget::full(),
            )
            .expect("the test's sound server answers");
            output
                .open(&home, 48_000, 2, 48_000)
                .expect("the first stream is built");
            lost_reports::note_state(
                &output.lost,
                &output.flow,
                &output.worker,
                &StreamState::Streaming,
                &StreamState::Error("the sink went".to_string()),
            );
            let again = output.open(&home, 48_000, 2, 48_000);
            assert!(
                again.is_err(),
                "a stream built now would be closed at once as lost"
            );
            // The engine closes the output that refused, and the read end comes home for the next one.
            drop(output);
            assert!(
                home.lock().expect("the ring's home").is_some(),
                "the read end waits for the next output"
            );
        },
    );
}
