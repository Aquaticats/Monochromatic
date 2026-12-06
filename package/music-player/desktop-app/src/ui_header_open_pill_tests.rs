//! Window tests of the narrow header's Open folder button.
//! What:
//! each test builds the player window at a narrow width,
//! gives the folded header a folder title,
//! and reads the Open folder pill's box,
//! its label,
//! the folder title's own width and the title's drawn box.
//! Why:
//! D139 spends the button's label only when that lets the folder title show whole,
//! so the button and the title have to be measured together:
//! a label that goes while the title stays cut is exactly what the decision forbids.
//! Covered:
//! a title that fits with the label,
//! one that fits only with the glyph alone,
//! and one that stays cut either way,
//! at 360 px;
//! and the same decision on the unfolded left pane header.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};

use crate::AppWindow;
use crate::ui_test_support::{
    fresh_window_at,
    load_library,
    settle,
};

/// What:
/// `NARROW_WINDOW_PX` is the narrowest window the player opens.
/// Why:
/// D139 speaks of a narrow header,
/// and 360 px is the folded header's narrowest form.
const NARROW_WINDOW_PX: f32 = 360.0;

/// What:
/// `WINDOW_HEIGHT_PX` is tall enough that both layouts draw their whole header band.
const WINDOW_HEIGHT_PX: f32 = 900.0;

/// What:
/// `UNFOLDED_WINDOW_PX` is a window whose left pane is narrow enough for the same decision on the two-pane header.
/// Why:
/// the unfolded left pane is half the window,
/// so its header is narrow in an otherwise wide window.
const UNFOLDED_WINDOW_PX: f32 = 600.0;

/// What:
/// `FITTING_FOLDER` is a folder title short enough to show whole beside the labelled button.
/// Why:
/// it is the case where the label must stay:
/// nothing is cut,
/// so the glyph alone would spend a word and gain nothing.
const FITTING_FOLDER: &str = "Abba";

/// What:
/// `FITS_ONLY_WITH_GLYPH_FOLDER` is a folder title with room beside the glyph-only button and none beside the labelled one.
/// Why:
/// it is the case D139 was written for:
/// the label goes,
/// and the title then shows whole.
const FITS_ONLY_WITH_GLYPH_FOLDER: &str = "Abba Discography";

/// What:
/// `STAYS_CUT_FOLDER` is a folder title too wide for the header even with the glyph-only button.
/// Why:
/// it is the case where the label stays,
/// because hiding it would leave the title cut anyway.
const STAYS_CUT_FOLDER: &str = "Abba Discography 1972 to 1982 Remastered Deluxe Edition";

/// What:
/// `TARGET_PX` is the 48 px target every button in this app keeps (the ATS floor D139 restates).
const TARGET_PX: f32 = 48.0;

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `collapsed` lists the boxes of every element with a qualified id.
fn collapsed(
    app: &AppWindow,
    id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_id(app, id)
        .map(|element| return box_of(&element))
        .collect();
}

/// What:
/// `folded_window` builds the player at 360 px with the library loaded and the folded header titled `title`.
/// Why:
/// the folded header is the narrow header D139 speaks of.
fn folded_window(title: &str) -> AppWindow {
    let (app, _host) = fresh_window_at(NARROW_WINDOW_PX, WINDOW_HEIGHT_PX);
    load_library(&app);
    app.set_folded_title(title.into());
    settle();
    return app;
}

/// What:
/// `unfolded_window` builds the player at 600 px with the library loaded and the left pane header titled `title`.
/// Why:
/// the two-pane layout has its own header,
/// with its own Open folder pill.
fn unfolded_window(title: &str) -> AppWindow {
    let (app, _host) = fresh_window_at(UNFOLDED_WINDOW_PX, WINDOW_HEIGHT_PX);
    load_library(&app);
    app.set_library_name(title.into());
    settle();
    return app;
}

