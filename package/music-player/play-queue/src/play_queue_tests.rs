//! Tests of the shared play queue's mode,
//! page and shuffle behaviour.

use super::*;
use crate::Page;

/// One page with the given identity and positions.
fn page(
    identity: &str,
    positions: &[usize],
) -> Page {
    return Page {
        identity: identity.to_string(),
        scope: Scope::within(positions.iter().copied(), 100),
    };
}

#[test]
fn shuffle_page_peek_is_dropped_when_the_displayed_page_changes() {
    let mut queue = PlayQueue::with_rng_seed(7);
    queue.install(Pages::new(
        4,
        vec![page("folder:One", &[0, 1]), page("folder:Two", &[2, 3])],
    ));
    queue.set_page_scope(vec![0, 1]);
    queue.play_index(0);
    queue.set_playback_mode(PlaybackMode::ShufflePage);
    assert_eq!(queue.peek_next(true), Some(1));
    queue.set_page_scope(vec![2, 3]);
    let next = queue.advance(false).expect("a track after the page change");
    assert!(
        next == 2 || next == 3,
        "next played track {next} from the folder that was shown before"
    );
}

#[test]
fn shuffle_all_peek_survives_a_page_change() {
    let mut queue = PlayQueue::with_rng_seed(11);
    queue.install(Pages::new(
        4,
        vec![page("folder:One", &[0, 1]), page("folder:Two", &[2, 3])],
    ));
    queue.set_page_scope(vec![0, 1]);
    queue.play_index(0);
    queue.set_playback_mode(PlaybackMode::ShuffleAll);
    let peeked = queue.peek_next(true).expect("a pick over the whole queue");
    queue.set_page_scope(vec![2, 3]);
    assert_eq!(queue.advance(false), Some(peeked));
}

#[test]
fn install_keeps_the_page_by_identity_across_a_rescan() {
    let mut queue = PlayQueue::with_rng_seed(5);
    queue.install(Pages::new(
        4,
        vec![page("folder:One", &[0, 1]), page("folder:Two", &[2, 3])],
    ));
    queue.set_page("folder:Two");
    queue.install(Pages::new(
        5,
        vec![
            page("folder:One", &[0, 1]),
            page("folder:Two", &[2, 3]),
            page("folder:Three", &[4]),
        ],
    ));
    assert_eq!(queue.page_scope().to_vec(), vec![2, 3]);
}
