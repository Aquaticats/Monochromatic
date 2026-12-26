//! Controls for the service's settling of held commits.
use super::*;

#[test]
fn the_fallback_pause_grows_and_has_an_upper_bound() {
    let mut service: HeldService = HeldService::at_start(&[]);
    let mut seen: Vec<Duration> = Vec::new();
    for _ in 0..10 {
        service.grow();
        seen.push(service.fallback);
    }
    assert_eq!(seen[0], HELD_LOCK_POLL_FIRST.saturating_mul(2));
    assert_eq!(*seen.last().expect("a pause"), HELD_LOCK_POLL_LARGEST);
}
