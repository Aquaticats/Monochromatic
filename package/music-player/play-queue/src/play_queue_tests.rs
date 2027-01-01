//! Tests of the shared play queue's mode,
//! page and shuffle behaviour.

use super::*;
use crate::Page;

/// One page with the given identity and positions in a four-track list.
fn page(
    identity: &str,
    positions: &[usize],
) -> Page {
    return Page {
        identity: identity.to_string(),
        scope: Scope::within(positions.iter().copied(), 4),
    };
}

/// Two two-track pages:
/// One holds 0 and 1,
/// Two holds 2 and 3.
fn two_pages(count: usize) -> Pages {
    return Pages::new(
        count,
        vec![
            Page {
                identity: "folder:One".to_string(),
                scope: Scope::within([0, 1], count),
            },
            Page {
                identity: "folder:Two".to_string(),
                scope: Scope::within([2, 3], count),
            },
        ],
    );
}

#[test]
fn shuffle_page_peek_is_dropped_when_the_displayed_page_changes() {
    let mut queue = PlayQueue::with_rng_seed(7);
    queue.install(two_pages(4));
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
    queue.install(two_pages(4));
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
    queue.install(two_pages(4));
    queue.set_page("folder:Two");
    queue.install(Pages::new(
        5,
        vec![
            page("folder:One", &[0, 1]),
            page("folder:Two", &[2, 3]),
            Page {
                identity: "folder:Three".to_string(),
                scope: Scope::within([4], 5),
            },
        ],
    ));
    assert_eq!(queue.page_scope().to_vec(), vec![2, 3]);
}

#[test]
fn removed_page_falls_back_to_the_page_at_its_place() {
    let mut queue = PlayQueue::with_rng_seed(5);
    queue.install(Pages::new(
        6,
        vec![
            Page {
                identity: "folder:One".to_string(),
                scope: Scope::within([0, 1], 6),
            },
            Page {
                identity: "folder:Two".to_string(),
                scope: Scope::within([2, 3], 6),
            },
            Page {
                identity: "folder:Three".to_string(),
                scope: Scope::within([4, 5], 6),
            },
        ],
    ));
    queue.set_page("folder:Three");
    queue.install(Pages::new(
        4,
        vec![
            Page {
                identity: "folder:One".to_string(),
                scope: Scope::within([0, 1], 4),
            },
            Page {
                identity: "folder:Two".to_string(),
                scope: Scope::within([2, 3], 4),
            },
        ],
    ));
    assert_eq!(queue.page_scope().to_vec(), vec![2, 3]);
}

#[test]
fn empty_queue_and_one_song_folder_answers() {
    let mut empty = PlayQueue::with_rng_seed(1);
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.current_index(), None);
    assert_eq!(empty.advance(true), None);
    assert_eq!(empty.advance(false), None);
    assert_eq!(empty.peek_next(true), None);
    assert_eq!(empty.prev(), None);
    assert_eq!(empty.first_in_scope(), None);
    assert_eq!(empty.rewind_scope(), None);
    assert!(empty.playback_order_range(0, 10).is_empty());
    empty.clear_selection();
    empty.install(Pages::new(0, Vec::new()));
    assert_eq!(empty.first_in_scope(), None);

    let mut one = PlayQueue::with_rng_seed(1);
    one.install(Pages::new(
        1,
        vec![Page {
            identity: "folder:Only".to_string(),
            scope: Scope::within([0], 1),
        }],
    ));
    one.play_index(0);
    one.set_playback_mode(PlaybackMode::InOrder);
    assert_eq!(one.advance(true), None);
    assert_eq!(one.current_index(), Some(0));
    assert_eq!(one.advance(false), Some(0));
    assert_eq!(one.rewind_scope(), Some(0));
    one.set_playback_mode(PlaybackMode::ShufflePage);
    assert_eq!(one.advance(true), Some(0));
}

#[test]
fn in_order_stops_at_a_natural_end_and_manual_next_wraps() {
    let mut queue = PlayQueue::with_rng_seed(1);
    queue.install(two_pages(4));
    queue.set_page("folder:One");
    queue.play_index(0);
    assert_eq!(queue.advance(true), Some(1));
    assert_eq!(queue.advance(true), None);
    assert_eq!(queue.current_index(), Some(1));
    assert_eq!(queue.advance(false), Some(0));
    assert_eq!(queue.prev(), Some(1));
    assert_eq!(queue.prev(), Some(0));
}

#[test]
fn repeat_replays_on_a_natural_end_only() {
    let mut queue = PlayQueue::with_rng_seed(1);
    queue.install(two_pages(4));
    queue.set_page("folder:One");
    queue.play_index(0);
    queue.set_playback_mode(PlaybackMode::Repeat);
    assert_eq!(queue.advance(true), Some(0));
    assert_eq!(queue.advance(false), Some(1));
    assert_eq!(queue.peek_next(true), Some(1));
}

