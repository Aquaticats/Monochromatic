//! Window tests of the transport deck's decided geometry.
//! What:
//! each test holds one of the relations D135 and D136 decide,
//! and each builds `DeckGeometryWindow`,
//! one deck filling a window at a chosen width,
//! text scale and folder name,
//! on the testing backend,
//! and reads the boxes of the mode control,
//! its four segments,
//! the Shuffle segment's label and tail,
//! the two clock labels and the transport buttons.
//! Why:
//! D136 puts the mode control's outer edges on the clock labels' outer edges and gives the Shuffle segment the width the other three leave;
//! D135 lets the folder name use a stacked cell's whole label width;
//! D1 keeps the middle ellipsis for a name wider than that room;
//! D18 forbids a width that follows the folder name.
//! All four are relations between those boxes,
//! so a window test can hold them.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

use crate::DeckGeometryWindow;

/// What:
/// `EDGE_TOLERANCE_PX` is how far two edges may differ and still count as one line.
/// Why:
/// the markup rounds some edges to whole pixels,
/// and a rounding step of less than a pixel is not a difference a reader could see,
/// so an exact comparison would fail on it.
const EDGE_TOLERANCE_PX: f32 = 1.0;

/// What:
/// `SHARED_HAIRLINE_PX` is the one-pixel outline a stacked or one-row segment shares with its neighbour.
/// Why:
/// the four segment boxes each carry the full hairline,
/// so a sum of their widths counts three of them twice.
const SHARED_HAIRLINE_PX: f32 = 1.0;

/// What:
/// `NARROW_WINDOW_PX` is a window narrow enough for the deck's smallest arrangement.
/// Why:
/// D135 amends D1 for the one-per-row arrangement too,
/// and that arrangement only appears in a narrow window.
const NARROW_WINDOW_PX: f32 = 360.0;

/// What:
/// `TWO_COLUMN_WINDOW_PX` is a window whose width takes the 2×2 arrangement at 100 percent text.
/// Why:
/// D135's other arrangement is the 2×2 block,
/// and this width lands on it.
const TWO_COLUMN_WINDOW_PX: f32 = 480.0;

/// What:
/// `ONE_ROW_WINDOW_PX` is the narrowest window whose width takes one row on a row of its own.
/// Why:
/// D136 gives the Shuffle segment the width left over in exactly that arrangement.
const ONE_ROW_WINDOW_PX: f32 = 600.0;

/// What:
/// `WIDER_ONE_ROW_WINDOW_PX` is a second window in the same one-row arrangement.
/// Why:
/// growing the window must move only the Shuffle segment,
/// so the other three are compared between the two widths.
const WIDER_ONE_ROW_WINDOW_PX: f32 = 700.0;

/// What:
/// `SHARED_LINE_WINDOW_PX` is a window wide enough for the transport group and the natural one-row mode group on one line.
/// Why:
/// the deck shares one line there,
/// which is the one arrangement D136's edge alignment cannot hold in.
const SHARED_LINE_WINDOW_PX: f32 = 1000.0;

/// What:
/// `LARGE_TEXT_SCALE` is the text multiplier of the deck's 200 percent capture.
/// Why:
/// D135's folder name must also use the whole cell when the labels are large,
/// where the deck takes one segment per row.
const LARGE_TEXT_SCALE: f32 = 2.0;

/// What:
/// `REFERENCE_FOLDER` is D1's reference folder name.
/// Why:
/// "Camellia" is the name whose width caps the one-row Shuffle label,
/// so tests compare other names against it.
const REFERENCE_FOLDER: &str = "Camellia";

/// What:
/// `WIDER_FOLDER` is a common folder name wider than the reference name.
/// Why:
/// the form that chose D135 showed exactly this name cut to "Ast… ale" under the cap.
const WIDER_FOLDER: &str = "Aster Vale";

/// What:
/// `LONG_FOLDER` is D1's probe name for a folder wider than any label room.
/// Why:
/// it must keep the middle ellipsis,
/// so it is the case that shows the cut still happens.
const LONG_FOLDER: &str = "ExtraordinarilyLongDirectory";

