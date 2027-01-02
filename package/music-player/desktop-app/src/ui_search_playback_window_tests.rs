//! Window tests that Search marks the track the player holds now,
//! after the next song starts,
//! a pause,
//! a song not among the results,
//! a library read again with new song numbers,
//! and a move to the trash with its Undo.
//!
//! What:
//! each test drives the real window on the software renderer with the real Search service,
//! the real deck button,
//! and the engine updates the application applies.
//! Why:
//! the mark is a drawn bar and soft fill and a spoken selected state and description,
//! so only the composed window shows whether both follow the selected track.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
    ElementQuery,
};
use music_player::command::Update;
use music_player::keymap::ShortcutAction;
use music_player::search_service::SearchAnswer;
use search_core::search_results::{
    SearchResult,
    SearchResultKind,
    SearchState,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};

use super::ui_window_thread_cost_tests::{
    Cost,
    cost_of,
};
use crate::AppWindow;
use crate::ui_render_support::{
    Frame,
    Rendered,
    box_of,
};
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    settle,
    tap,
};

/// How long a test waits for the Search service's answer.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;
/// The query that matches every invented song title.
const QUERY: &str = "lantern";
/// The first invented song's spoken title prefix.
const FIRST: &str = "Lantern One";
/// The second invented song's spoken title prefix.
const SECOND: &str = "Lantern Two";
/// The title of the song the query does not match.
const OTHER: &str = "Other Tune";

/// What:
/// `song_names` builds `count` invented names whose titles contain `QUERY`.
/// Why:
/// each case needs matching rows and a playing song found by its spoken title.
/// In TS you'd write (pseudocode):
/// ```ts
/// const songNames = (count: number) => Array.from({ length: count }, (_, n) => `Aster Vale/Lantern ${String(n).padStart(2, "0")}.flac`);
/// ```
fn song_names(count: usize) -> Vec<String> {
    return (0..count)
        .map(|number| return format!("Aster Vale/Lantern {number:02}.flac"))
        .collect();
}

/// What:
/// `two_lists` builds the paths and names updates for one folder.
/// Why:
/// the queue update also feeds the Search service.
/// In TS you'd write (pseudocode):
/// ```ts
/// const twoLists = (names: string[]) => [library(names), queue(names)];
/// ```
fn two_lists(names: &[String]) -> (Update, Update) {
    // Each name becomes an owned path under the invented root.
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    // The engine sends paths before names.
    return (
        Update::Library(paths.into()),
        Update::Queue(names.to_vec().into()),
    );
}

