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
    let (none, skipped_all) =
        opus_audible_samples(&scratch, frames, channels, &mut more_than_packet, 0, 0);
    assert_eq!(more_than_packet, 9 - frames);
    assert_eq!(skipped_all, frames);
    assert!(none.is_empty());
}

#[test]
fn overlapping_pre_skip_and_start_trim_are_cut_once_and_pre_skip_counts_down() {
    let scratch = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let channels = 2_usize;
    let frames = scratch.len() / channels;
    let mut pre_skip = 2_usize;
    let (kept, skipped) = opus_audible_samples(&scratch, frames, channels, &mut pre_skip, 1, 0);
    assert_eq!(pre_skip, 0, "the pre-skip went down by the frames cut");
    assert_eq!(skipped, 2, "the larger of pre-skip and start trim cut once");
    assert_eq!(kept, &[5.0_f32, 6.0, 7.0, 8.0]);

    let mut larger_trim_pre_skip = 1_usize;
    let (larger_trim_kept, larger_trim_skipped) =
        opus_audible_samples(&scratch, frames, channels, &mut larger_trim_pre_skip, 2, 0);
    assert_eq!(
        larger_trim_pre_skip, 0,
        "a larger start trim clears the smaller pre-skip"
    );
    assert_eq!(larger_trim_skipped, 2);
    assert_eq!(larger_trim_kept, &[5.0_f32, 6.0, 7.0, 8.0]);
}

#[test]
fn pre_skip_spans_several_packets() {
    let packet = [1.0_f32, 2.0, 3.0];
    let channels = 1_usize;
    let frames = packet.len() / channels;
    let mut pre_skip = 5_usize;
    let (first, skipped_first) =
        opus_audible_samples(&packet, frames, channels, &mut pre_skip, 0, 0);
    assert_eq!(pre_skip, 2);
    assert_eq!(skipped_first, 3);
    assert!(first.is_empty());

    let (second, skipped_second) =
        opus_audible_samples(&packet, frames, channels, &mut pre_skip, 0, 0);
    assert_eq!(pre_skip, 0);
    assert_eq!(skipped_second, 2);
    assert_eq!(second, &[3.0_f32]);

    let (third, skipped_third) =
        opus_audible_samples(&packet, frames, channels, &mut pre_skip, 0, 0);
    assert_eq!(pre_skip, 0);
    assert_eq!(skipped_third, 0);
    assert_eq!(third, &[1.0_f32, 2.0, 3.0]);
}

#[test]
fn start_and_end_trims_cut_the_edges() {
    let scratch = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let channels = 2_usize;
    let frames = scratch.len() / channels;
    let mut pre_skip = 0_usize;
    let (kept, skipped) = opus_audible_samples(&scratch, frames, channels, &mut pre_skip, 1, 1);
    assert_eq!(pre_skip, 0);
    assert_eq!(skipped, 1);
    assert_eq!(kept, &[3.0_f32, 4.0, 5.0, 6.0]);
}

#[test]
fn trims_never_borrow_past_the_packet_edges() {
    let scratch = [1.0_f32, 2.0, 3.0, 4.0];
    let channels = 1_usize;
    let frames = scratch.len() / channels;
    let mut pre_skip = 0_usize;
    let (kept, skipped) = opus_audible_samples(&scratch, frames, channels, &mut pre_skip, 1, 2);
    assert_eq!(skipped, 1);
    assert_eq!(kept, &[2.0_f32]);
    let mut past_pre_skip = 0_usize;
    let (none, skipped_past) =
        opus_audible_samples(&scratch, frames, channels, &mut past_pre_skip, 1, 99);
    assert_eq!(skipped_past, 1);
    assert!(none.is_empty());
}
