//! Window tests of the narrow header's Open folder button.
//! What:
//! each test builds the player window at a narrow width,
//! gives the folded header a folder title,
//! and reads the Open folder pill's box,
//! its label,
//! the folder title's own width and the title's drawn box.
//! Why:
//! D166 spends the button's label whenever the folder title is cut and gets more room without it,
//! so the button and the title have to be measured together.
//! Covered:
//! a title that fits with the label,
//! one that fits only with the short label or the glyph alone,
//! one that stays cut either way,
//! at 360 px;
//! the same folder names over a run of widths,
//! both ways;
//! and the same decision on the unfolded left pane header.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use slint::ComponentHandle;

use crate::AppWindow;
use crate::ui_render_support::Rendered;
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
/// `MIDDLE_FOLDER` is a folder title too wide beside the labelled button at 360 px,
/// but whole beside the short Open label.
/// Why:
/// it is the middle form D226 adds between `Open folder` and the picture alone.
const MIDDLE_FOLDER: &str = "Abba Gold";

/// What:
/// `STAYS_CUT_FOLDER` is a folder title too wide for the header even with the glyph-only button.
/// Why:
/// it is the case D166 adds:
/// the label goes although the title stays cut,
/// because it gets more room.
const STAYS_CUT_FOLDER: &str = "Abba Discography 1972 to 1982 Remastered Deluxe Edition";

/// What:
/// `TARGET_PX` is the 48 px target every button in this app keeps (the ATS floor D139 restates).
const TARGET_PX: f32 = 48.0;

/// What:
/// `SIDE_PADDING_PX` is the room the labelled Open folder pill leaves on each side of its content.
/// Why:
/// the owner's decision of 2026-12-31T08:56 sets 16 px before the glyph and 16 px after the words.
const SIDE_PADDING_PX: f32 = 16.0;

/// What:
/// `SIDE_SLACK_PX` is how far a measured gap may differ from `SIDE_PADDING_PX`.
/// Why:
/// text widths are laid out fractionally and rounded to whole pixels.
const SIDE_SLACK_PX: f32 = 0.6;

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
    let mut found: Vec<ElementHandle> =
        ElementHandle::find_by_element_id(app, id.as_str()).collect();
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
/// `near` says whether two lengths are within `tolerance` of each other.
/// Why:
/// a fractional layout step is not a difference a reader could see,
/// and an exact comparison would fail on it.
fn near(
    left: f32,
    right: f32,
    tolerance: f32,
) -> bool {
    return (left - right).abs() <= tolerance;
}