/// What:
/// `pump_until` applies waiting Search answers until `done` is true.
/// Why:
/// the service answers on a worker thread and the software renderer runs no event loop.
/// In TS you'd write (pseudocode):
/// ```ts
/// function pumpUntil(rendered, inbox, done) { ... }
/// ```
fn pump_until(
    rendered: &Rendered,
    inbox: &Arc<Mutex<Vec<SearchAnswer>>>,
    done: impl Fn(&AppWindow) -> bool,
) {
    // The deadline keeps a broken Search from hanging the test.
    let deadline: Instant = Instant::now() + PATIENCE;
    loop {
        // Take the waiting answers without holding the lock while the window changes.
        let waiting: Vec<SearchAnswer> = match inbox.lock() {
            Ok(mut held) => std::mem::take(&mut *held),
            Err(_error) => Vec::new(),
        };
        // Each answer takes the application's own path into the window.
        for answer in waiting {
            crate::ui_search_apply::apply_answer(&rendered.app, answer);
        }
        // The expected state ends the wait after settling.
        if done(&rendered.app) {
            rendered.wait(200);
            return;
        }
        // A missing answer is named instead of hanging.
        assert!(
            Instant::now() < deadline,
            "the Search service never reached the expected state"
        );
        // Let the worker run before the next poll.
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
/// `search_window` builds a rendered window with `names`,
/// installs Search,
/// and plays `playing`.
/// Why:
/// every case starts from the same real window with Search installed.
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchWindow(width, names, playing) { ... }
/// ```
fn search_window(
    width: usize,
    names: &[String],
    playing: Option<usize>,
) -> (Rendered, Arc<Mutex<Vec<SearchAnswer>>>) {
    // The real window on the software renderer gives pixels and accessible elements.
    let rendered: Rendered = Rendered::new(width, 900);
    // The inbox crosses the worker thread's answers to the test thread.
    let inbox: Arc<Mutex<Vec<SearchAnswer>>> = Arc::new(Mutex::new(Vec::new()));
    // The second owner goes into the delivery callback.
    let sink: Arc<Mutex<Vec<SearchAnswer>>> = Arc::clone(&inbox);
    // Install the rows model and start the Search service.
    crate::ui_search::install(&rendered.app, move |answer| {
        if let Ok(mut held) = sink.lock() {
            held.push(answer);
        }
    });
    // The queue update feeds the Search service.
    let (library, queue): (Update, Update) = two_lists(names);
    // Paths arrive before names.
    crate::ui_screen::apply_update(&rendered.app, &library);
    crate::ui_screen::apply_update(&rendered.app, &queue);
    // A given current song is selected and playing.
    if let Some(index) = playing {
        crate::ui_screen::apply_update(
            &rendered.app,
            &Update::NowPlaying {
                index: Some(index),
                name: names[index].clone(),
                duration: 200.0,
            },
        );
        crate::ui_screen::apply_update(&rendered.app, &Update::Playing(true));
    }
    // Settle the queue projection before Search opens.
    rendered.wait(100);
    return (rendered, inbox);
}

/// What:
/// `open_search_with_query` opens Search with its shortcut and waits for `rows` results.
/// Why:
/// every case starts from the ranked Search page a listener sees.
/// In TS you'd write (pseudocode):
/// ```ts
/// function openSearchWithQuery(rendered, inbox, query, rows) { press Search; edit query; pumpUntil(rows); }
/// ```
fn open_search_with_query(
    rendered: &Rendered,
    inbox: &Arc<Mutex<Vec<SearchAnswer>>>,
    query: &str,
    rows: usize,
) {
    // Open Search through the key classifier as a person does.
    press(&rendered.app, ShortcutAction::Search);
    // Let the route and field focus settle.
    advance(32);
    // The query goes through the window's own callback into the service.
    rendered.app.invoke_search_query_edited(query.into());
    // Wait for the answer rows.
    pump_until(rendered, inbox, |app| {
        return app.get_search_rows().row_count() == rows;
    });
}

/// What:
/// `row_with_title` finds the Search row whose spoken label starts with `title`.
/// Why:
/// ranking decides row order,
/// so a test finds a song by its spoken name.
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowWithTitle = (app, title) => findById(app, "SearchPage::row-touch").find((row) => row.label.startsWith(title));
/// ```
fn row_with_title(
    app: &AppWindow,
    title: &str,
) -> ElementHandle {
    // Each row target holds its accessible label and state.
    return ElementHandle::find_by_element_id(app, "SearchPage::row-touch")
        .find(|element| {
            return element
                .accessible_label()
                .is_some_and(|label| return label.starts_with(title));
        })
        .expect("a Search row with the wanted spoken title");
}

/// What:
/// `rgb` reads a Slint color's three channels.
/// Why:
/// the frame reader compares pixels as byte triples.
/// In TS you'd write (pseudocode):
/// ```ts
/// const rgb = (color) => [color.red, color.green, color.blue];
/// ```
fn rgb(color: slint::Color) -> [u8; 3] {
    return [color.red(), color.green(), color.blue()];
}

/// What:
/// `assert_mark` checks one row's selected state and spoken description.
/// Why:
/// a screen reader hears both the selected state and `Current track, playing` or `paused`.
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertMark(rendered, title, selected, description) { ... }
/// ```
fn assert_mark(
    app: &AppWindow,
    title: &str,
    selected: bool,
    description: Option<&str>,
) {
    // The check lands on the row a listener hears.
    let row: ElementHandle = row_with_title(app, title);
    // Only the current track reads as selected.
    assert_eq!(
        row.accessible_item_selected(),
        Some(selected),
        "{title}: selected state"
    );
    // Playing and paused are told in the description; other rows say nothing, and Slint reports that as empty text.
    let spoken: Option<String> = row
        .accessible_description()
        .map(|text| return text.to_string())
        .filter(|text| return !text.is_empty());
    assert_eq!(
        spoken.as_deref(),
        description,
        "{title}: spoken description"
    );
}

/// What:
/// `assert_drawn_mark` checks the fill and bar are on `title`'s row and `other` is flat.
/// Why:
/// a listener sees the bar and fill move with the selected track.
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertDrawnMark(rendered, title, other) { ... }
/// ```
fn assert_drawn_mark(
    rendered: &Rendered,
    title: &str,
    other: &str,
) {
    // The marked and flat rows and their boxes.
    let marked: ElementHandle = row_with_title(&rendered.app, title);
    let marked_box: (f32, f32, f32, f32) = box_of(&marked);
    let plain: ElementHandle = row_with_title(&rendered.app, other);
    let plain_box: (f32, f32, f32, f32) = box_of(&plain);
    // Draw the settled window and read its theme roles.
    let frame: Frame = rendered.frame();
    let theme = rendered.app.global::<crate::Theme>();
    let fill: [u8; 3] = rgb(theme.get_current_row());
    let canvas: [u8; 3] = rgb(theme.get_canvas());
    // A probe inside each row away from text shows whether the soft fill is drawn.
    let marked_probe: (usize, usize) = (
        (marked_box.0 + marked_box.2 - 40.0).floor() as usize,
        (marked_box.1 + marked_box.3 / 2.0).floor() as usize,
    );
    assert_eq!(
        frame.at(marked_probe.0, marked_probe.1),
        fill,
        "{title}: the marked row carries the soft fill"
    );
    let plain_probe: (usize, usize) = (
        (plain_box.0 + plain_box.2 - 40.0).floor() as usize,
        (plain_box.1 + plain_box.3 / 2.0).floor() as usize,
    );
    assert_eq!(
        frame.at(plain_probe.0, plain_probe.1),
        canvas,
        "{other}: the row that stopped is flat on the canvas"
    );
    // The one bar stands on the marked row.
    let bar: ElementHandle =
        ElementHandle::find_by_element_id(&rendered.app, "SearchPage::current-bar")
            .next()
            .expect("the marked row draws its bar");
    let bar_box: (f32, f32, f32, f32) = box_of(&bar);
    assert_eq!(
        (bar_box.0, bar_box.1),
        (marked_box.0, marked_box.1),
        "{title}: the bar stands on the marked row"
    );
}

/// What:
/// `click_center` clicks the left pointer button in the center of `element`.
/// Why:
/// the deck's Next button is reached by a real pointer click.
/// In TS you'd write (pseudocode):
/// ```ts
/// function clickCenter(app, element) { dispatch move, press, release at center; settle(); }
/// ```
fn click_center(
    app: &AppWindow,
    element: &ElementHandle,
) {
    // The click lands on the drawn control.
    let (x, y, width, height): (f32, f32, f32, f32) = box_of(element);
    let position: LogicalPosition = LogicalPosition::new(x + width / 2.0, y + height / 2.0);
    // Move, press and release the left button as a pointer does.
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    // Run the window's pending handlers after the click.
    settle();
}

/// What:
/// `the_search_results_move_the_playing_mark_when_the_deck_starts_the_next_song` clicks the deck's Next button while Search is open,
/// applies the engine's next-song update,
/// and checks the mark and what stayed put.
/// Why:
/// the unfolded Search results stand beside the deck and must mark the song that plays now.
#[test]
fn the_search_results_move_the_playing_mark_when_the_deck_starts_the_next_song() {
    // Thirty matching tracks give a scrolling list and a moved ring.
    let names: Vec<String> = song_names(30);
    let (rendered, inbox): (Rendered, Arc<Mutex<Vec<SearchAnswer>>>) =
        search_window(1200, &names, Some(0));
    open_search_with_query(&rendered, &inbox, QUERY, 30);
    // The first song is marked playing and the next starts unmarked.
    assert_mark(
        &rendered.app,
        "Lantern 00",
        true,
        Some("Current track, playing"),
    );
    assert_mark(&rendered.app, "Lantern 01", false, None);
    // Move the Search ring to the next row before the song changes.
    tap(&rendered.app, "Down");
    advance(32);
    let ring_before: i32 = rendered.app.get_search_ring();
    let scroll_before: f32 = rendered.app.get_search_scroll_y();
    // Count the deck's own Next callback to prove the click reached it.
    let next_presses: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let report_next: Rc<Cell<u32>> = Rc::clone(&next_presses);
    rendered.app.on_next(move || {
        report_next.set(report_next.get() + 1);
    });
    // Click the drawn Next target of the unfolded deck, the rightmost of the three play buttons.
    let next_touch: ElementHandle =
        ElementHandle::find_by_element_id(&rendered.app, "TransportButton::button-touch")
            .filter(|element| return box_of(element).2 > 0.0)
            .max_by(|left, right| return box_of(left).0.total_cmp(&box_of(right).0))
            .expect("the unfolded deck draws its Next target");
    click_center(&rendered.app, &next_touch);
    assert_eq!(
        next_presses.get(),
        1,
        "the click reached the deck's Next button"
    );
    // The engine announces the next song.
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(1),
            name: names[1].clone(),
            duration: 200.0,
        },
    );
    rendered.wait(100);
    // The mark moved to the song that started, with its drawn fill and bar.
    assert_mark(&rendered.app, "Lantern 00", false, None);
    assert_mark(
        &rendered.app,
        "Lantern 01",
        true,
        Some("Current track, playing"),
    );
    assert_drawn_mark(&rendered, "Lantern 01", "Lantern 00");
    // The ring, scroll, query and keyboard stayed.
    assert_eq!(
        rendered.app.get_search_ring(),
        ring_before,
        "the Search ring stays where it was"
    );
    assert_eq!(
        rendered.app.get_search_scroll_y(),
        scroll_before,
        "the Search scroll position stays where it was"
    );
    assert_eq!(
        rendered.app.get_search_query().as_str(),
        QUERY,
        "the query is unchanged"
    );
    assert_eq!(
        focus_label(&rendered.app),
        "search-field",
        "the query field keeps the keyboard"
    );
}