/// What:
/// `pill` is the Open folder button's root element in one header.
/// Why:
/// the root box is the button's 48 px target with or without the label,
/// and every other reading starts from it.
fn pill(
    app: &AppWindow,
    header: &str,
) -> ElementHandle {
    let id = format!("{header}::open-pill");
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id.as_str()).collect();
    assert_eq!(found.len(), 1, "exactly one Open folder pill in {header}");
    return found.remove(0);
}

/// What:
/// `pill_width` is the Open folder pill's root box width in one header.
/// Why:
/// the width says which form was drawn:
/// the labelled pill is wider than the glyph-only 48 px target.
fn pill_width(
    app: &AppWindow,
    header: &str,
) -> f32 {
    return box_of(&pill(app, header)).2;
}

/// What:
/// `label_count` is how many drawn Open folder labels one header holds.
/// Why:
/// the label is a text element inside the pill,
/// and D139 removes it only in the glyph-only form.
fn label_count(
    app: &AppWindow,
    header: &str,
) -> usize {
    return pill(app, header)
        .query_descendants()
        .match_id("OpenPill::open-label")
        .find_all()
        .len();
}

/// What:
/// `title_drawn_width` is the width the folder title text takes in one header.
/// Why:
/// a title shown whole draws exactly the width its own text needs,
/// and a cut one draws the room it has instead.
fn title_drawn_width(
    app: &AppWindow,
    header: &str,
) -> f32 {
    // The folded header names its title `title` and the unfolded one `title-text`;
    // each file keeps its own name.
    for name in ["title", "title-text"] {
        let id = format!("{header}::{name}");
        let mut boxes = collapsed(app, id.as_str());
        if boxes.len() == 1 {
            return boxes.remove(0).2;
        }
    }
    panic!("no folder title found in {header}");
}

/// What:
/// `title_full_width` is the width the folder title's whole text needs,
/// measured by the header's hidden probe.
fn title_full_width(
    app: &AppWindow,
    header: &str,
) -> f32 {
    let id = format!("{header}::m-title");
    let mut boxes = collapsed(app, id.as_str());
    assert_eq!(boxes.len(), 1, "exactly one title probe in {header}");
    return boxes.remove(0).2;
}

/// What:
/// `spoken_names` is how many elements a screen reader announces as the Open folder button.
/// Why:
/// D139 keeps the spoken name when the label goes,
/// and the app must announce the button once,
/// not twice.
fn spoken_names(app: &AppWindow) -> usize {
    return ElementHandle::find_by_accessible_label(app, "Open folder")
        .filter(|element| return element.accessible_role() == Some(AccessibleRole::Button))
        .count();
}

/// D139:
/// a folder title that shows whole beside the labelled button keeps the label,
/// so nothing is spent for nothing.
#[test]
fn a_title_that_fits_beside_the_label_keeps_the_label() {
    let app = folded_window(FITTING_FOLDER);
    let labelled = pill_width(&app, "CoverTopRow");
    let title = title_drawn_width(&app, "CoverTopRow");
    assert!(title > 0.0, "the title is drawn");
    assert!(
        title >= title_full_width(&app, "CoverTopRow") - 1.0,
        "the title shows whole beside the labelled button"
    );
    assert!(
        labelled > TARGET_PX,
        "the pill keeps its label: {labelled} px against the {TARGET_PX} px glyph-only target"
    );
    assert_eq!(spoken_names(&app), 1, "the button is announced once");
}

/// D139:
/// a title cut beside the label but whole beside the glyph alone makes the label go.
#[test]
fn a_title_that_fits_only_with_the_glyph_takes_the_label_away() {
    let app = folded_window(FITS_ONLY_WITH_GLYPH_FOLDER);
    let pill = pill_width(&app, "CoverTopRow");
    let title = title_drawn_width(&app, "CoverTopRow");
    assert!(
        title >= title_full_width(&app, "CoverTopRow") - 1.0,
        "the title shows whole with the glyph alone: {} px of {} px",
        title,
        title_full_width(&app, "CoverTopRow")
    );
    assert_eq!(
        pill, TARGET_PX,
        "the glyph-only pill keeps the {TARGET_PX} px target"
    );
    assert_eq!(spoken_names(&app), 1, "the button keeps its spoken name");
    assert_eq!(
        label_count(&app, "CoverTopRow"),
        0,
        "the label is not drawn"
    );
}

