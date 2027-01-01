//! Tests for the worker's seek and output-reconfiguration failure paths.

use super::test_output::{
    FakeSpeaker,
    TRACK_RATE,
    wav_track,
};
use super::*;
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
    let _ring_home = state.producer.new_ring(1);
    let push = state.producer.push_chunk(vec![0.5, -0.5]);
    assert!(push.ring_is_full);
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
    assert_eq!(state.producer.pending_len(), 2);
    assert_eq!(state.producer.pending_pos(), 1);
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
    assert!(!state.producer.has_producer());
    assert!(state.stream.is_none());
}

// A sample of a test track as 16-bit PCM and the value the decoder makes of it.
const HALF: i16 = i16::MAX / 2 + 1;
const HALF_VALUE: f32 = 0.5;
// A second value, told apart from the first by its sign.
const OTHER: i16 = -(HALF / 2);
const OTHER_VALUE: f32 = -0.25;

// A worker with nothing loaded, the stand-in it plays into, and its control block.
fn idle_worker() -> (WorkerState<FakeSpeaker>, FakeSpeaker, Arc<Control>) {
    let speaker = FakeSpeaker::default();
    let state = WorkerState::new(speaker.clone());
    return (state, speaker, Arc::new(Control::new()));
}

// Decodes until the ring takes no more or the track has no more.
fn fill(
    state: &mut WorkerState<FakeSpeaker>,
    control: &Control,
) {
    while pump(state, control) {}
}

// One block of a loaded track.
fn block(speaker: &FakeSpeaker) -> Vec<f32> {
    return speaker.pull(4).expect("an output is open");
}

// A load opens an output of the track's format, publishes its facts and starts at the gain it was given.
#[test]
fn a_loaded_track_starts_at_its_starting_gain_with_its_facts_published() {
    let (mut state, speaker, control) = idle_worker();
    let gain: f32 = 0.5;
    let frames = TRACK_RATE as usize * 2;

    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&vec![HALF; frames]), gain);
    fill(&mut state, &control);

    assert_eq!(speaker.opened(), vec![(TRACK_RATE, 1)]);
    assert_eq!(control.rate.load(Ordering::Acquire), TRACK_RATE);
    assert_eq!(control.duration_ms.load(Ordering::Acquire), 2000);
    assert!(control.playing.load(Ordering::Acquire));
    assert_eq!(block(&speaker), vec![HALF_VALUE * gain; 4]);
}

// A track that is paused rests its stream, moves no position and keeps its samples for the resume.
#[test]
fn a_paused_track_is_silent_and_resumes_where_it_stopped() {
    let (mut state, speaker, control) = idle_worker();
    let mut samples = vec![HALF; 4];
    samples.extend([OTHER; 4]);

    handle_load(&mut state, &control, wav_track(&samples), 1.0);
    fill(&mut state, &control);

    assert!(speaker.is_resting(), "an opened paused stream rests");
    assert_eq!(
        speaker.pull(4),
        None,
        "the device is not called while resting"
    );
    assert_eq!(control.frames_played.load(Ordering::Acquire), 0);
    control.playing.store(true, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_started());
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);
    control.playing.store(false, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_resting(), "a paused stream rests");
    assert_eq!(speaker.pull(4), None);
    control.playing.store(true, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_started());
    assert_eq!(block(&speaker), vec![OTHER_VALUE; 4]);
}

// A track opened paused keeps its stream resting until a play starts it at its first sample.
#[test]
fn a_track_opened_paused_leaves_the_output_resting_until_play() {
    let (mut state, speaker, control) = idle_worker();
    let mut samples = vec![HALF; 4];
    samples.extend([OTHER; 4]);

    handle_load(&mut state, &control, wav_track(&samples), 1.0);
    fill(&mut state, &control);

    assert_eq!(speaker.opened(), vec![(TRACK_RATE, 1)]);
    assert!(
        speaker.is_resting(),
        "opening a track does not start its stream"
    );
    assert_eq!(speaker.pull(4), None);
    control.playing.store(true, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_started());
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);
}