/// What:
/// `pill_part` is the box of one named element inside the Open folder pill in one header.
/// Why:
/// the gaps are read from the drawn glyph and the drawn label inside the pill.
fn pill_part(
    app: &AppWindow,
    header: &str,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = pill(app, header)
        .query_descendants()
        .match_id(id)
        .find_all();
    assert_eq!(found.len(), 1, "exactly one {id} in {header}");
    return found.remove(0);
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

/// D166:
/// a title that stays cut even with the glyph alone still takes the label's room.
#[test]
fn a_title_that_stays_cut_either_way_takes_the_label_away() {
    let app = folded_window(STAYS_CUT_FOLDER);
    let title = title_drawn_width(&app, "CoverTopRow");
    assert!(
        title < title_full_width(&app, "CoverTopRow") - 1.0,
        "the title stays cut even with the glyph alone"
    );
    assert_eq!(
        pill_width(&app, "CoverTopRow"),
        TARGET_PX,
        "the glyph alone"
    );
    assert_eq!(
        label_count(&app, "CoverTopRow"),
        0,
        "the label is not drawn"
    );
    assert_eq!(spoken_names(&app), 1, "the button keeps its spoken name");

    let unfolded = unfolded_window(STAYS_CUT_FOLDER);
    assert_eq!(
        pill_width(&unfolded, "UnfoldedFoldersHeader"),
        TARGET_PX,
        "the two-pane header decides alike"
    );
}

/// What:
/// `forms_over` sets the folded window to each width in turn and reads the button's width there.
/// Why:
/// D166 decides from widths alone,
/// so a width must give the same form however it was reached.
fn forms_over(
    app: &AppWindow,
    widths: &[u16],
) -> Vec<(u16, f32)> {
    return widths
        .iter()
        .map(|width| {
            app.window()
                .set_size(slint::LogicalSize::new(f32::from(*width), WINDOW_HEIGHT_PX));
            settle();
            return (*width, pill_width(app, "CoverTopRow"));
        })
        .collect();
}

/// D166:
/// the button does not flicker:
/// each width gives one form,
/// whether the window grew or shrank to it,
/// and a title that shows whole keeps the label.
#[test]
fn a_width_gives_one_form_whichever_way_the_window_got_there() {
    let widths: Vec<u16> = (360..=556).step_by(4).collect();
    for folder in [
        FITTING_FOLDER,
        MIDDLE_FOLDER,
        FITS_ONLY_WITH_GLYPH_FOLDER,
        STAYS_CUT_FOLDER,
    ] {
        let app = folded_window(folder);
        let growing = forms_over(&app, &widths);
        let reversed: Vec<u16> = widths.iter().rev().copied().collect();
        let mut shrinking = forms_over(&app, &reversed);
        shrinking.reverse();
        assert_eq!(growing, shrinking, "{folder}");
        if folder == FITTING_FOLDER {
            assert!(
                growing.iter().all(|(_, pill)| return *pill > TARGET_PX),
                "never changes: {growing:?}"
            );
        }
        // What:
        // `forms` is the set of pill widths the sweep met for this folder.
        // Why:
        // D226 gives the button three forms, so no width may invent a fourth.
        let mut forms: Vec<f32> = growing.iter().map(|(_, pill)| return *pill).collect();
        forms.sort_by(|left, right| return left.total_cmp(right));
        forms.dedup_by(|left, right| return (*left - *right).abs() <= SIDE_SLACK_PX);
        assert!(
            forms.len() <= 3,
            "{folder} takes at most the three forms, got {forms:?}"
        );
    }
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
        "the title shows whole beside the short label"
    );
    // What:
    // `fitting_pill` is the labelled pill's width on the same pane header.
    // Why:
    // the tight title takes the middle form, wider than the glyph alone and narrower than the full label.
    let fitting_pill = pill_width(&fitting, "UnfoldedFoldersHeader");
    assert!(
        pill > TARGET_PX && pill < fitting_pill,
        "the short Open pill sits between the picture alone ({TARGET_PX} px) and the full label ({fitting_pill} px), got {pill} px"
    );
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

/// The decision of 2026-12-31T08:56:
/// the labelled Open folder button leaves 16 px on both sides of its content,
/// so the glyph and the words sit centered in the pill.
#[test]
fn the_open_folder_button_leaves_sixteen_px_on_both_sides() {
    for (header, app) in [
        ("CoverTopRow", folded_window(FITTING_FOLDER)),
        ("UnfoldedFoldersHeader", unfolded_window(FITTING_FOLDER)),
    ] {
        let pill = box_of(&pill(&app, header));
        let glyph = box_of(&pill_part(&app, header, "OpenPill::open-glyph"));
        let label = box_of(&pill_part(&app, header, "OpenPill::open-label"));
        let before = glyph.0 - pill.0;
        let after = (pill.0 + pill.2) - (label.0 + label.2);
        assert!(
            near(before, SIDE_PADDING_PX, SIDE_SLACK_PX),
            "{header}: {before} px before the glyph, {SIDE_PADDING_PX} px expected"
        );
        assert!(
            near(after, SIDE_PADDING_PX, SIDE_SLACK_PX),
            "{header}: {after} px after the word, {SIDE_PADDING_PX} px expected"
        );
        assert!(
            near(before, after, SIDE_SLACK_PX),
            "{header}: {before} px before the glyph and {after} px after the word differ"
        );
    }
}

/// D226:
/// a title that fits only beside the short label takes `Open`,
/// keeps its title whole,
/// and keeps the spoken name `Open folder`.
#[test]
fn a_title_that_fits_only_beside_the_short_open_label_takes_the_short_word() {
    // What:
    // `full` is the labelled pill and its label at the same narrow width.
    // Why:
    // the middle form is told from the full one by both boxes being narrower.
    let full = folded_window(FITTING_FOLDER);
    let full_pill = pill_width(&full, "CoverTopRow");
    let full_label = box_of(&pill_part(&full, "CoverTopRow", "OpenPill::open-label")).2;
    let app = folded_window(MIDDLE_FOLDER);
    let pill = pill_width(&app, "CoverTopRow");
    assert!(
        pill > TARGET_PX && pill < full_pill,
        "the short Open pill sits between the picture alone ({TARGET_PX} px) and the full label ({full_pill} px), got {pill} px"
    );
    // What:
    // `short_label` is the drawn word's own width in the middle form.
    // Why:
    // `Open` alone is narrower than `Open folder`, so its box must shrink with the pill.
    let short_label = box_of(&pill_part(&app, "CoverTopRow", "OpenPill::open-label")).2;
    assert!(
        short_label > 0.0 && short_label < full_label,
        "the short word draws {short_label} px against the full {full_label} px"
    );
    let title = title_drawn_width(&app, "CoverTopRow");
    assert!(
        title >= title_full_width(&app, "CoverTopRow") - 1.0,
        "the title shows whole beside the short label: {} px of {} px",
        title,
        title_full_width(&app, "CoverTopRow")
    );
    assert_eq!(spoken_names(&app), 1, "the button keeps its spoken name");
}

/// D226:
/// a long title at a narrow width is cut in the middle,
/// stays inside the room beside the picture-alone pill,
/// and the trigger still speaks the whole name.
#[test]
fn a_long_open_header_title_is_cut_in_the_middle_at_a_narrow_width() {
    let app = folded_window(STAYS_CUT_FOLDER);
    let title = title_drawn_width(&app, "CoverTopRow");
    let full = title_full_width(&app, "CoverTopRow");
    assert!(
        title > 0.0 && title < full - 1.0,
        "the title is drawn cut: {title} px of {full} px"
    );
    // What:
    // `pill_box` is the picture-alone pill beside the title.
    // Why:
    // the cut title must end before the pill begins, never under it.
    let pill_box = box_of(&pill(&app, "CoverTopRow"));
    // What:
    // `title_box` is the drawn title's own box.
    // Why:
    // its right edge is where a listener's eyes meet the next control.
    let mut title_boxes = collapsed(&app, "CoverTopRow::title");
    assert_eq!(title_boxes.len(), 1, "exactly one folded title");
    let title_box = title_boxes.remove(0);
    assert!(
        title_box.0 + title_box.2 <= pill_box.0 + SIDE_SLACK_PX,
        "the cut title ends at {} px and the pill starts at {} px",
        title_box.0 + title_box.2,
        pill_box.0
    );
    // What:
    // `spoken` is the trigger's spoken name.
    // Why:
    // the drawn cut must never shorten what a screen reader hears (D226).
    let spoken = format!("Folder: {STAYS_CUT_FOLDER}");
    let heard = ElementHandle::find_by_accessible_label(&app, spoken.as_str())
        .filter(|element| return element.accessible_role() == Some(AccessibleRole::Button))
        .count();
    assert_eq!(heard, 1, "the trigger speaks the whole folder name once");
}

/// What:
/// `ink_in` counts the pixels inside `rect` that differ clearly from the rect's corner pixel.
/// Why:
/// a drawn word is ink on the pill's flat colour,
/// so its pixel count rises and falls with the words actually drawn.
fn ink_in(
    frame: &crate::ui_render_support::Frame,
    rect: (f32, f32, f32, f32),
) -> usize {
    // What:
    // `background` is the pixel at the box's top-left corner, inside the pill but off the glyphs.
    // Why:
    // ink is whatever differs from the flat pill colour around the word.
    let background = frame.at(rect.0 as usize, rect.1 as usize);
    let mut ink = 0;
    for y in rect.1 as usize..(rect.1 + rect.3) as usize {
        for x in rect.0 as usize..(rect.0 + rect.2) as usize {
            let pixel = frame.at(x, y);
            if pixel
                .iter()
                .zip(background.iter())
                .any(|(ink_byte, flat_byte)| return ink_byte.abs_diff(*flat_byte) > 60)
            {
                ink += 1;
            }
        }
    }
    return ink;
}

/// D226:
/// the three Open forms draw their words,
/// and a long title's tail ink reaches the end of its room.
/// When `MUSIC_PLAYER_HEADER_PICTURES` names a folder,
/// each form's header band is also saved there as a picture.
#[test]
fn the_open_header_picture_shows_the_three_forms_and_the_middle_cut() {
    // What:
    // `forms` pairs each folder with the picture its header band saves as.
    // Why:
    // one folder per form keeps every picture's reason readable.
    let forms: [(&str, &str); 3] = [
        (FITTING_FOLDER, "open-folder.png"),
        (MIDDLE_FOLDER, "open-short.png"),
        (STAYS_CUT_FOLDER, "open-picture.png"),
    ];
    // What:
    // `label_inks` is the drawn word's ink count in each form, in `forms` order.
    // Why:
    // `Open` must ink less than `Open folder`, and the picture alone none at all.
    let mut label_inks: Vec<usize> = Vec::new();
    // What:
    // `rendered` is the one software window of this thread, retitled per form.
    // Why:
    // a thread installs its platform once,
    // and every form stands at the same narrow width.
    let rendered = Rendered::new(360, 900);
    for (folder, picture) in forms {
        rendered.app.set_folded_title(folder.into());
        let frame = rendered.frame_image_after(16);
        // What:
        // `label_ink` is the ink inside the drawn label's box, or zero when no label is drawn.
        // Why:
        // the glyph-only form draws no word beside its picture.
        let label_ink = if label_count(&rendered.app, "CoverTopRow") == 1 {
            ink_in(
                &frame,
                box_of(&pill_part(
                    &rendered.app,
                    "CoverTopRow",
                    "OpenPill::open-label",
                )),
            )
        } else {
            0
        };
        label_inks.push(label_ink);
        if folder == STAYS_CUT_FOLDER {
            // What:
            // `title_box` is the cut title's drawn box.
            // Why:
            // the name's own end must ink the box's last columns, not vanish at an end cut.
            let mut title_boxes = collapsed(&rendered.app, "CoverTopRow::title");
            assert_eq!(title_boxes.len(), 1, "exactly one folded title");
            let title_box = title_boxes.remove(0);
            let tail = (
                title_box.0 + title_box.2 - 24.0,
                title_box.1,
                24.0,
                title_box.3,
            );
            assert!(
                ink_in(&frame, tail) > 10,
                "the cut title's tail letters are drawn at its right end"
            );
        }
        // What:
        // `pictures` is the folder the run's environment names for the header pictures.
        // Why:
        // a reader of the report looks at the drawn forms,
        // which no assertion can show them.
        if let Ok(folder_path) = std::env::var("MUSIC_PLAYER_HEADER_PICTURES") {
            std::fs::create_dir_all(&folder_path).expect("the picture folder is made");
            // What:
            // `band` holds the header band's pixels, eighty rows from the window's top.
            // Why:
            // the forms stand in the band,
            // and the rest of the window would only bury them.
            let mut band: Vec<u8> = Vec::with_capacity(360 * 80 * 3);
            for y in 0..80_usize {
                for x in 0..360_usize {
                    band.extend_from_slice(&frame.at(x, y));
                }
            }
            let image: image::ImageBuffer<image::Rgb<u8>, Vec<u8>> =
                image::ImageBuffer::from_raw(360, 80, band).expect("the band is 360 by 80");
            image
                .save_with_format(
                    std::path::Path::new(&folder_path).join(picture),
                    image::ImageFormat::Png,
                )
                .expect("the header picture is written");
        }
    }
    assert!(
        label_inks[0] > label_inks[1] && label_inks[1] > 10 && label_inks[2] == 0,
        "the drawn words ink down from full to short to none: {label_inks:?}"
    );
}

/// D139:
/// the glyph-only button keeps the tooltip and the spoken name the labelled one has.
#[test]
fn the_glyph_only_button_keeps_its_tooltip_and_its_spoken_name() {
    let markup = open_pill_markup();
    // The pill's own component, from its declaration to the header that first uses it.
    let start = markup
        .find("component OpenPill inherits Rectangle")
        .expect("the pill is declared");
    let end = markup
        .find("export component CoverTopRow")
        .expect("the cover header follows the pill");
    let pill = &markup[start..end];
    assert!(
        pill.contains("Tooltip {"),
        "the pill keeps a tooltip in both forms"
    );
    assert!(
        pill.contains("Tip {"),
        "the tooltip draws the player's own tip surface"
    );
    assert!(
        pill.contains("spoken-name: \"Open folder\";"),
        "the pill keeps its spoken name in both forms"
    );
    assert!(
        pill.contains("text: \"Open a folder ("),
        "the tooltip still names the action and its shortcut"
    );
}
