//! Tests for the worker's seek and output-reconfiguration failure paths.

use super::*;
use super::test_output::FakeSpeaker;
use crate::decode::{
    AudioSpec,
    Source,
};
use crate::error::PlayerError;

// A source whose seek is refused, so handle_seek exercises the failure path.
struct FailingSeekSource {
    spec: AudioSpec,
}

// The Source implementation for the fake failing-seek decoder.
impl Source for FailingSeekSource {
    // Reports the fixed stream description the test configured.
    fn spec(&self) -> AudioSpec {
        return self.spec;
    }

    // Reports clean end-of-stream; this test never pulls audio.
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        return Ok(Vec::new());
    }

    // Refuses every seek and names the refusal.
    fn seek(
        &mut self,
        _secs: f64,
    ) -> Result<(), PlayerError> {
        return Err(PlayerError::Unsupported("seek refused".to_owned()));
    }
}

// A refused seek must not publish the requested position or clear the ended flags.
#[test]
fn a_rejected_seek_keeps_the_published_position_and_track_flags() {
    let mut state = WorkerState::new(FakeSpeaker::default());
    state.source = Some(Box::new(FailingSeekSource {
        spec: AudioSpec {
            rate: 48000,
            channels: 2,
            duration_secs: 10.0,
        },
    }));
    state.pending = vec![0.5, -0.5];
    state.pending_pos = 1;
    let control = Arc::new(Control::new());
    control.start_frame.store(123, Ordering::Release);
    control.frames_played.store(7, Ordering::Release);
    control.decode_done.store(true, Ordering::Release);
    control.ended.store(true, Ordering::Release);

    handle_seek(&mut state, &control, 5.0);

    assert_eq!(control.start_frame.load(Ordering::Acquire), 123);
    assert_eq!(control.frames_played.load(Ordering::Acquire), 7);
    assert!(control.decode_done.load(Ordering::Acquire));
    assert!(control.ended.load(Ordering::Acquire));
    assert_eq!(state.pending, vec![0.5, -0.5]);
    assert_eq!(state.pending_pos, 1);
}

// A failed output start must leave no ring producer or stream behind.
#[test]
fn a_failed_output_start_leaves_no_ring_producer_behind() {
    let speaker = FakeSpeaker::default();
    speaker.refuse_openings();
    let mut state = WorkerState::new(speaker);
    let control = Arc::new(Control::new());

    let result = reconfigure_output(&mut state, &control, 48000, 2);

    assert!(result.is_err());
    assert!(state.prod.is_none());
    assert!(state.stream.is_none());
}
