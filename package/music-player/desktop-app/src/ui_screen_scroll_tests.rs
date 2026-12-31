//! Tests for the scroll request rules in `ui_screen_scroll`.

use super::*;
use crate::ui_screen_view::view;
use row_templates::template_model::TrackFields;

/// What:
/// `no_supporting_line` is the supporting-line function that never shows text.
fn no_supporting_line(_track: &TrackFields) -> Option<String> {
    return None;
}

/// What:
/// `list_row(kind, supporting, current)` builds one plain list row for the offset cases.
/// Why:
/// only the kind,
/// the second line and the current flag decide a row's height and the playing position.
fn list_row(
    kind: i32,
    supporting: &str,
    current: bool,
) -> ListRow {
    return ListRow {
        kind,
        title: String::new(),
        supporting: supporting.to_string(),
        current,
        index: -1,
    };
}

/// What:
/// `state_with_queue(names, current)` builds a state over the given queue,
/// with no page selected yet.
/// Why:
/// the scroll cases need only the queue,
/// the playing index and the request fields.
fn state_with_queue(
    names: &[&str],
    current: Option<usize>,
) -> ScreenState {
    return ScreenState {
        names: std::sync::Arc::new(names.iter().map(|name| return name.to_string()).collect()),
        current_index: current,
        ..ScreenState::default()
    };
}

/// What:
/// `project_once` projects the state once and runs the request decision,
/// the way the window's projection does.
/// Why:
/// the request depends on the state the previous projection left behind,
/// so the cases call it in sequence.
fn project_once(state: &mut ScreenState) -> Option<ScrollRequest> {
    let screen = view(state, &no_supporting_line);
    return next_scroll_request(state, &screen);
}

/// What:
/// `live_folder_rows` is a folder with a loose track,
/// a subfolder header and the playing track inside it.
/// Why:
/// the header sits between the two tracks,
/// so the playing row and its folder header have different offsets.
fn live_folder_rows() -> Vec<ListRow> {
    return vec![
        list_row(0, "", false),
        list_row(1, "1 track", false),
        list_row(0, "", true),
    ];
}

