//! Tests of the UniFFI queue surface.

use super::*;
use crate::PlaybackMode;

#[test]
fn shared_queue_installs_a_whole_library_and_answers_in_batches() {
    let queue = SharedPlayQueue::new(Some(7));
    queue.install_pages(
        4,
        vec![
            QueuePage {
                identity: "folder:One".to_string(),
                indices: vec![0, 1],
            },
            QueuePage {
                identity: "folder:Two".to_string(),
                indices: vec![2, 3],
            },
        ],
    );
    assert_eq!(queue.page_count(), 2);
    assert_eq!(queue.page_identity(0), Some("folder:One".to_string()));
    assert_eq!(queue.page_identity(2), None);
    assert!(queue.page_scope_indices().is_empty());
    assert_eq!(queue.page_scope_first(), None);
    assert_eq!(queue.play_index(0), Some(0));
    assert_eq!(queue.page_scope_indices(), vec![0, 1]);
    assert_eq!(queue.page_scope_first(), Some(0));
    queue.set_playback_mode(PlaybackMode::ShufflePage);
    assert_eq!(queue.playback_mode(), PlaybackMode::ShufflePage);
    assert_eq!(queue.peek_next(true), Some(1));
    assert_eq!(queue.advance(true), Some(1));
    assert_eq!(queue.playback_order_range(0, 2), vec![0, 1]);
    assert_eq!(queue.current_index(), Some(1));
    assert_eq!(queue.page_scope_indices(), vec![0, 1]);
    assert_eq!(queue.set_page("folder:Two".to_string()), ());
    assert_eq!(queue.page_scope_indices(), vec![2, 3]);
    assert_eq!(queue.page_scope_first(), Some(2));
    assert_eq!(queue.set_page("missing".to_string()), ());
    assert_eq!(queue.page_scope_indices(), vec![2, 3]);
    assert_eq!(queue.set_page_scope(vec![0, 1]), ());
    assert_eq!(queue.move_cursor_to(0), Some(0));
    assert_eq!(queue.cursor_position(), Some(0));
    assert_eq!(queue.clear_selection(), ());
    assert_eq!(queue.current_index(), None);
    assert_eq!(queue.first_in_scope(), Some(0));
    assert_eq!(queue.restore_index_preserving_page(1), Some(1));
}

#[test]
fn stored_mode_names_round_trip_through_the_surface() {
    for mode in [
        PlaybackMode::Repeat,
        PlaybackMode::InOrder,
        PlaybackMode::ShufflePage,
        PlaybackMode::ShuffleAll,
    ] {
        let name = playback_mode_stored_name(mode);
        assert_eq!(playback_mode_from_stored_name(name), mode);
    }
    assert_eq!(
        playback_mode_from_stored_name("unknown".to_string()),
        PlaybackMode::InOrder
    );
}