/// D139:
/// the glyph-only pill keeps the height of the target too,
/// so the header band never shrinks around it.
#[test]
fn the_glyph_only_pill_keeps_its_48_px_target() {
    let app = folded_window(FITS_ONLY_WITH_GLYPH_FOLDER);
    let target = box_of(&pill(&app, "CoverTopRow"));
    assert_eq!(target.2, TARGET_PX, "the target's width");
    assert_eq!(target.3, TARGET_PX, "the target's height");
}

/// D139:
/// a title that stays cut even with the glyph alone keeps the label.
#[test]
fn a_title_that_stays_cut_either_way_keeps_the_label() {
    let app = folded_window(STAYS_CUT_FOLDER);
    let pill = pill_width(&app, "CoverTopRow");
    let title = title_drawn_width(&app, "CoverTopRow");
    assert!(
        title < title_full_width(&app, "CoverTopRow") - 1.0,
        "the title stays cut even with the glyph alone"
    );
    assert!(
        pill > TARGET_PX,
        "the pill keeps its label: {pill} px against the {TARGET_PX} px target"
    );
    assert_eq!(label_count(&app, "CoverTopRow"), 1, "the label is drawn");
}

/// D139:
/// the unfolded left pane header decides the same way,
/// because it holds the same button.
#[test]
fn the_unfolded_left_pane_header_decides_the_same_way() {
    let fitting = unfolded_window(FITTING_FOLDER);
    assert!(
        pill_width(&fitting, "UnfoldedFoldersHeader") > TARGET_PX,
        "a title that fits keeps the label"
    );

    let tight = unfolded_window(FITS_ONLY_WITH_GLYPH_FOLDER);
    let pill = pill_width(&tight, "UnfoldedFoldersHeader");
    let title = title_drawn_width(&tight, "UnfoldedFoldersHeader");
    assert!(
        title >= title_full_width(&tight, "UnfoldedFoldersHeader") - 1.0,
        "the title shows whole with the glyph alone"
    );
    assert_eq!(pill, TARGET_PX, "the glyph-only pill keeps the target");
    assert_eq!(spoken_names(&tight), 1, "the button keeps its spoken name");
}

/// What:
/// `open_pill_markup` is the Open folder pill's own markup.
/// Why:
/// the glyph-only button must keep its tooltip,
/// and a tooltip is a popup the testing backend never draws,
/// so its presence is read from the markup that declares it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markup = readFileSync('ui/bars.slint', 'utf8');
/// ```
fn open_pill_markup() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ui")
        .join("bars.slint");
    return std::fs::read_to_string(path).expect("the bars' markup reads");
}

/// D139:
/// the glyph-only button keeps the tooltip and the spoken name the labelled one has.
#[test]
fn the_glyph_only_button_keeps_its_tooltip_and_its_spoken_name() {
    let markup = open_pill_markup();
    // The pill's own component, from its declaration to the header that first uses it.
    let start = markup.find("component OpenPill inherits Rectangle").expect("the pill is declared");
    let end = markup.find("export component CoverTopRow").expect("the cover header follows the pill");
    let pill = &markup[start..end];
    assert!(
        pill.contains("Tooltip {"),
        "the pill keeps a tooltip in both forms"
    );
    assert!(
        pill.contains("accessible-label: \"Open folder\";"),
        "the pill keeps its spoken name in both forms"
    );
    assert!(
        pill.contains("text: @markdown(\"Open a folder ("),
        "the tooltip still names the action and its shortcut"
    );
}