#[test]
fn decide_first_projection_with_rows_reveals_the_playing_row() {
    let request = decide_scroll_request(ScrollInput {
        pending: None,
        previous_page_key: None,
        page_key: "a",
        rows_empty: false,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, Some(ScrollRequest::PlayingRow));
}

#[test]
fn decide_first_projection_without_rows_requests_nothing() {
    let request = decide_scroll_request(ScrollInput {
        pending: None,
        previous_page_key: None,
        page_key: "",
        rows_empty: true,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, None);
}

#[test]
fn decide_same_page_requests_nothing() {
    let request = decide_scroll_request(ScrollInput {
        pending: None,
        previous_page_key: Some("a"),
        page_key: "a",
        rows_empty: false,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, None);
}

#[test]
fn decide_a_different_page_scrolls_to_the_top() {
    let request = decide_scroll_request(ScrollInput {
        pending: None,
        previous_page_key: Some("a"),
        page_key: "b",
        rows_empty: false,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, Some(ScrollRequest::Top));
}

#[test]
fn decide_a_different_page_without_rows_requests_nothing() {
    let request = decide_scroll_request(ScrollInput {
        pending: None,
        previous_page_key: Some("a"),
        page_key: "b",
        rows_empty: true,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, None);
}

#[test]
fn decide_an_explicit_request_wins_over_a_page_change() {
    let request = decide_scroll_request(ScrollInput {
        pending: Some(ScrollRequest::PlayingFolder),
        previous_page_key: Some("a"),
        page_key: "b",
        rows_empty: false,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, Some(ScrollRequest::PlayingFolder));
}

#[test]
fn decide_an_explicit_request_wins_over_the_first_projection() {
    let request = decide_scroll_request(ScrollInput {
        pending: Some(ScrollRequest::Top),
        previous_page_key: None,
        page_key: "a",
        rows_empty: false,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, Some(ScrollRequest::Top));
}

#[test]
fn decide_an_explicit_request_is_kept_even_without_rows() {
    let request = decide_scroll_request(ScrollInput {
        pending: Some(ScrollRequest::PlayingRow),
        previous_page_key: Some("a"),
        page_key: "a",
        rows_empty: true,
        playing_row_shown: false,
        startup_done: true,
    });
    assert_eq!(request, Some(ScrollRequest::PlayingRow));
}

#[test]
fn projection_reveals_the_playing_row_on_the_first_rows() {
    let mut state = state_with_queue(&["Abba/one.mp3", "Abba/two.mp3"], Some(1));
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
}

#[test]
fn changing_the_playing_track_alone_requests_nothing() {
    let mut state = state_with_queue(&["Abba/one.mp3", "Abba/two.mp3"], Some(1));
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
    state.current_index = Some(0);
    assert_eq!(project_once(&mut state), None);
    state.current_index = Some(1);
    assert_eq!(project_once(&mut state), None);
}

#[test]
fn changing_the_selected_page_scrolls_to_the_top() {
    let mut state = state_with_queue(&["Abba/one.mp3", "Beta/two.mp3"], None);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
    let beta_key = state
        .current_pages()
        .page(1)
        .map(|page| return page.identity.clone())
        .unwrap_or_default();
    state.selected_key = beta_key;
    assert_eq!(project_once(&mut state), Some(ScrollRequest::Top));
    assert_eq!(project_once(&mut state), None);
}

#[test]
fn empty_projections_leave_the_first_reveal_for_the_first_rows() {
    let mut state = state_with_queue(&[], None);
    assert_eq!(project_once(&mut state), None);
    state.names = std::sync::Arc::new(vec!["Abba/one.mp3".to_string(), "Abba/two.mp3".to_string()]);
    state.current_index = Some(1);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
}

#[test]
fn explicit_request_wins_over_a_page_change_and_is_cleared() {
    let mut state = state_with_queue(&["Abba/one.mp3", "Beta/two.mp3"], None);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
    let beta_key = state
        .current_pages()
        .page(1)
        .map(|page| return page.identity.clone())
        .unwrap_or_default();
    state.selected_key = beta_key;
    state.scroll_request = Some(ScrollRequest::PlayingFolder);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingFolder));
    assert_eq!(state.scroll_request, None);
    assert_eq!(project_once(&mut state), None);
}

#[test]
fn explicit_request_is_cleared_when_the_queue_is_empty() {
    let mut state = state_with_queue(&[], None);
    state.scroll_request = Some(ScrollRequest::Top);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::Top));
    assert_eq!(state.scroll_request, None);
}

#[test]
fn a_restored_track_that_arrives_after_the_rows_is_revealed_once() {
    let mut state = state_with_queue(&["Abba/one.mp3", "Abba/two.mp3"], None);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
    assert!(!state.startup_reveal_done);
    state.current_index = Some(1);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
    assert!(state.startup_reveal_done);
    state.current_index = Some(0);
    assert_eq!(project_once(&mut state), None);
}

#[test]
fn a_track_started_after_the_user_acted_is_not_revealed() {
    let mut state = state_with_queue(&["Abba/one.mp3", "Abba/two.mp3"], None);
    assert_eq!(project_once(&mut state), Some(ScrollRequest::PlayingRow));
    state.startup_reveal_done = true;
    state.current_index = Some(1);
    assert_eq!(project_once(&mut state), None);
}

// ---- the layout of the whole list, which the pane that builds only the rows on screen asks for ----

/// What:
/// `one_line_row_height` gives the height of a one-line row of its kind and second line.
/// Why:
/// the layout tests build their tops from the same row height rule the list draws with.
fn one_line_row_height(row: &ListRow) -> f32 {
    let metrics: TrackTextMetrics = track_text_metrics();
    return row_height_with_lines(
        row,
        RowLines {
            title: 1,
            supporting: u8::from(!row.supporting.is_empty()),
            title_cut: false,
            supporting_cut: false,
        },
        &metrics,
    );
}

/// What:
/// `tops_of` sums the one-line row heights into the row tops.
/// Why:
/// the binary search tests need a top for every row.
fn tops_of(rows: &[ListRow]) -> Vec<f32> {
    let mut tops: Vec<f32> = vec![0.0];
    let mut top: f32 = 0.0;
    for row in rows {
        top += one_line_row_height(row);
        tops.push(top);
    }
    return tops;
}

#[test]
fn tops_of_lists_where_every_row_starts_and_ends_with_the_content_height() {
    let rows = [
        list_row(0, "", false),
        list_row(1, "2 tracks", false),
        list_row(0, "4:35", false),
        list_row(0, "", true),
    ];
    let after_first = one_line_row_height(&rows[0]);
    let after_header = after_first + one_line_row_height(&rows[1]);
    let after_two_line = after_header + one_line_row_height(&rows[2]);
    let after_last = after_two_line + one_line_row_height(&rows[3]);
    assert_eq!(
        tops_of(&rows),
        vec![0.0, after_first, after_header, after_two_line, after_last]
    );
}

#[test]
fn tops_of_an_empty_list_is_just_the_start() {
    assert_eq!(tops_of(&[]), vec![0.0]);
}

#[test]
fn row_at_px_finds_the_row_that_contains_an_offset() {
    let rows = [
        list_row(0, "", false),
        list_row(1, "2 tracks", false),
        list_row(0, "4:35", false),
        list_row(0, "", true),
    ];
    let tops = tops_of(&rows);
    assert_eq!(row_at_px(&tops, tops[0]), 0);
    assert_eq!(row_at_px(&tops, tops[1] - 0.1), 0);
    assert_eq!(
        row_at_px(&tops, tops[1]),
        1,
        "a row starts exactly at its top"
    );
    assert_eq!(row_at_px(&tops, tops[2] - 0.1), 1);
    assert_eq!(row_at_px(&tops, tops[2]), 2);
    assert_eq!(row_at_px(&tops, tops[4] - 0.1), 3);
}

#[test]
fn row_at_px_clamps_a_bounce_above_the_list_and_a_scroll_past_the_end() {
    let rows = [list_row(0, "", false), list_row(1, "1 track", false)];
    let tops = tops_of(&rows);
    assert_eq!(
        row_at_px(&tops, -30.0),
        0,
        "above the list is the first row"
    );
    assert_eq!(
        row_at_px(&tops, tops[2]),
        1,
        "the end of the content is the last row"
    );
    assert_eq!(row_at_px(&tops, 5000.0), 1);
}

#[test]
fn row_at_px_of_an_empty_list_is_the_first_row() {
    assert_eq!(row_at_px(&[0.0], 10.0), 0);
    assert_eq!(row_at_px(&[], 10.0), 0);
}

#[test]
fn top_of_px_gives_the_start_of_a_row_and_the_end_of_the_content_past_the_last() {
    let rows = [list_row(0, "", false), list_row(1, "1 track", false)];
    let tops = tops_of(&rows);
    assert_eq!(top_of_px(&tops, 0), tops[0]);
    assert_eq!(top_of_px(&tops, 1), tops[1]);
    assert_eq!(top_of_px(&tops, 2), tops[2]);
    assert_eq!(top_of_px(&tops, 9), tops[2]);
    assert_eq!(top_of_px(&[], 3), 0.0);
}

#[test]
fn row_at_px_and_top_of_px_agree_with_the_sum_of_row_heights_on_a_hundred_thousand_rows() {
    // Mixed heights: a header every 50 rows, a second line on every third track.
    let rows: Vec<ListRow> = (0..100_000)
        .map(|position| {
            return if position % 50 == 0 {
                list_row(1, "50 tracks", false)
            } else if position % 3 == 0 {
                list_row(0, "3:00", false)
            } else {
                list_row(0, "", false)
            };
        })
        .collect();
    let tops = tops_of(&rows);
    assert_eq!(tops.len(), rows.len() + 1);
    for index in [0_usize, 1, 49, 50, 51, 777, 50_000, 99_999] {
        let expected: f32 = rows[..index].iter().map(one_line_row_height).sum();
        assert_eq!(
            top_of_px(&tops, index),
            expected,
            "the top of row {index}"
        );
        assert_eq!(
            row_at_px(&tops, top_of_px(&tops, index) + 0.5),
            index,
            "the row at the top of row {index}"
        );
    }
}