// Pause rests the stream without moving the position, and play goes on with the next sample.
#[test]
fn a_pause_rests_the_output_and_play_goes_on_without_a_lost_or_repeated_sample() {
    let (mut state, speaker, control) = idle_worker();
    let mut samples = vec![HALF; 4];
    samples.extend([OTHER; 4]);
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&samples), 1.0);
    fill(&mut state, &control);
    assert!(speaker.is_started());
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);
    let heard = control.frames_played.load(Ordering::Acquire);

    control.playing.store(false, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_resting(), "pause rests the stream");
    assert_eq!(
        speaker.pull(4),
        None,
        "the device is not called while resting"
    );
    assert_eq!(control.frames_played.load(Ordering::Acquire), heard);

    control.playing.store(true, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_started());
    assert_eq!(
        block(&speaker),
        vec![OTHER_VALUE; 4],
        "play goes on with the next sample, with none repeated or lost"
    );
}

// A seek while paused opens a resting stream there, and play starts it at the sought place.
#[test]
fn a_seek_while_paused_opens_a_resting_output_and_play_starts_it_where_seeked() {
    let (mut state, speaker, control) = idle_worker();
    let second = TRACK_RATE as usize;
    let mut samples = vec![HALF; second * 2];
    samples.extend(vec![OTHER; second]);
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&samples), 1.0);
    fill(&mut state, &control);
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);

    control.playing.store(false, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    handle_seek(&mut state, &control, 2.5);
    fill(&mut state, &control);
    assert!(
        speaker.is_resting(),
        "a seek while paused opens a resting stream"
    );
    assert_eq!(speaker.pull(4), None);

    control.playing.store(true, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_started());
    assert_eq!(block(&speaker), vec![OTHER_VALUE; 4]);
}

// A track that ends rests its stream, so nothing keeps the device awake at the end.
#[test]
fn a_track_that_ends_rests_the_output() {
    let (mut state, speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[HALF; 6]), 1.0);
    fill(&mut state, &control);
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);
    assert_eq!(block(&speaker), vec![HALF_VALUE, HALF_VALUE, 0.0, 0.0]);
    assert!(control.ended.load(Ordering::Acquire));

    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_resting(), "an ended track rests the stream");
    assert!(
        speaker.has_finished(),
        "what the device still holds of the track is heard before it rests"
    );
    assert_eq!(speaker.pull(4), None);
}

// A pause freezes what the device holds, so the player is silent at once and goes on there.
#[test]
fn a_pause_does_not_play_out_what_the_device_holds() {
    let (mut state, speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[HALF; 8]), 1.0);
    fill(&mut state, &control);
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);

    control.playing.store(false, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    assert!(speaker.is_resting());
    assert!(!speaker.has_finished());
}

// The last samples are followed by silence and the end flag, and the next load starts clean.
#[test]
fn a_track_ends_with_its_last_sample_and_the_next_load_starts_clean() {
    let (mut state, speaker, control) = idle_worker();

    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[HALF; 6]), 1.0);
    fill(&mut state, &control);
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);
    assert!(!control.ended.load(Ordering::Acquire));
    assert_eq!(block(&speaker), vec![HALF_VALUE, HALF_VALUE, 0.0, 0.0]);
    assert!(control.ended.load(Ordering::Acquire));
    assert_eq!(control.frames_played.load(Ordering::Acquire), 6);

    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[OTHER; 8]), 1.0);
    assert!(!control.ended.load(Ordering::Acquire));
    assert_eq!(control.frames_played.load(Ordering::Acquire), 0);
    fill(&mut state, &control);
    assert_eq!(block(&speaker), vec![OTHER_VALUE; 4]);
}

