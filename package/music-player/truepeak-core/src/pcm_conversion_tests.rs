//! Unit tests for the shared Opus audible-sample slice step.

use super::*;

#[test]
fn pre_skip_drops_only_its_frames_and_then_releases_the_slice() {
    let scratch = [0.1_f32, 0.2, 0.3, 0.4, 0.5, 0.6];
    let mut pre_skip = 2_usize;
    let first = opus_audible_samples(&scratch, 3, 2, &mut pre_skip);
    assert_eq!(pre_skip, 0);
    assert_eq!(first, &[0.5_f32, 0.6]);

    let mut more_than_packet = 9_usize;
    let none = opus_audible_samples(&scratch, 3, 2, &mut more_than_packet);
    assert_eq!(more_than_packet, 6);
    assert!(none.is_empty());
}