/// What:
/// `CJK_FOLDER` is a Japanese folder name,
/// whose glyphs the bundled Latin face cannot draw.
/// Why:
/// its width comes from the fallback face,
/// so the cell's room and the name's width must still meet.
const CJK_FOLDER: &str = "青い港";

/// What:
/// `ONE_CHARACTER_FOLDER` is the shortest possible name.
/// Why:
/// it must neither be cut nor narrow the segment,
/// which is where a width following the name would show.
const ONE_CHARACTER_FOLDER: &str = "港";

/// What:
/// `init_platform` installs the testing backend once per test thread.
/// Why:
/// `init_no_event_loop` installs a thread-local platform,
/// and each test runs on its own thread.
fn init_platform() {
    thread_local! {
        static INSTALLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !INSTALLED.get() {
        i_slint_backend_testing::init_no_event_loop();
        INSTALLED.set(true);
    }
}

/// What:
/// `deck_at` builds the deck window at `width` with the folder name `folder`,
/// the selected `mode` and the text scale `text_scale`.
/// Why:
/// every test differs only in those four inputs,
/// so one builder keeps the construction in one place.
fn deck_at(
    width: f32,
    folder: &str,
    mode: i32,
    text_scale: f32,
) -> DeckGeometryWindow {
    init_platform();
    let deck = DeckGeometryWindow::new().expect("the deck window should build on the testing backend");
    deck.window().set_size(slint::LogicalSize::new(width, 900.0));
    deck.global::<crate::Theme>().set_scheme_override(1);
    deck.set_shuffle_folder_label(folder.into());
    // D1's middle ellipsis draws the head,
    // then the ellipsis,
    // then the tail the app splits out of the name.
    let (head, tail) = music_player::non_spacing_mark::split_tail_clusters(folder, 3);
    deck.set_shuffle_folder_head(head.as_str().into());
    deck.set_shuffle_folder_tail(tail.as_str().into());
    deck.set_mode(mode);
    deck.set_text_scale(text_scale);
    deck.show()
        .expect("the deck window should show on the testing backend");
    slint::platform::update_timers_and_animations();
    return deck;
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `one` finds the single element with a qualified id over the whole window tree.
/// Why:
/// a missing or duplicated element would put an assertion on the wrong box,
/// so the count is checked here.
fn one(
    deck: &DeckGeometryWindow,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(deck, id).collect();
    assert_eq!(found.len(), 1, "exactly one element is {id}, found {}", found.len());
    return found.remove(0);
}

/// What:
/// `all` lists every element with a qualified id in tree order.
/// Why:
/// the four segments share one type,
/// so their boxes are read together in mode order.
fn all(
    deck: &DeckGeometryWindow,
    id: &str,
) -> Vec<ElementHandle> {
    return ElementHandle::find_by_element_id(deck, id).collect();
}

/// What:
/// `box_one` is `one` reduced to the box a test compares.
fn box_one(
    deck: &DeckGeometryWindow,
    id: &str,
) -> (f32, f32, f32, f32) {
    return box_of(&one(deck, id));
}

/// What:
/// `segments` lists the four mode segments' boxes in mode order:
/// Repeat,
/// In order,
/// Shuffle folder,
/// Shuffle all.
/// Why:
/// D136 gives the first,
/// second and fourth their natural widths and the third the width they leave.
fn segments(deck: &DeckGeometryWindow) -> Vec<(f32, f32, f32, f32)> {
    let mut boxes: Vec<(f32, f32, f32, f32)> = Vec::new();
    for index in 0..4 {
        // The segment ids are the markup's own names:
        // `seg-0` to `seg-3`.
        let id = format!("TransportDeck::seg-{index}");
        boxes.push(box_one(deck, id.as_str()));
    }
    return boxes;
}

/// What:
/// `rows_of` is how many rows the mode control draws,
/// counted from its height against one segment's height.
/// Why:
/// the arrangement is what D135 and D136 differ on,
/// and the height is where the markup shows it:
/// each further row adds one segment height less the hairline it shares.
fn rows_of(deck: &DeckGeometryWindow) -> i32 {
    let control = box_one(deck, "TransportDeck::mode-control");
    let segment = segments(deck)[0];
    let counted = ((control.3 + SHARED_HAIRLINE_PX) / segment.3).round();
    return counted as i32;
}

/// What:
/// `on_shared_line` is true when the transport buttons and the mode control share one line.
/// Why:
/// D136's edge alignment cannot hold beside the transport group,
/// so the tests say which arrangement they measure.
fn on_shared_line(deck: &DeckGeometryWindow) -> bool {
    let prev = box_one(deck, "TransportDeck::prev-touch");
    let control = box_one(deck, "TransportDeck::mode-control");
    return near(prev.1, control.1);
}

/// What:
/// `near` compares two logical lengths to the one-pixel tolerance.
fn near(
    left: f32,
    right: f32,
) -> bool {
    return (left - right).abs() < EDGE_TOLERANCE_PX;
}

/// What:
/// `shuffle_label` is the Shuffle segment's drawn label box:
/// the head of the name the segment has room for.
fn shuffle_label(deck: &DeckGeometryWindow) -> (f32, f32, f32, f32) {
    let labels: Vec<ElementHandle> = all(deck, "ModeSegment::label-text");
    assert_eq!(labels.len(), 4, "one drawn label per segment");
    return box_of(&labels[2]);
}

/// What:
/// `shuffle_tail` is the box after the drawn head,
/// holding the tail the markup draws after the middle ellipsis.
/// Why:
/// the tail element is in the window tree only while it has text,
/// so a cut name is told from a whole one by whether this exists at all.
fn shuffle_tail(deck: &DeckGeometryWindow) -> Option<(f32, f32, f32, f32)> {
    let shuffle = segments(deck)[2];
    let tails: Vec<(f32, f32, f32, f32)> = all(deck, "ModeSegment::tail-text")
        .iter()
        .map(box_of)
        .collect();
    for tail in tails {
        // A tail belongs to the Shuffle segment when it sits inside that segment's box on the same line.
        if tail.0 >= shuffle.0 && tail.0 < shuffle.0 + shuffle.2 && near(tail.1, shuffle.1) {
            return Some(tail);
        }
    }
    return None;
}

/// What:
/// `full_label_width` is the width the Shuffle label needs for the whole folder name.
/// Why:
/// the segment's own hidden probe measures it,
/// so "shown whole" is whether the drawn label is as wide as that.
fn full_label_width(deck: &DeckGeometryWindow) -> f32 {
    return box_one(deck, "TransportDeck::m-shuffle-folder").2;
}

/// What:
/// `cap_label_width` is the width of D1's reference label `Shuffle Camellia`.
/// Why:
/// D135's claim is that a stacked cell's room is wider than that cap,
/// so the comparison names both.
fn cap_label_width(deck: &DeckGeometryWindow) -> f32 {
    return box_one(deck, "TransportDeck::m-shuffle-cap").2;
}

/// D136:
/// with the mode control on a row of its own,
/// its outer left edge lands on the elapsed label's left edge.
#[test]
fn the_mode_control_starts_on_the_elapsed_labels_left_edge() {
    for (width, scale) in [(ONE_ROW_WINDOW_PX, 1.0), (TWO_COLUMN_WINDOW_PX, 1.0), (NARROW_WINDOW_PX, 1.0)] {
        let deck = deck_at(width, REFERENCE_FOLDER, 1, scale);
        assert!(!on_shared_line(&deck), "{width}: the control has a row of its own");
        let control = box_one(&deck, "TransportDeck::mode-control");
        let elapsed = box_one(&deck, "TransportDeck::elapsed-text");
        assert!(
            near(control.0, elapsed.0),
            "{width}: the control starts at {}, the elapsed label at {}",
            control.0,
            elapsed.0
        );
    }
}

/// D136:
/// with the mode control on a row of its own,
/// its outer right edge lands on the total label's right edge.
#[test]
fn the_mode_control_ends_on_the_total_labels_right_edge() {
    for (width, scale) in [(ONE_ROW_WINDOW_PX, 1.0), (TWO_COLUMN_WINDOW_PX, 1.0), (NARROW_WINDOW_PX, 1.0)] {
        let deck = deck_at(width, REFERENCE_FOLDER, 1, scale);
        let control = box_one(&deck, "TransportDeck::mode-control");
        let total = box_one(&deck, "TransportDeck::total-text");
        assert!(
            near(control.0 + control.2, total.0 + total.2),
            "{width}: the control ends at {}, the total label at {}",
            control.0 + control.2,
            total.0 + total.2
        );
    }
}

/// D136,
/// D135:
/// the three arrangements appear at the widths and text scales the tests below name,
/// so each of them measures the arrangement it says it does.
#[test]
fn the_three_arrangements_appear_at_the_widths_the_tests_name() {
    assert_eq!(
        rows_of(&deck_at(ONE_ROW_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0)),
        1,
        "one row at {ONE_ROW_WINDOW_PX} px"
    );
    assert_eq!(
        rows_of(&deck_at(TWO_COLUMN_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0)),
        2,
        "the 2×2 block at {TWO_COLUMN_WINDOW_PX} px"
    );
    assert_eq!(
        rows_of(&deck_at(NARROW_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0)),
        4,
        "one per row at {NARROW_WINDOW_PX} px"
    );
    assert_eq!(
        rows_of(&deck_at(NARROW_WINDOW_PX, REFERENCE_FOLDER, 1, LARGE_TEXT_SCALE)),
        4,
        "one per row at {NARROW_WINDOW_PX} px and {LARGE_TEXT_SCALE} times the text"
    );
    assert!(
        !on_shared_line(&deck_at(ONE_ROW_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0)),
        "the one row at {ONE_ROW_WINDOW_PX} px has a row of its own"
    );
    assert!(
        on_shared_line(&deck_at(SHARED_LINE_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0)),
        "the controls share one line at {SHARED_LINE_WINDOW_PX} px"
    );
}

/// D136:
/// in one row the Repeat,
/// In order and Shuffle all segments keep their natural widths while the window grows,
/// and the Shuffle segment takes all the width they leave.
#[test]
fn one_row_gives_the_shuffle_segment_the_width_the_others_leave() {
    let narrow = deck_at(ONE_ROW_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0);
    let wide = deck_at(WIDER_ONE_ROW_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0);
    assert_eq!(rows_of(&narrow), 1);
    assert_eq!(rows_of(&wide), 1);
    let narrow_boxes = segments(&narrow);
    let wide_boxes = segments(&wide);
    for index in [0, 1, 3] {
        assert!(
            near(narrow_boxes[index].2, wide_boxes[index].2),
            "segment {index} is {} px at {ONE_ROW_WINDOW_PX} and {} px at {WIDER_ONE_ROW_WINDOW_PX}",
            narrow_boxes[index].2,
            wide_boxes[index].2
        );
    }
    assert!(
        wide_boxes[2].2 > narrow_boxes[2].2,
        "the Shuffle segment takes the {} px the wider window adds, {} px against {} px",
        WIDER_ONE_ROW_WINDOW_PX - ONE_ROW_WINDOW_PX,
        wide_boxes[2].2,
        narrow_boxes[2].2
    );
    // The four segments together fill the control exactly,
    // once the three shared hairlines are counted once.
    for deck in [&narrow, &wide] {
        let control = box_one(deck, "TransportDeck::mode-control");
        let sum: f32 = segments(deck).iter().map(|found| return found.2).sum();
        assert!(
            near(sum - 3.0 * SHARED_HAIRLINE_PX, control.2),
            "the segments take {} px of the control's {} px",
            sum - 3.0 * SHARED_HAIRLINE_PX,
            control.2
        );
    }
}

/// D135:
/// a 2×2 cell shows a folder name the reference cap would cut,
/// and its room is wider than that cap.
#[test]
fn a_stacked_cell_shows_a_name_the_reference_cap_would_cut() {
    let deck = deck_at(TWO_COLUMN_WINDOW_PX, WIDER_FOLDER, 1, 1.0);
    assert_eq!(rows_of(&deck), 2);
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    let cap = cap_label_width(&deck);
    assert!(
        full > cap,
        "{WIDER_FOLDER} is wider than the reference cap, {full} px against {cap} px"
    );
    assert!(
        near(drawn.2, full),
        "the cell draws all {full} px of the label, not {} of them",
        drawn.2
    );
    assert!(shuffle_tail(&deck).is_none(), "nothing is cut, so no tail is drawn");
}

/// D135:
/// the one-per-row arrangement also gives the folder name its whole cell.
#[test]
fn a_one_per_row_cell_shows_a_name_the_reference_cap_would_cut() {
    let deck = deck_at(NARROW_WINDOW_PX, WIDER_FOLDER, 1, LARGE_TEXT_SCALE);
    assert_eq!(rows_of(&deck), 4);
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    assert!(
        near(drawn.2, full),
        "the cell draws all {full} px of the label, not {} of them",
        drawn.2
    );
    assert!(shuffle_tail(&deck).is_none(), "nothing is cut, so no tail is drawn");
}

/// D135 and D1:
/// a name wider than the stacked cell still gets the middle ellipsis,
/// drawn as a head,
/// then a tail.
#[test]
fn a_name_wider_than_a_stacked_cell_keeps_the_middle_ellipsis() {
    let deck = deck_at(TWO_COLUMN_WINDOW_PX, LONG_FOLDER, 1, 1.0);
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    let tail = shuffle_tail(&deck).expect("a cut name draws the tail after its ellipsis");
    let shuffle = segments(&deck)[2];
    assert!(
        drawn.2 < full,
        "the drawn head is cut from {full} px to {} px",
        drawn.2
    );
    assert!(tail.2 > 0.0, "the tail after the ellipsis is drawn");
    assert!(
        drawn.0 + drawn.2 <= tail.0,
        "the head ends at {} and the tail starts at {}, left to right",
        drawn.0 + drawn.2,
        tail.0
    );
    assert!(
        tail.0 + tail.2 <= shuffle.0 + shuffle.2,
        "the head and the tail stay inside the Shuffle cell"
    );
}

/// D135:
/// a CJK folder name is measured and shown whole in a stacked cell.
#[test]
fn a_stacked_cell_shows_a_cjk_name_whole() {
    let deck = deck_at(TWO_COLUMN_WINDOW_PX, CJK_FOLDER, 1, 1.0);
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    assert!(
        near(drawn.2, full),
        "{CJK_FOLDER} is drawn whole: {full} px, not {} px",
        drawn.2
    );
    assert!(shuffle_tail(&deck).is_none(), "a name that fits draws no tail");
}

/// D135 and D18:
/// a one-character name is shown whole and leaves the segment's width to the window.
#[test]
fn a_one_character_name_is_shown_whole_and_does_not_narrow_the_segment() {
    let short = deck_at(TWO_COLUMN_WINDOW_PX, ONE_CHARACTER_FOLDER, 1, 1.0);
    let longer = deck_at(TWO_COLUMN_WINDOW_PX, WIDER_FOLDER, 1, 1.0);
    let drawn = shuffle_label(&short);
    let full = full_label_width(&short);
    assert!(near(drawn.2, full), "the one-character name is drawn whole");
    assert!(shuffle_tail(&short).is_none(), "a name that fits draws no tail");
    assert!(
        near(segments(&short)[2].2, segments(&longer)[2].2),
        "the Shuffle cell keeps one width for either name (D18)"
    );
}

/// D135 and D136:
/// the Shuffle label's room and place are the same whichever mode is selected,
/// because every segment reserves the check mark's room.
#[test]
fn the_shuffle_label_keeps_one_place_whichever_mode_is_selected() {
    for (width, scale) in [(TWO_COLUMN_WINDOW_PX, 1.0), (NARROW_WINDOW_PX, LARGE_TEXT_SCALE)] {
        let mut seen: Vec<(f32, f32, f32, f32)> = Vec::new();
        for mode in 0..4 {
            let deck = deck_at(width, LONG_FOLDER, mode, scale);
            seen.push(shuffle_label(&deck));
        }
        let first = seen[0];
        for (mode, found) in seen.iter().enumerate() {
            assert!(
                near(found.0, first.0) && near(found.2, first.2),
                "{width}: mode {mode} draws the label at {} width {} against {} width {} for mode 0",
                found.0,
                found.2,
                first.0,
                first.2
            );
        }
    }
}

/// D135 and D136:
/// every segment reserves the check mark's room,
/// so selecting a mode never widens or narrows a segment.
#[test]
fn selecting_a_mode_never_moves_a_segment() {
    for (width, scale) in [(ONE_ROW_WINDOW_PX, 1.0), (TWO_COLUMN_WINDOW_PX, 1.0), (NARROW_WINDOW_PX, LARGE_TEXT_SCALE)] {
        let unselected = segments(&deck_at(width, REFERENCE_FOLDER, 1, scale));
        for mode in [0, 2, 3] {
            let selected = segments(&deck_at(width, REFERENCE_FOLDER, mode, scale));
            for index in 0..4 {
                assert!(
                    near(unselected[index].0, selected[index].0) && near(unselected[index].2, selected[index].2),
                    "{width}: mode {mode} moves segment {index} to {} width {} against {} width {}",
                    selected[index].0,
                    selected[index].2,
                    unselected[index].0,
                    unselected[index].2
                );
            }
        }
    }
}

/// D18:
/// the arrangement and every segment's box follow the window,
/// never the folder name.
#[test]
fn the_folder_name_never_moves_the_mode_control() {
    let named = [REFERENCE_FOLDER, WIDER_FOLDER, LONG_FOLDER, CJK_FOLDER, ONE_CHARACTER_FOLDER];
    let decks = named.map(|folder| return deck_at(TWO_COLUMN_WINDOW_PX, folder, 1, 1.0));
    let first = segments(&decks[0]);
    let control = box_one(&decks[0], "TransportDeck::mode-control");
    for (index, deck) in decks.iter().enumerate().skip(1) {
        assert_eq!(
            rows_of(deck),
            rows_of(&decks[0]),
            "name {index} takes another arrangement"
        );
        let boxes = segments(deck);
        for segment in 0..4 {
            assert!(
                near(boxes[segment].0, first[segment].0) && near(boxes[segment].2, first[segment].2),
                "name {index} moves segment {segment} to {} width {} against {} width {}",
                boxes[segment].0,
                boxes[segment].2,
                first[segment].0,
                first[segment].2
            );
        }
        let other = box_one(deck, "TransportDeck::mode-control");
        assert!(
            near(other.0, control.0) && near(other.2, control.2),
            "name {index} moves the mode control to {} width {} against {} width {}",
            other.0,
            other.2,
            control.0,
            control.2
        );
    }
}

/// D136,
/// open question:
/// on the shared line the mode control keeps its natural width beside the transport group,
/// so it cannot reach the clock labels' outer edges there.
/// The design record leaves the shared line to the owner,
/// so this test records the behaviour the deck has until that answer lands.
#[test]
fn the_shared_line_keeps_the_control_beside_the_transport_group() {
    let deck = deck_at(SHARED_LINE_WINDOW_PX, REFERENCE_FOLDER, 1, 1.0);
    assert!(on_shared_line(&deck), "the controls share one line at this width");
    let control = box_one(&deck, "TransportDeck::mode-control");
    let total = box_one(&deck, "TransportDeck::total-text");
    let prev = box_one(&deck, "TransportDeck::prev-touch");
    assert!(
        control.0 > prev.0,
        "the control starts right of the transport group, not at the seek row's left edge"
    );
    assert!(
        !near(control.0 + control.2, total.0 + total.2),
        "the control ends before the total label's right edge on the shared line"
    );
}
