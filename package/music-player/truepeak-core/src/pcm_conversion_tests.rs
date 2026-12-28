//! Unit tests for the shared Opus audible-sample slice step.

use super::*;

#[test]
fn pre_skip_drops_only_its_frames_and_then_releases_the_slice() {
    let scratch = [0.1_f32, 0.2, 0.3, 0.4, 0.5, 0.6];
    let channels = 2_usize;
    let frames = scratch.len() / channels;
    let mut pre_skip = 2_usize;
    let (first, skipped) = opus_audible_samples(&scratch, frames, channels, &mut pre_skip, 0, 0);
    assert_eq!(pre_skip, 0);
    assert_eq!(skipped, 2);
    assert_eq!(first, &[0.5_f32, 0.6]);

    let mut more_than_packet = 9_usize;
    let (none, skipped) =
        opus_audible_samples(&scratch, frames, channels, &mut more_than_packet, 0, 0);
    assert_eq!(more_than_packet, 9 - frames);
    assert_eq!(skipped, frames);
    assert!(none.is_empty());
}

#[test]
fn start_and_end_trims_cut_the_edges_and_report_the_front_skipped_frames() {
    let scratch = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let channels = 2_usize;
    let frames = scratch.len() / channels;
    let mut pre_skip = 1_usize;
    let (kept, skipped) =
        opus_audible_samples(&scratch, frames, channels, &mut pre_skip, 1, 1);
    assert_eq!(pre_skip, 0);
    assert_eq!(skipped, 2, "one pre-skip frame and one start-trim frame");
    assert_eq!(kept, &[5.0_f32, 6.0]);
}

#[test]
fn trims_never_borrow_past_the_packet_edges() {
    let scratch = [1.0_f32, 2.0, 3.0, 4.0];
    let channels = 1_usize;
    let frames = scratch.len() / channels;
    let mut pre_skip = 0_usize;
    let (kept, skipped) =
        opus_audible_samples(&scratch, frames, channels, &mut pre_skip, 1, 2);
    assert_eq!(skipped, 1);
    assert_eq!(kept, &[2.0_f32]);
    let mut pre_skip = 0_usize;
    let (none, skipped) =
        opus_audible_samples(&scratch, frames, channels, &mut pre_skip, 1, 99);
    assert_eq!(skipped, 1);
    assert!(none.is_empty());
}