/// What:
/// `a_pause_and_a_resume_change_the_current_result_state` checks the current result after play and pause updates.
/// Why:
/// `Playing` changes whether the current track plays without changing which song is current.
#[test]
fn a_pause_and_a_resume_change_the_current_result_state() {
    let names: Vec<String> = song_names(3);
    let (rendered, inbox): (Rendered, Arc<Mutex<Vec<SearchAnswer>>>) =
        search_window(1200, &names, Some(0));
    open_search_with_query(&rendered, &inbox, QUERY, 3);
    // Pause the playing song.
    crate::ui_screen::apply_update(&rendered.app, &Update::Playing(false));
    rendered.wait(100);
    assert_mark(
        &rendered.app,
        "Lantern 00",
        true,
        Some("Current track, paused"),
    );
    // Resume the same song.
    crate::ui_screen::apply_update(&rendered.app, &Update::Playing(true));
    rendered.wait(100);
    assert_mark(
        &rendered.app,
        "Lantern 00",
        true,
        Some("Current track, playing"),
    );
}

/// What:
/// `a_song_outside_the_results_leaves_no_result_marked` checks a song not among the results and then no song.
/// Why:
/// the song that starts may not be among the results,
/// and no song current must clear the mark.
#[test]
fn a_song_outside_the_results_leaves_no_result_marked() {
    // Two matching tracks and one unmatched track.
    let names: Vec<String> = vec![
        format!("Aster Vale/{FIRST}.flac"),
        format!("Aster Vale/{SECOND}.flac"),
        format!("Aster Vale/{OTHER}.flac"),
    ];
    let (rendered, inbox): (Rendered, Arc<Mutex<Vec<SearchAnswer>>>) =
        search_window(1200, &names, Some(0));
    open_search_with_query(&rendered, &inbox, QUERY, 2);
    // The unmatched third song becomes current.
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(2),
            name: names[2].clone(),
            duration: 200.0,
        },
    );
    rendered.wait(100);
    // No result row is marked and no bar is drawn.
    assert_mark(&rendered.app, FIRST, false, None);
    assert_mark(&rendered.app, SECOND, false, None);
    assert!(
        ElementHandle::find_by_element_id(&rendered.app, "SearchPage::current-bar")
            .next()
            .is_none(),
        "no result draws the current bar while the current song is absent"
    );
    // A matching song becomes current and gets the mark.
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(1),
            name: names[1].clone(),
            duration: 200.0,
        },
    );
    rendered.wait(100);
    assert_mark(&rendered.app, SECOND, true, Some("Current track, playing"));
    // Clearing the current song clears the mark.
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: None,
            name: String::new(),
            duration: 0.0,
        },
    );
    rendered.wait(100);
    assert_mark(&rendered.app, SECOND, false, None);
}