// A load in the middle of a track drops what was decoded of it and not yet heard.
#[test]
fn a_change_of_track_drops_the_samples_of_the_old_one() {
    let (mut state, speaker, control) = idle_worker();

    control.playing.store(true, Ordering::Release);
    handle_load(
        &mut state,
        &control,
        wav_track(&vec![HALF; TRACK_RATE as usize * 3]),
        1.0,
    );
    fill(&mut state, &control);
    // The ring is full and part of a chunk waits for room, or there would be nothing to drop.
    assert!(state.producer.has_pending());
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[OTHER; 8]), 1.0);
    fill(&mut state, &control);

    assert_eq!(block(&speaker), vec![OTHER_VALUE; 4]);
}

// A seek plays from the new place, publishes it, and drops what was decoded before it.
// The target lies well inside the second part: the WAV reader lands on the packet boundary before the target,
// so the first samples after a seek may be up to one packet early.
#[test]
fn a_seek_plays_from_the_new_place_and_publishes_it() {
    let (mut state, speaker, control) = idle_worker();
    let second = TRACK_RATE as usize;
    let mut samples = vec![HALF; second * 2];
    samples.extend(vec![OTHER; second]);

    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&samples), 1.0);
    fill(&mut state, &control);
    assert!(state.producer.has_pending());
    assert_eq!(block(&speaker), vec![HALF_VALUE; 4]);
    control.ended.store(true, Ordering::Release);
    handle_seek(&mut state, &control, 2.5);
    fill(&mut state, &control);

    assert_eq!(
        control.start_frame.load(Ordering::Acquire),
        u64::from(TRACK_RATE) * 5 / 2
    );
    assert_eq!(control.frames_played.load(Ordering::Acquire), 0);
    assert!(!control.ended.load(Ordering::Acquire));
    assert_eq!(block(&speaker), vec![OTHER_VALUE; 4]);
}

// A load whose output does not open is reported by its number, with no track facts left behind.
#[test]
fn a_load_whose_output_cannot_open_is_reported_as_failed() {
    let (mut state, speaker, control) = idle_worker();
    speaker.refuse_openings();

    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[HALF; 8]), 1.0);

    assert_eq!(control.failed_load.load(Ordering::Acquire), 1);
    assert_eq!(control.rate.load(Ordering::Acquire), 0);
    assert!(state.source.is_none());
}

// The app shows the new track's name from the moment this number is published.
#[test]
fn a_load_is_published_as_handled_with_its_own_seconds() {
    let (mut state, _speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[HALF; 64]), 1.0);
    fill(&mut state, &control);
    block(&_speaker);

    handle_load(&mut state, &control, wav_track(&[HALF; 8]), 1.0);

    assert_eq!(control.handled_load.load(Ordering::Acquire), 2);
    assert_eq!(control.frames_played.load(Ordering::Acquire), 0);
}

#[test]
fn an_output_of_an_earlier_load_is_silent_once_a_later_load_is_asked_for() {
    let (mut state, speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&[HALF; 64]), 1.0);
    fill(&mut state, &control);
    // The engine's caller has asked for a second load, which the worker has not reached yet.
    control.loads_requested.store(2, Ordering::Release);
    assert_eq!(block(&speaker), vec![0.0; 4]);
    assert_eq!(control.frames_played.load(Ordering::Acquire), 0);
}

/// A track file that stops answering,
/// as a file does once its card's files were closed under the app.
struct GoneFile {
    /// The real file,
    /// read while it answers.
    file: std::fs::File,
    /// Whether reads fail now.
    /// `Arc<AtomicBool>` is a yes or no the test and the reader both hold.
    gone: Arc<std::sync::atomic::AtomicBool>,
    /// Whether,
    /// instead of failing,
    /// the reads answer that the file is over,
    /// as those of a file cut short do.
    cut: bool,
}

impl std::io::Read for GoneFile {
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // Error number 9 is the system's "bad file descriptor", which a read of the stand-in gets.
        if self.gone.load(Ordering::Acquire) {
            if self.cut {
                return Ok(0);
            }
            return Err(std::io::Error::from_raw_os_error(9));
        }
        return std::io::Read::read(&mut self.file, into);
    }
}

