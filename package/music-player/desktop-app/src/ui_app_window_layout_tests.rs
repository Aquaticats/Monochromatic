//! Window tests of the layout of the main window (`AppWindow`):
//! the wide form's headers,
//! panes and player panel meet without gaps or overlap,
//! the split follows a fold,
//! every control of the player is at least 48 by 48,
//! the keyboard reaches them in the same order at every text size,
//! a screen reader hears the same player at every text size,
//! and the keyboard keeps its row in the middle of the track list when the window changes form.
//!
//! What:
//! each test builds the real window at the folded,
//! ordinary unfolded and wide widths,
//! loads invented tracks,
//! sets the system text scale and a made-up fold,
//! and reads the drawn boxes and accessibility of the window.
//! Why:
//! the wide form places its headers,
//! panes and deck by layouts,
//! so a pane that stops meeting its header or the window edge,
//! a control that shrinks below its target,
//! or a width change that drops the keyboard is what a listener meets.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
    ElementQuery,
};
use music_player::command::Update;
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};
use slint::ComponentHandle;

use crate::AppWindow;
use crate::ui_screen::read_state;
use crate::ui_test_support::{
    advance,
    chord,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tab_labels,
    tap,
};

/// The widths checked:
/// the folded cover,
/// an ordinary unfolded window and a wide unfolded one.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// The width where the unfolded two-pane form begins.
const UNFOLD_WIDTH: f32 = 600.0;
/// Height of the window of these checks.
const WINDOW_HEIGHT: f32 = 900.0;
/// The system text scales checked.
const SCALES: [f32; 2] = [1.0, 2.0];
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// The unfolded Tab order D106 asks for.
const UNFOLDED_ORDER: [&str; 10] = [
    "open-pill",
    "folder-list",
    "track-list",
    "seek",
    "previous",
    "play",
    "next",
    "mode-group",
    "search",
    "settings",
];
/// The folded Tab order with the track list showing.
const FOLDED_ORDER: [&str; 10] = [
    "folder-trigger",
    "open-pill",
    "track-list",
    "seek",
    "previous",
    "play",
    "next",
    "mode-group",
    "search",
    "settings",
];

/// The library of invented tracks the wide-form checks load.
fn invented_tracks() -> Vec<String> {
    return (0..40)
        .map(|index| return format!("Folder/Track {index:02}.flac"))
        .collect();
}

/// Gives the window the given names and makes the second one play.
fn load_names(
    app: &AppWindow,
    names: &[String],
) {
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.to_vec().into()));
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(1),
            name: names[1].clone(),
            duration: 200.0,
        },
    );
    settle();
}