/// What:
/// `a_library_read_again_with_new_numbers_keeps_the_search_mark_on_the_song` checks a reconciled queue that shifts the current song's index and then the next song.
/// Why:
/// a live rescan numbers the songs again while Search still holds its last rows.
#[test]
fn a_library_read_again_with_new_numbers_keeps_the_search_mark_on_the_song() {
    let names: Vec<String> = song_names(3);
    let (rendered, inbox): (Rendered, Arc<Mutex<Vec<SearchAnswer>>>) =
        search_window(1200, &names, Some(0));
    open_search_with_query(&rendered, &inbox, QUERY, 3);
    // Insert one song before the current one so it shifts from index zero to one.
    let mut shifted: Vec<String> = vec!["Aster Vale/Added Intro.flac".to_owned()];
    shifted.extend(names.iter().cloned());
    let (library, _queue): (Update, Update) = two_lists(&shifted);
    crate::ui_screen::apply_update(&rendered.app, &library);
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::Reconciled {
            names: shifted.clone().into(),
            index: Some(1),
            name: shifted[1].clone(),
            duration: 200.0,
        },
    );
    rendered.wait(100);
    // The same song stays marked after the renumbering.
    assert_mark(
        &rendered.app,
        "Lantern 00",
        true,
        Some("Current track, playing"),
    );
    // The next song starts at its new index.
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(2),
            name: shifted[2].clone(),
            duration: 200.0,
        },
    );
    rendered.wait(100);
    assert_mark(&rendered.app, "Lantern 00", false, None);
    assert_mark(
        &rendered.app,
        "Lantern 01",
        true,
        Some("Current track, playing"),
    );
}

