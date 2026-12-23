//! Tests for the arithmetic that makes a seek land exactly.

use super::{
    LastSound,
    drop_before_the_place,
    seek_to_before_the_place,
};

// The frames before the place go, the frames from the place on stay, and nothing later is touched.
#[test]
fn a_packet_is_cut_at_the_place() {
    let mut place = Some(12);
    let early = drop_before_the_place(&mut place, 8, vec![0.0; 4], 2);
    assert!(early.is_empty());
    assert_eq!(place, Some(12));
    let across = drop_before_the_place(&mut place, 10, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 2);
    assert_eq!(across, vec![5.0, 6.0]);
    assert_eq!(place, None);
    let later = drop_before_the_place(&mut place, 0, vec![7.0, 8.0], 2);
    assert_eq!(later, vec![7.0, 8.0]);
}

// A packet that begins after the place is kept whole.
#[test]
fn a_packet_after_the_place_is_kept_whole() {
    let mut place = Some(3);
    let kept = drop_before_the_place(&mut place, 5, vec![1.0, 2.0], 1);
    assert_eq!(kept, vec![1.0, 2.0]);
    assert_eq!(place, None);
}

// Records the frames a reader was asked for, at 1000 Hz, where the pre-roll is 80 frames.
fn asked_frames(
    place: i64,
    highest: Option<i64>,
    answer: impl Fn(i64) -> Result<i64, ()>,
) -> (Vec<i64>, Result<(), ()>) {
    let mut asked = Vec::new();
    let result = seek_to_before_the_place(place, 1000, 0, highest, |frame| {
        asked.push(frame);
        return answer(frame);
    });
    return (asked, result);
}

// The reader is asked one pre-roll early, never before its first frame and never past the end.
#[test]
fn the_reader_is_asked_for_one_pre_roll_before_the_place() {
    assert_eq!(asked_frames(500, None, |frame| return Ok(frame)).0, vec![420]);
    assert_eq!(asked_frames(30, None, |frame| return Ok(frame)).0, vec![0]);
    assert_eq!(asked_frames(5000, Some(600), |frame| return Ok(frame)).0, vec![520]);
}

// A reader that lands after the place is asked again from further back until it does not.
#[test]
fn a_reader_that_lands_after_the_place_is_asked_again_from_further_back() {
    let (asked, result) = asked_frames(500, None, |frame| return Ok(frame + 200));
    assert_eq!(asked, vec![420, 260]);
    assert_eq!(result, Ok(()));
}

// A reader that always overshoots ends at its first frame, and one that always refuses gives its error.
#[test]
fn the_tries_end_at_the_first_frame() {
    let (asked, result) = asked_frames(500, None, |_frame| return Ok(900));
    assert_eq!(asked, vec![420, 260, 0]);
    assert_eq!(result, Ok(()));
    let (refused, error) = asked_frames(500, None, |_frame| return Err(()));
    assert_eq!(refused, vec![420, 260, 0]);
    assert_eq!(error, Err(()));
}

// A place inside the last sound, or at most one pre-roll after it, needs no seek; any other does.
#[test]
fn a_place_near_the_last_sound_is_answered_from_it() {
    let mut last = LastSound::default();
    assert_eq!(last.from(0, 1000), None);
    last.remember(10, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 2);
    assert_eq!(last.from(9, 1000), None);
    assert_eq!(last.from(11, 1000), Some(vec![3.0, 4.0, 5.0, 6.0]));
    assert_eq!(last.from(13, 1000), Some(Vec::new()));
    assert_eq!(last.from(93, 1000), Some(Vec::new()));
    assert_eq!(last.from(94, 1000), None);
    last.forget();
    assert_eq!(last.from(11, 1000), None);
}