/// Builds the real window at `width` and `scale` with a library.
fn player_at(
    width: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    load_library(&app);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// Gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Gives the one shown element of component type `name`.
fn only_shown(
    app: &AppWindow,
    name: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(app, name)
        .filter(|element| {
            let (_x, _y, width, height) = box_of(element);
            return width > 0.0 && height > 0.0 && element.computed_opacity() > 0.05;
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one shown {name}, found {}",
        found.len()
    );
    return found.remove(0);
}

/// Gives the right-pane track list of the unfolded form.
fn wide_track_list(app: &AppWindow) -> ElementHandle {
    return ElementHandle::find_by_element_type_name(app, "TrackListPane")
        .find(|pane| return box_of(pane).0 > 1.0 && box_of(pane).2 > 0.0)
        .expect("the unfolded track list pane");
}

/// A made-up upright fold of `width` logical pixels centred at `centre_x`,
/// running the whole window height.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: centre_x - width / 2.0,
            top: 0.0,
            right: centre_x + width / 2.0,
            bottom: height,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// The keyboard keeps its row in the middle of the track list when the window changes form,
/// and keeps that row when it changes back.
#[test]
fn the_keyboard_keeps_its_row_in_the_middle_of_the_list_when_the_window_changes_form() {
    let names: Vec<String> = invented_tracks();
    let (app, _host) = fresh_window_at(850.0, WINDOW_HEIGHT);
    load_names(&app, &names);
    chord(&app, &["Alt"], "2");
    advance(32);
    assert_eq!(focus_label(&app), "track-list");
    for _ in 0..15 {
        tap(&app, "Down");
    }
    advance(120);
    let ring_before = read_state(|state| return state.ring_track);
    let scroll_before = app.global::<crate::TrackLayout>().get_scroll_y();
    assert_eq!(focus_label(&app), "track-list");
    assert_eq!(app.global::<crate::Focus>().get_zone(), 2);

    app.window()
        .set_size(slint::LogicalSize::new(443.0, WINDOW_HEIGHT));
    settle();
    advance(200);
    assert_eq!(
        focus_label(&app),
        "track-list",
        "the keyboard stays in the track list when the window folds"
    );
    assert_eq!(
        app.global::<crate::Focus>().get_zone(),
        2,
        "the track list still owns the keyboard zone"
    );
    assert_eq!(
        read_state(|state| return state.ring_track),
        ring_before,
        "the chosen row stays chosen"
    );
    assert_eq!(
        app.global::<crate::TrackLayout>().get_scroll_y(),
        scroll_before,
        "the list keeps its place"
    );

    app.window()
        .set_size(slint::LogicalSize::new(850.0, WINDOW_HEIGHT));
    settle();
    advance(200);
    assert_eq!(
        focus_label(&app),
        "track-list",
        "the keyboard stays in the track list when the window unfolds"
    );
    assert_eq!(read_state(|state| return state.ring_track), ring_before);
}

/// The headers,
/// panes and deck of the wide form meet without a gap or an overlap at every text size.
#[test]
fn the_wide_forms_headers_panes_and_deck_meet_at_every_text_size() {
    for width in [850.0_f32, 1100.0_f32] {
        let split = width / 2.0;
        for scale in SCALES {
            let app = player_at(width, scale);
            let left_header = only_shown(&app, "UnfoldedFoldersHeader");
            let right_header = only_shown(&app, "UnfoldedTrackHeader");
            let folder_pane = only_shown(&app, "FolderPickerPane");
            let track_pane = wide_track_list(&app);
            let deck = only_shown(&app, "TransportDeck");
            let left = box_of(&left_header);
            let right = box_of(&right_header);
            let folders = box_of(&folder_pane);
            let tracks = box_of(&track_pane);
            let player = box_of(&deck);
            assert_eq!(
                left.0, 0.0,
                "at {width} px and {scale} scale the left header starts at the edge"
            );
            assert_eq!(left.1, 0.0, "the left header stands at the top");
            assert!(
                (left.2 - split).abs() < 0.5,
                "the left header spans the left pane: {left:?}"
            );
            assert_eq!(right.0, split, "the right header starts at the split");
            assert_eq!(right.1, 0.0, "the right header stands at the top");
            assert!(
                (right.2 - (width - split)).abs() < 0.5,
                "the right header spans the right pane: {right:?}"
            );
            assert!(
                (folders.0 - 0.0).abs() < 0.5,
                "the folder pane starts at the edge"
            );
            assert!(
                (folders.1 - (left.1 + left.3)).abs() < 0.5,
                "the folder pane starts at its header's bottom: {folders:?} {left:?}"
            );
            assert!(
                (folders.2 - split).abs() < 0.5,
                "the folder pane spans the left pane: {folders:?}"
            );
            assert!(
                (folders.1 + folders.3 - player.1).abs() < 0.5,
                "the folder pane ends at the deck's top: {folders:?} {player:?}"
            );
            assert!(
                (tracks.0 - split).abs() < 0.5,
                "the track pane starts at the split: {tracks:?}"
            );
            assert!(
                (tracks.1 - (right.1 + right.3)).abs() < 0.5,
                "the track pane starts at its header's bottom: {tracks:?} {right:?}"
            );
            assert!(
                (tracks.2 - (width - split)).abs() < 0.5,
                "the track pane spans the right pane: {tracks:?}"
            );
            assert!(
                (tracks.1 + tracks.3 - WINDOW_HEIGHT).abs() < 0.5,
                "the track pane reaches the window foot: {tracks:?}"
            );
            assert!((player.0 - 0.0).abs() < 0.5, "the deck starts at the edge");
            assert!(
                (player.2 - split).abs() < 0.5,
                "the deck spans the left pane: {player:?}"
            );
            assert!(
                (player.1 + player.3 - WINDOW_HEIGHT).abs() < 0.5,
                "the deck ends at the window foot: {player:?}"
            );
        }
    }
}

/// First-run in the wide form starts at the right header's bottom and reaches the window foot at every text size.
#[test]
fn the_wide_first_run_pane_meets_the_track_header_and_the_window_foot() {
    for width in [850.0_f32, 1100.0_f32] {
        let split = width / 2.0;
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            crate::ui_screen::apply_update(&app, &Update::SourceRoot(None));
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let header = only_shown(&app, "UnfoldedTrackHeader");
            let first_run = ElementHandle::find_by_element_type_name(&app, "FirstRunPane")
                .find(|pane| return box_of(pane).0 > 1.0 && box_of(pane).2 > 0.0)
                .expect("the right-pane first-run pane");
            let header_box = box_of(&header);
            let pane = box_of(&first_run);
            assert!(
                (pane.0 - split).abs() < 0.5,
                "the first-run pane starts at the split: {pane:?}"
            );
            assert!(
                (pane.1 - (header_box.1 + header_box.3)).abs() < 0.5,
                "the first-run pane starts at the header's bottom: {pane:?} {header_box:?}"
            );
            assert!(
                (pane.1 + pane.3 - WINDOW_HEIGHT).abs() < 0.5,
                "the first-run pane reaches the window foot: {pane:?}"
            );
        }
    }
}

/// An upright fold moves the wide form's split to the fold's centre at every text size.
#[test]
fn the_wide_form_follows_the_fold_split_at_every_text_size() {
    for width in [850.0_f32, 1100.0_f32] {
        let centre = width * 0.43;
        let split = centre.round();
        for scale in SCALES {
            let app = player_at(width, scale);
            crate::ui_fold::apply_answer(&app, &upright_fold(centre, 100.0, WINDOW_HEIGHT));
            settle();
            advance(200);
            let left_header = box_of(&only_shown(&app, "UnfoldedFoldersHeader"));
            let right_header = box_of(&only_shown(&app, "UnfoldedTrackHeader"));
            let folder_pane = box_of(&only_shown(&app, "FolderPickerPane"));
            let track_pane = box_of(&wide_track_list(&app));
            let deck = box_of(&only_shown(&app, "TransportDeck"));
            assert!(
                (left_header.2 - split).abs() < 0.5,
                "the left header ends at the fold split: {left_header:?}"
            );
            assert!(
                (folder_pane.2 - split).abs() < 0.5,
                "the folder pane ends at the fold split: {folder_pane:?}"
            );
            assert!(
                (deck.2 - split).abs() < 0.5,
                "the deck ends at the fold split: {deck:?}"
            );
            assert!(
                (right_header.0 - split).abs() < 0.5,
                "the right header starts at the fold split: {right_header:?}"
            );
            assert!(
                (track_pane.0 - split).abs() < 0.5,
                "the track pane starts at the fold split: {track_pane:?}"
            );
        }
    }
}

/// Every button of the player in both forms is at least 48 by 48 at every width and text size.
#[test]
fn every_control_of_the_player_is_at_least_48_by_48() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = player_at(width, scale);
            let stops: Vec<ElementHandle> = ElementQuery::from_root(&app)
                .match_descendants()
                .match_inherits("FocusStop")
                .find_all()
                .into_iter()
                .filter(|element| {
                    let (x, y, box_width, box_height) = box_of(element);
                    return box_width > 0.0
                        && box_height > 0.0
                        && x < width
                        && y < WINDOW_HEIGHT
                        && element.computed_opacity() > 0.05;
                })
                .collect();
            assert!(
                !stops.is_empty(),
                "at {width} px and {scale} scale the player draws focus stops"
            );
            for stop in stops {
                let size = stop.size();
                assert!(
                    size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                    "at {width} px and {scale} scale {} is {} by {} px",
                    stop.id().unwrap_or_default(),
                    size.width,
                    size.height
                );
            }
        }
    }
}