/// What:
/// `a_trash_and_its_undo_change_the_search_mark` checks the reconciled queue without the current song and with it back.
/// Why:
/// a move to the trash stops the current song and Undo restores and selects it while Search can stay open.
#[test]
fn a_trash_and_its_undo_change_the_search_mark() {
    let names: Vec<String> = song_names(3);
    let (rendered, inbox): (Rendered, Arc<Mutex<Vec<SearchAnswer>>>) =
        search_window(1200, &names, Some(1));
    open_search_with_query(&rendered, &inbox, QUERY, 3);
    // Reconcile the queue without the middle song and stop playback.
    let without_second: Vec<String> = vec![names[0].clone(), names[2].clone()];
    let (short_library, _short_queue): (Update, Update) = two_lists(&without_second);
    crate::ui_screen::apply_update(&rendered.app, &short_library);
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::Reconciled {
            names: without_second.clone().into(),
            index: None,
            name: String::new(),
            duration: 0.0,
        },
    );
    crate::ui_screen::apply_update(&rendered.app, &Update::Playing(false));
    rendered.wait(100);
    assert_mark(&rendered.app, "Lantern 01", false, None);
    // Undo restores the queue, selects the restored song, and announces it.
    let (restored_library, _restored_queue): (Update, Update) = two_lists(&names);
    crate::ui_screen::apply_update(&rendered.app, &restored_library);
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::Reconciled {
            names: names.clone().into(),
            index: Some(1),
            name: names[1].clone(),
            duration: 200.0,
        },
    );
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(1),
            name: names[1].clone(),
            duration: 200.0,
        },
    );
    rendered.wait(100);
    assert_mark(
        &rendered.app,
        "Lantern 01",
        true,
        Some("Current track, paused"),
    );
}