impl std::io::Seek for GoneFile {
    fn seek(
        &mut self,
        to: std::io::SeekFrom,
    ) -> std::io::Result<u64> {
        return std::io::Seek::seek(&mut self.file, to);
    }
}

impl monochromatic_audio_decode::source::MediaSource for GoneFile {
    fn is_seekable(&self) -> bool {
        return true;
    }

    fn byte_len(&self) -> Option<u64> {
        return self.file.metadata().ok().map(|found| return found.len());
    }
}

/// Pulls the output until the track is over or stops being played,
/// at most for the whole track.
fn drain(
    state: &mut WorkerState<FakeSpeaker>,
    speaker: &FakeSpeaker,
    control: &Control,
) {
    for _ in 0..TRACK_RATE * 4 {
        if control.ended.load(Ordering::Acquire) || !control.playing.load(Ordering::Acquire) {
            return;
        }
        let _ = block(speaker);
        fill(state, control);
    }
}

#[test]
fn a_read_that_fails_pauses_instead_of_ending_the_track() {
    let (mut state, speaker, control) = idle_worker();
    let gone = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let file = GoneFile {
        file: wav_track(&vec![HALF; TRACK_RATE as usize * 4]),
        gone: gone.clone(),
        cut: false,
    };

    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, file, 1.0);
    gone.store(true, Ordering::Release);
    fill(&mut state, &control);
    drain(&mut state, &speaker, &control);

    assert!(
        !control.ended.load(Ordering::Acquire),
        "a failed read is not the end of the track"
    );
    assert!(
        !control.playing.load(Ordering::Acquire),
        "the player is paused at the last sound heard"
    );
    // What Kotlin reads as "stopped for a failed read": the failure stands and its one pause has been taken.
    assert!(
        control.read_failed.load(Ordering::Acquire)
            && !control.pause_for_failed_read.load(Ordering::Acquire)
    );

    // The file answers again: what a play does (a seek to the second reached, then play) reads on from there.
    let heard =
        control.frames_played.load(Ordering::Acquire) + control.start_frame.load(Ordering::Acquire);
    gone.store(false, Ordering::Release);
    handle_seek(&mut state, &control, heard as f64 / f64::from(TRACK_RATE));
    control.playing.store(true, Ordering::Release);
    tend_output(&mut state, &control, Instant::now());
    fill(&mut state, &control);

    assert!(
        block(&speaker).iter().any(|sample| return *sample != 0.0),
        "the sound goes on"
    );
    assert!(!control.read_failed.load(Ordering::Acquire));
}

#[test]
fn a_read_that_fails_does_not_end_a_compressed_track_either() {
    // The committed tracks that are longer than what the reader takes in at once.
    for name in ["seek.flac", "seek.alac.m4a"] {
        let (mut state, speaker, control) = idle_worker();
        let gone = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let path = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../desktop-app/fixture"
        ))
        .join(name);
        let file = GoneFile {
            file: std::fs::File::open(path).expect("the committed track opens"),
            gone: gone.clone(),
            cut: false,
        };

        control.playing.store(true, Ordering::Release);
        handle_load(&mut state, &control, file, 1.0);
        gone.store(true, Ordering::Release);
        fill(&mut state, &control);
        drain(&mut state, &speaker, &control);

        assert!(
            !control.ended.load(Ordering::Acquire),
            "{name} ended on a failed read"
        );
        assert!(
            !control.playing.load(Ordering::Acquire),
            "{name} is not paused"
        );
    }
}

#[test]
fn a_file_cut_short_still_ends_the_track() {
    let (mut state, speaker, control) = idle_worker();
    let gone = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let file = GoneFile {
        file: wav_track(&vec![HALF; TRACK_RATE as usize * 4]),
        gone: gone.clone(),
        cut: true,
    };

    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, file, 1.0);
    gone.store(true, Ordering::Release);
    fill(&mut state, &control);
    drain(&mut state, &speaker, &control);

    assert!(control.ended.load(Ordering::Acquire));
}