/// The keyboard reaches each control of the player in the same order at both text sizes.
#[test]
fn the_keyboard_reaches_each_control_in_the_same_order_at_every_text_size() {
    for width in WIDTHS {
        let expected: &[&str] = if width < UNFOLD_WIDTH {
            &FOLDED_ORDER
        } else {
            &UNFOLDED_ORDER
        };
        for scale in SCALES {
            let app = player_at(width, scale);
            let labels: Vec<String> = tab_labels(&app, expected.len());
            assert_eq!(
                labels, expected,
                "at {width} px and {scale} scale the Tab order changed"
            );
        }
    }
}

/// A screen reader hears the same player at both text sizes at every width.
#[test]
fn a_screen_reader_hears_the_same_player_at_every_text_size() {
    let heard_at = |width: f32, scale: f32| -> Vec<String> {
        let app = player_at(width, scale);
        let stops: Vec<ElementHandle> = ElementQuery::from_root(&app)
            .match_descendants()
            .match_inherits("FocusStop")
            .find_all();
        let rows: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&app, "ModeSegment::segment-touch")
                .chain(ElementHandle::find_by_element_id(
                    &app,
                    "FolderPickerPane::name-touch",
                ))
                .chain(ElementHandle::find_by_element_id(
                    &app,
                    "FolderPickerPane::cell-touch",
                ))
                .chain(ElementHandle::find_by_element_id(
                    &app,
                    "TrackListPane::row-touch",
                ))
                .collect();
        let mut heard: Vec<String> = stops
            .into_iter()
            .chain(rows)
            .filter_map(|element| {
                let (x, y, box_width, box_height) = box_of(&element);
                if box_width <= 0.0
                    || box_height <= 0.0
                    || x >= width
                    || y >= WINDOW_HEIGHT
                    || element.computed_opacity() <= 0.05
                {
                    return None;
                }
                let label: String = element.accessible_label()?.to_string();
                if label.is_empty() {
                    return None;
                }
                let role: Option<AccessibleRole> = element.accessible_role();
                let description: String = element
                    .accessible_description()
                    .map(|text| return text.to_string())
                    .unwrap_or_default();
                return Some(format!("{role:?}|{label}|{description}"));
            })
            .collect();
        heard.sort();
        heard.dedup();
        return heard;
    };
    for width in WIDTHS {
        let small: Vec<String> = heard_at(width, 1.0);
        let large: Vec<String> = heard_at(width, 2.0);
        assert!(
            !small.is_empty(),
            "at {width} px a screen reader hears the player"
        );
        assert_eq!(
            small, large,
            "at {width} px the spoken player changed with the text size"
        );
    }
}