/// What:
/// `song_change_cost` measures one next-song update on a window with `count` matching results.
/// Why:
/// the result list holds up to five hundred rows and a song change must touch at most two.
/// In TS you'd write (pseudocode):
/// ```ts
/// const songChangeCost = (count) => { ...; return costOf(apply NowPlaying); };
/// ```
fn song_change_cost(count: usize) -> Cost {
    let names: Vec<String> = song_names(count);
    let (app, _host) = fresh_window_at(1200.0, 900.0);
    let (library, queue): (Update, Update) = two_lists(&names);
    crate::ui_search_apply::install_rows_model(&app);
    crate::ui_screen::apply_update(&app, &library);
    crate::ui_screen::apply_update(&app, &queue);
    crate::ui_screen::apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(0),
            name: names[0].clone(),
            duration: 200.0,
        },
    );
    crate::ui_screen::apply_update(&app, &Update::Playing(true));
    press(&app, ShortcutAction::Search);
    advance(32);
    let results: Vec<SearchResult> = names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            return SearchResult {
                kind: SearchResultKind::Track,
                name: format!("Lantern {position:02}"),
                parent_context: Some("Aster Vale".to_owned()),
                index_in_library: Some(position),
                name_in_library: name.clone(),
                folder_name: "Aster Vale".to_owned(),
                tier: 0,
                name_highlights: Vec::new(),
                parent_highlights: Vec::new(),
            };
        })
        .collect();
    let view = crate::ui_search_model::search_view_of(
        &SearchState::Results {
            items: results,
            truncated: false,
        },
        Some(0),
        true,
        true,
    );
    crate::ui_search_apply::show_view(&app, view, QUERY, false);
    settle();
    advance(100);
    // Count the allocator requests made by the update and its settling.
    let cost: Cost = cost_of(|| {
        crate::ui_screen::apply_update(
            &app,
            &Update::NowPlaying {
                index: Some(1),
                name: names[1].clone(),
                duration: 200.0,
            },
        );
        settle();
        advance(16);
    });
    settle();
    advance(100);
    // The measured update must really move the mark.
    assert_mark(&app, "Lantern 00", false, None);
    assert_mark(&app, "Lantern 01", true, Some("Current track, playing"));
    return cost;
}

/// What:
/// `a_song_change_costs_the_same_allocations_in_a_longer_result_list` checks allocations do not grow with the result count.
/// Why:
/// a five-hundred-row Search page must update two rows,
/// not allocate a new row for every result.
#[test]
fn a_song_change_costs_the_same_allocations_in_a_longer_result_list() {
    let few: Cost = song_change_cost(20);
    let many: Cost = song_change_cost(200);
    println!("search song change: {few:?} at 20 results, {many:?} at 200");
    // The larger list costs no more than twice the small one plus fixed slack.
    assert!(
        many.allocations < few.allocations * 2 + 64,
        "one song change: {} allocations at 20 results, {} at 200",
        few.allocations,
        many.allocations
    );
}

/// What:
/// `the_search_results_reach_the_deck_s_next_with_a_click_a_listener_can_also_use` checks the deck beside Search.
/// Why:
/// the visible deck is the one a listener and a pointer meet;
/// a covered deck in the same place must not answer the click.
#[test]
fn the_search_results_reach_the_deck_s_next_with_a_click_a_listener_can_also_use() {
    let names: Vec<String> = song_names(30);
    let (rendered, inbox): (Rendered, Arc<Mutex<Vec<SearchAnswer>>>) =
        search_window(1200, &names, Some(0));
    open_search_with_query(&rendered, &inbox, QUERY, 30);
    let next_presses: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let report_next: Rc<Cell<u32>> = Rc::clone(&next_presses);
    rendered.app.on_next(move || {
        report_next.set(report_next.get() + 1);
    });
    for (at, touch) in ElementHandle::find_by_element_id(&rendered.app, "TransportButton::button-touch").enumerate() {
        println!("PROBE button-touch {at}: {:?}", box_of(&touch));
    }
    for (at, deck) in ElementHandle::find_by_element_type_name(&rendered.app, "TransportDeck").enumerate() {
        println!("PROBE deck {at}: {:?}", box_of(&deck));
    }
    for (at, stop) in ElementHandle::find_by_accessible_label(&rendered.app, "Next track").enumerate() {
        println!("PROBE next-label {at}: id={:?} role={:?} box={:?}", stop.id(), stop.accessible_role(), box_of(&stop));
    }
    let next: ElementHandle =
        ElementHandle::find_by_element_id(&rendered.app, "TransportButton::button-touch")
            .filter(|element| return box_of(element).2 > 0.0)
            .max_by(|left, right| return box_of(left).0.total_cmp(&box_of(right).0))
            .expect("the deck draws its Next target");
    println!("PROBE chosen next: {:?}", box_of(&next));
    // A listener finds one Next button for the deck shown beside Search.
    assert_eq!(
        ElementQuery::from_root(&rendered.app)
            .match_descendants()
            .match_accessible_role(AccessibleRole::Button)
            .find_all()
            .iter()
            .filter(|button| return button.accessible_label().as_deref() == Some("Next track"))
            .count(),
        1,
        "one Next button for a listener"
    );
    click_center(&rendered.app, &next);
    assert_eq!(next_presses.get(), 1, "a click on Next reaches the deck");
}