#[test]
fn shuffle_page_plays_each_track_once_and_retraces_after_prev() {
    let mut queue = PlayQueue::with_rng_seed(9);
    queue.install(Pages::new(
        3,
        vec![Page {
            identity: "folder:One".to_string(),
            scope: Scope::within([0, 1, 2], 3),
        }],
    ));
    queue.set_page("folder:One");
    queue.play_index(0);
    queue.set_playback_mode(PlaybackMode::ShufflePage);
    let first = queue.advance(true).expect("first pick");
    let second = queue.advance(true).expect("second pick");
    assert_ne!(first, 0);
    assert_ne!(second, 0);
    assert_ne!(first, second);
    assert_eq!(queue.playback_order_len(), 3);
    assert_eq!(queue.prev(), Some(first));
    assert_eq!(queue.advance(false), Some(second));
    assert_eq!(queue.prev(), Some(first));
    assert_eq!(queue.prev(), Some(0));
    assert_eq!(queue.prev(), Some(0));
}

#[test]
fn shuffle_all_crosses_pages_while_shuffle_page_stays_in_the_folder() {
    let mut page_queue = PlayQueue::with_rng_seed(3);
    page_queue.install(two_pages(4));
    page_queue.set_page("folder:One");
    page_queue.play_index(0);
    page_queue.set_playback_mode(PlaybackMode::ShufflePage);
    assert_eq!(page_queue.advance(true), Some(1));
    let mut all_queue = PlayQueue::with_rng_seed(3);
    all_queue.install(two_pages(4));
    all_queue.set_page("folder:One");
    all_queue.play_index(0);
    all_queue.set_playback_mode(PlaybackMode::ShuffleAll);
    let mut seen: Vec<usize> = vec![0, all_queue.advance(true).expect("pick")];
    seen.push(all_queue.advance(true).expect("pick"));
    seen.push(all_queue.advance(true).expect("pick"));
    seen.sort_unstable();
    assert_eq!(seen, vec![0, 1, 2, 3]);
}

#[test]
fn changed_folder_keeps_current_then_natural_end_enters_the_new_folder() {
    let mut queue = PlayQueue::with_rng_seed(1);
    queue.install(two_pages(4));
    queue.set_page("folder:One");
    queue.play_index(0);
    queue.set_page("folder:Two");
    assert_eq!(queue.current_index(), Some(0));
    assert_eq!(queue.first_in_scope(), Some(2));
    assert_eq!(queue.advance(true), Some(2));
    assert_eq!(queue.advance(true), Some(3));
    assert_eq!(queue.advance(true), None);
    assert_eq!(queue.rewind_scope(), Some(2));
    assert_eq!(queue.prev(), Some(3));
}

#[test]
fn restore_preserves_the_displayed_page_and_move_cursor_stays_in_history() {
    let mut queue = PlayQueue::with_rng_seed(1);
    queue.install(two_pages(4));
    queue.set_page("folder:Two");
    assert_eq!(queue.restore_index_preserving_page(2), Some(2));
    assert_eq!(queue.current_index(), Some(2));
    assert_eq!(queue.page_scope().to_vec(), vec![2, 3]);
    assert_eq!(queue.restore_index_preserving_page(4), None);
    assert_eq!(queue.move_cursor_to(1), Some(3));
    assert_eq!(queue.cursor_position(), Some(1));
    assert_eq!(queue.move_cursor_to(2), None);
    assert_eq!(queue.move_cursor_to(4), None);
}

#[test]
fn clear_selection_keeps_the_list_and_play_index_switches_page() {
    let mut queue = PlayQueue::with_rng_seed(1);
    queue.install(two_pages(4));
    queue.set_page("folder:One");
    queue.clear_selection();
    assert_eq!(queue.len(), 4);
    assert_eq!(queue.current_index(), None);
    assert_eq!(queue.playback_order_len(), 0);
    assert_eq!(queue.play_index(2), Some(2));
    assert_eq!(queue.page_scope().to_vec(), vec![2, 3]);
    assert_eq!(queue.first_in_scope(), Some(2));
}

#[test]
fn a_million_song_shuffle_start_keeps_one_slot_until_advanced() {
    let count: usize = 1_000_000;
    let mut queue = PlayQueue::with_rng_seed(1);
    queue.install(Pages::new(
        count,
        vec![Page {
            identity: "folder:All".to_string(),
            scope: Scope::whole(count),
        }],
    ));
    queue.set_playback_mode(PlaybackMode::ShuffleAll);
    queue.play_index(0);
    assert_eq!(queue.playback_order_len(), 1);
    let next = queue.advance(true).expect("a pick over the whole library");
    assert_ne!(next, 0);
    assert_eq!(queue.playback_order_len(), 2);
}

#[test]
fn worth_reading_ahead_names_what_can_start_next_and_never_the_playing_track() {
    let mut queue = PlayQueue::with_rng_seed(1);
    assert_eq!(queue.peek_worth_reading_ahead(), None);
    queue.install(two_pages(4));
    queue.set_page("folder:One");
    queue.play_index(0);
    assert_eq!(queue.peek_worth_reading_ahead(), Some(1));
    queue.set_playback_mode(PlaybackMode::Repeat);
    assert_eq!(queue.peek_worth_reading_ahead(), Some(1));
    queue.play_index(1);
    assert_eq!(queue.peek_worth_reading_ahead(), Some(0));
    queue.set_playback_mode(PlaybackMode::InOrder);
    queue.set_page("folder:One");
    queue.play_index(1);
    assert_eq!(queue.peek_worth_reading_ahead(), Some(0));
}
