//! Window tests that every visible text on the pages the system text size grows fits its box and
//! overlaps no other text,
//! at 100,
//! 130 and 200 percent,
//! in a wide and a narrow window.
//! What:
//! each test draws the real window on the software renderer,
//! walks the visible text elements of
//! one page,
//! reads their boxes,
//! and measures what each text needs at its drawn font size and
//! width with a standalone text probe on its own thread.
//! Why:
//! a fixed height that was right for one line cuts the top or bottom of a larger line,
//! and a line
//! that grew into the line below overlaps it;
//! a box check against the text's own measured line
//! height sees that without guessing from pixels.
//! Note:
//! element lookup by type name and id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the
//! repo test task sets.

/// Imports the queue of expected texts per id.
use std::collections::HashMap;
/// Imports the double-ended queue that pops expected texts in tree order.
use std::collections::VecDeque;
/// Imports the folder path type for the optional pictures of the pages.
use std::path::PathBuf;

/// Imports the element handle that points at a drawn element.
use i_slint_backend_testing::ElementHandle;
/// Imports the component handle that sizes and shows a window.
use slint::ComponentHandle;
/// Imports the list model that reads the menu,
/// feedback and text-size items.
use slint::Model;

/// Imports the engine update that loads the invented library.
use music_player::command::Update;

/// Imports the focus helper that moves the keyboard to the track list before opening the menu.
use crate::ui_focus_ring_tests::tab_to;
/// Imports the software renderer helpers and the frame type.
use crate::ui_render_support::{
    Frame,
    Rendered,
    draw_frame,
    install_software_platform,
};
/// Imports the key helpers and the window settling helper.
use crate::ui_test_support::{
    settle,
    tap,
};
/// Imports the functions that write a text scale into the `Sp` global.
use crate::ui_text_scale::{
    scaled_px_at_factor,
    set_text_scale,
    set_text_scale_on,
};
/// Imports the window under test and the standalone tip and badge window.
use crate::{
    AppWindow,
    TipWindow,
};

/// The narrow window width,
/// the folded cover width,
/// of the owner's screen.
const NARROW_PX: usize = 443;
/// A wide unfolded window.
const WIDE_PX: usize = 900;
/// The tall window both layouts fit in unless a case tests a low one.
const TALL_PX: usize = 900;
/// The scales the text sizes take:
/// 100,
/// 130 and 200 percent.
const SCALES: [f32; 3] = [1.0, 1.3, 2.0];
/// Twice the largest audited scale:
/// there a 12 px clock is 48 px and its line is taller than the 48 px target,
/// so the seek row has to grow with the clocks.
const TALL_CLOCK_SCALE: f32 = SCALES[2] * 2.0;
/// The longest name of an invented Japanese folder,
/// so a fallback font's taller line and wider name show.
const JAPANESE_FOLDER: &str = "夜明けのランタン コレクション 1999–2026 完全版";
/// An invented Japanese track title.
const JAPANESE_TRACK: &str = "ひかりの庭 (ライブ版)";
/// The shortest English names,
/// so the tests also see a page that fits.
const SHORT_FOLDER: &str = "Abba";
/// A short invented English track title.
const SHORT_TRACK: &str = "Waterloo";
/// How far a drawn box may be shorter than its measured text and still count as fitting,
/// for
/// fractional layout steps.
const TOLERANCE_PX: f32 = 0.75;
/// How far two text boxes may overlap on each axis and still count as separate,
/// for the shared
/// hairline between stacked mode segments.
const OVERLAP_TOLERANCE_PX: f32 = 2.0;

// What:
// `TextMeasureProbe` is a bare text with the drawn font size, weight, family and width.
// Why:
// the height and width a text needs at the width it was given cannot be read from its box, so the
// page tests measure the same string in this window.
slint::slint! {
    #[edition = "1.19"]
    export component TextMeasureProbe inherits Window {
        in property <string> content;
        in property <length> font-size;
        in property <int> font-weight: 400;
        in property <length> text-width;
        in property <bool> wrap-lines;
        default-font-family: "Inter Variable";
        out property <length> needed-height: text-item.preferred-height;
        out property <length> needed-width: text-item.preferred-width;
        text-item := Text {
            width: root.text-width;
            text: root.content;
            font-size: root.font-size;
            font-weight: root.font-weight;
            font-family: "Inter Variable";
            wrap: root.wrap-lines ? word-wrap : no-wrap;
        }
    }
}

/// What:
/// `Flow` says how a text box may handle a text wider than itself.
/// Why:
/// a title or a folder name ends in dots by design,
/// a message wraps,
/// and a label holds its whole
/// text in its own box.
#[derive(Clone, Copy, Debug)]
enum Flow {
    /// The whole text fits its box's width and height.
    Plain,
    /// The box may be narrower than the text,
    /// which ends in dots.
    Elide,
    /// The text wraps inside the box's width.
    Wrap,
}

/// What:
/// `Expected` is one text the page draws:
/// which element,
/// its string,
/// size,
/// weight and flow.
/// Why:
/// the probe needs the string and font the element drew,
/// which an element box alone does not hold.
#[derive(Clone, Debug)]
struct Expected {
    /// Qualified markup id the element carries.
    id: &'static str,
    /// The string the element draws.
    text: String,
    /// Font size in logical pixels at the current scale.
    font_px: f32,
    /// Font weight.
    weight: i32,
    /// How the box may handle a text wider than it.
    flow: Flow,
    /// True when the page may leave this text out,
    /// such as the Open pill's label D166 hides.
    optional: bool,
}

/// What:
/// `Pending` is one measured text awaiting the probe.
/// Why:
/// the probe window replaces the drawn window on the thread,
/// so all boxes are read before it is
/// created.
struct Pending {
    /// Case and element name for a failure message.
    name: String,
    /// The drawn box as `(x, y, width, height)` in the window.
    bounds: (f32, f32, f32, f32),
    /// The expected text.
    expected: Expected,
}

/// What:
/// `MeasureRequest` asks the probe thread for one text's natural and wrapped heights.
/// Why:
/// the probe window runs on a thread of its own,
/// so the request carries only plain values.
struct MeasureRequest {
    /// Text to measure.
    text: String,
    /// Font size in logical pixels.
    font_px: f32,
    /// Font weight.
    weight: i32,
    /// Box width for the wrapped measurement.
    width: f32,
}

/// What:
/// `MeasureResult` is what the probe measured for one request.
/// Why:
/// the audit compares these lengths with the drawn boxes on the main thread.
struct MeasureResult {
    /// Height on one line.
    natural_height: f32,
    /// Width on one line.
    natural_width: f32,
    /// Height wrapped at the box width.
    wrapped_height: f32,
}

/// What:
/// `measure_texts` measures every request with one probe window on a fresh thread.
/// Why:
/// the rendered window already holds this thread's software window,
/// and a Slint window is one per
/// thread,
/// so the probe gets a thread and a window of its own.
fn measure_texts(requests: Vec<MeasureRequest>) -> Vec<MeasureResult> {
    return std::thread::spawn(move || {
        crate::ui_test_support::init_platform();
        let probe = TextMeasureProbe::new().expect("the text probe builds");
        let mut results: Vec<MeasureResult> = Vec::with_capacity(requests.len());
        for request in requests {
            probe.set_content(request.text.as_str().into());
            probe.set_font_size(request.font_px);
            probe.set_font_weight(request.weight);
            probe.set_wrap_lines(false);
            probe.set_text_width(100_000.0);
            let natural_height = probe.get_needed_height();
            let natural_width = probe.get_needed_width();
            probe.set_wrap_lines(true);
            probe.set_text_width(request.width);
            let wrapped_height = probe.get_needed_height();
            results.push(MeasureResult {
                natural_height,
                natural_width,
                wrapped_height,
            });
        }
        return results;
    })
    .join()
    .expect("the text probe thread answers");
}

/// What:
/// `load_japanese_library` fills the window with invented Japanese folder and track names.
/// Why:
/// the fallback font of Japanese has a taller line than Inter,
/// so a box that fits Inter can still
/// cut a Japanese line.
fn load_japanese_library(app: &AppWindow) {
    let names: Vec<String> = vec![
        format!("{JAPANESE_FOLDER}/01 {JAPANESE_TRACK}.flac"),
        format!("{JAPANESE_FOLDER}/02 風の記憶.flac"),
        "港/01 朝の波.flac".to_owned(),
    ];
    let paths: Vec<PathBuf> = names
        .iter()
        .map(|name| return PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.into()));
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(0),
            name: format!("{JAPANESE_FOLDER}/01 {JAPANESE_TRACK}.flac"),
            duration: 275.0,
        },
    );
    crate::ui_screen::apply_update(app, &Update::Position(66.0));
    app.set_deck_title(JAPANESE_TRACK.into());
    app.set_deck_folder(JAPANESE_FOLDER.into());
    app.set_shuffle_folder_label(JAPANESE_FOLDER.into());
    settle();
}

/// What:
/// `load_short_library` gives the window a short English library.
/// Why:
/// a page that fits a long name by wrapping might still cut a short one.
fn load_short_library(app: &AppWindow) {
    let names: Vec<String> = vec![
        format!("{SHORT_FOLDER}/01 {SHORT_TRACK}.flac"),
        format!("{SHORT_FOLDER}/02 Fernando.flac"),
    ];
    let paths: Vec<PathBuf> = names
        .iter()
        .map(|name| return PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.into()));
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(0),
            name: format!("{SHORT_FOLDER}/01 {SHORT_TRACK}.flac"),
            duration: 200.0,
        },
    );
    crate::ui_screen::apply_update(app, &Update::Position(100.0));
    app.set_deck_title(SHORT_TRACK.into());
    app.set_deck_folder(SHORT_FOLDER.into());
    app.set_shuffle_folder_label(SHORT_FOLDER.into());
    settle();
}

/// What:
/// `save_picture` writes the frame as a binary PPM when `MUSIC_PLAYER_FIT_SHOTS_DIR` names a folder.
/// Why:
/// the report keeps pictures of every page at 200 percent,
/// and only the test run has the drawn
/// frame.
fn save_picture(
    frame: &Frame,
    name: &str,
) {
    let Some(directory) = std::env::var_os("MUSIC_PLAYER_FIT_SHOTS_DIR") else {
        return;
    };
    let folder = PathBuf::from(directory);
    std::fs::create_dir_all(&folder).expect("the picture folder is made");
    let mut bytes: Vec<u8> = Vec::with_capacity(frame.width * frame.height * 3 + 32);
    let header = format!("P6\n{} {}\n255\n", frame.width, frame.height);
    bytes.extend_from_slice(header.as_bytes());
    for pixel in &frame.pixels {
        bytes.push(pixel.r);
        bytes.push(pixel.g);
        bytes.push(pixel.b);
    }
    let path = folder.join(format!("{name}.ppm"));
    std::fs::write(path, bytes).expect("the page picture is written");
}

/// What:
/// `clock_label` formats whole seconds as `m:ss`,
/// as the deck's clock does.
/// Why:
/// the clocks draw a fixed elapsed time and duration that the deck formats with its own pure rule.
fn clock_label(seconds: f32) -> String {
    let total = seconds.floor() as i64;
    let minutes = total / 60;
    let remainder = total % 60;
    return format!("{minutes}:{remainder:02}");
}

/// What:
/// `expected` builds one expected text entry.
/// Why:
/// keeps the per-page lists short.
fn expected_text(
    id: &'static str,
    text: impl Into<String>,
    font_px: f32,
    weight: i32,
    flow: Flow,
) -> Expected {
    return Expected {
        id,
        text: text.into(),
        font_px,
        weight,
        flow,
        optional: false,
    };
}

/// What:
/// `optional_text` builds an expected text the page may leave out.
/// Why:
/// D166 hides the Open pill's label when the folder title is cut beside it and gets more room
/// without it.
fn optional_text(
    id: &'static str,
    text: impl Into<String>,
    font_px: f32,
    weight: i32,
    flow: Flow,
) -> Expected {
    let mut item = expected_text(id, text, font_px, weight, flow);
    item.optional = true;
    return item;
}

/// What:
/// `collect_scope` walks the visible text elements under one page component and pairs each with
/// its expected text.
/// Why:
/// every visible text of the page is checked,
/// including a new one without an id.
fn collect_scope(
    scope: &ElementHandle,
    origin: (f32, f32),
    expected: Vec<Expected>,
    context: &str,
    pending: &mut Vec<Pending>,
    failures: &mut Vec<String>,
) {
    let mut queues: HashMap<String, VecDeque<Expected>> = HashMap::new();
    for item in expected {
        queues
            .entry(item.id.to_owned())
            .or_default()
            .push_back(item);
    }
    let texts = scope
        .query_descendants()
        .match_predicate(|element| {
            let type_name = element.type_name().unwrap_or_default();
            return type_name == "Text" || type_name == "StyledText" || type_name == "EvenHeadline";
        })
        .find_all();
    for element in texts {
        // A hidden probe text of zero opacity is laid out but never drawn.
        if element.computed_opacity() < 0.9 {
            continue;
        }
        let size = element.size();
        if size.width < 1.0 || size.height < 1.0 {
            continue;
        }
        let Some(id) = element.id().map(|id| return id.to_string()) else {
            failures.push(format!("{context}: a visible text has no markup id"));
            continue;
        };
        // The deck heading's measured lines are checked against their line height separately.
        if id.starts_with("HeadingName::") {
            continue;
        }
        // The shuffle label's middle ellipsis and tail are placed by the deck's own measurement,
        // and their text is a cut part of the folder name the label carries whole.
        if id == "ModeSegment::ellipsis-text" || id == "ModeSegment::tail-text" {
            continue;
        }
        let Some(queue) = queues.get_mut(&id) else {
            failures.push(format!("{context}: unexpected visible text {id}"));
            continue;
        };
        let Some(item) = queue.pop_front() else {
            failures.push(format!("{context}: more drawn {id} texts than expected"));
            continue;
        };
        let position = element.absolute_position();
        pending.push(Pending {
            name: format!("{context}: {id} ({:?})", item.text),
            bounds: (
                position.x + origin.0,
                position.y + origin.1,
                size.width,
                size.height,
            ),
            expected: item,
        });
    }
    for (id, queue) in queues {
        let required = queue.iter().filter(|item| return !item.optional).count();
        if required > 0 {
            failures.push(format!(
                "{context}: {id} was expected {required} more time(s) than it is drawn"
            ));
        }
    }
}

/// What:
/// `audit_collected` measures every collected text with the probe and refuses one whose box is too
/// small for its text,
/// one whose non-wrapping text is wider than its box without dots,
/// and two
/// whose boxes overlap.
/// Why:
/// the probe gives the height and width a text needs at the drawn width and font,
/// which is the
/// fact a fixed height can break.
fn audit_collected(
    pending: &[Pending],
    failures: &mut Vec<String>,
) {
    let requests: Vec<MeasureRequest> = pending
        .iter()
        .map(|item| {
            return MeasureRequest {
                text: item.expected.text.clone(),
                font_px: item.expected.font_px,
                weight: item.expected.weight,
                width: item.bounds.2,
            };
        })
        .collect();
    let results = measure_texts(requests);
    for (item, result) in pending.iter().zip(results.iter()) {
        let (_, _, width, height) = item.bounds;
        match item.expected.flow {
            Flow::Plain => {
                if height + TOLERANCE_PX < result.natural_height {
                    failures.push(format!(
                        "{} is cut at its top or bottom: box {height} px high, its text takes {} px",
                        item.name, result.natural_height
                    ));
                }
                if width + TOLERANCE_PX < result.natural_width {
                    failures.push(format!(
                        "{} is cut at its right: box {width} px wide, its text takes {} px",
                        item.name, result.natural_width
                    ));
                }
            }
            Flow::Elide => {
                if height + TOLERANCE_PX < result.natural_height {
                    failures.push(format!(
                        "{} is cut at its top or bottom: box {height} px high, its text takes {} px",
                        item.name, result.natural_height
                    ));
                }
            }
            Flow::Wrap => {
                if height + TOLERANCE_PX < result.wrapped_height {
                    failures.push(format!(
                        "{} is cut at its top or bottom: box {height} px high, its text wraps to {} px",
                        item.name, result.wrapped_height
                    ));
                }
                if result.wrapped_height <= result.natural_height + TOLERANCE_PX
                    && width + TOLERANCE_PX < result.natural_width
                {
                    failures.push(format!(
                        "{} does not fit and cannot wrap: box {width} px wide, its text takes {} px",
                        item.name, result.natural_width
                    ));
                }
            }
        }
    }
    for first in 0..pending.len() {
        for second in first + 1..pending.len() {
            let a = &pending[first];
            let b = &pending[second];
            let overlap_width =
                (a.bounds.0 + a.bounds.2).min(b.bounds.0 + b.bounds.2) - a.bounds.0.max(b.bounds.0);
            let overlap_height =
                (a.bounds.1 + a.bounds.3).min(b.bounds.1 + b.bounds.3) - a.bounds.1.max(b.bounds.1);
            if overlap_width <= OVERLAP_TOLERANCE_PX || overlap_height <= OVERLAP_TOLERANCE_PX {
                continue;
            }
            failures.push(format!(
                "{} and {} overlap by {:.0} by {:.0} px",
                a.name, b.name, overlap_width, overlap_height
            ));
        }
    }
}

/// What:
/// `ThemeSizes` holds the drawn font sizes of the theme roles a page uses.
/// Why:
/// each drawn text is measured at its own drawn font size.
struct ThemeSizes {
    body_small: f32,
    body_medium: f32,
    body_large: f32,
    label_large: f32,
    title_medium: f32,
    title_large: f32,
    pane_title: f32,
}

/// What:
/// `theme_sizes` reads the theme roles from the window and the pane-title size from the shared text
/// scale table.
/// Why:
/// the theme roles already pass through `Sp.of`,
/// so reading them gives the drawn pixel sizes.
fn theme_sizes(app: &AppWindow) -> ThemeSizes {
    let theme = app.global::<crate::Theme>();
    let pane_base = app.global::<crate::TextSize>().get_pane_title();
    return ThemeSizes {
        body_small: theme.get_body_small(),
        body_medium: theme.get_body_medium(),
        body_large: theme.get_body_large(),
        label_large: theme.get_label_large(),
        title_medium: theme.get_title_medium(),
        title_large: theme.get_title_large(),
        pane_title: scaled_px_at_factor(pane_base),
    };
}

/// What:
/// `no_extra_failures` is the empty check for the pages that need none beyond their text list.
/// Why:
/// `audit_every_scale` runs one extra check per page,
/// and most pages have none.
fn no_extra_failures(
    _app: &AppWindow,
    _context: &str,
) -> Vec<String> {
    return Vec::new();
}

/// What:
/// `deck_failures` checks the playback controls' heading line height.
/// Why:
/// the heading is placed by the shared paired-text solver,
/// so its measured line height,
/// not a
/// fixed box,
/// must hold its folder and title strings.
fn deck_failures(
    app: &AppWindow,
    context: &str,
) -> Vec<String> {
    let sizes = theme_sizes(app);
    let line_height = sizes.title_medium * 1.5;
    let requests: Vec<MeasureRequest> = [
        (app.get_deck_folder().to_string(), 500),
        (app.get_deck_title().to_string(), 700),
    ]
    .into_iter()
    .map(|(text, weight)| {
        return MeasureRequest {
            text,
            font_px: sizes.title_medium,
            weight,
            width: 1000.0,
        };
    })
    .collect();
    let results = measure_texts(requests);
    let mut failures: Vec<String> = Vec::new();
    for result in results {
        if line_height + TOLERANCE_PX < result.natural_height {
            failures.push(format!(
                "{context}: the deck heading line is {line_height} px high, its text takes {} px",
                result.natural_height
            ));
        }
    }
    return failures;
}

/// What:
/// `audit_every_scale` runs `prepare` at each scale on both window shapes,
/// draws the page,
/// checks
/// every expected text and saves a picture when asked.
/// Why:
/// the brief asks for every page at 100,
/// 130 and 200 percent,
/// wide and narrow.
fn audit_every_scale(
    page: &str,
    windows: &[(usize, usize)],
    prepare: fn(&Rendered, &AppWindow, f32) -> Vec<(ElementHandle, Vec<Expected>, (f32, f32))>,
    extra: fn(&AppWindow, &str) -> Vec<String>,
) -> Vec<String> {
    let mut failures: Vec<String> = Vec::new();
    for &(width, height) in windows {
        for scale in SCALES {
            let page = page.to_owned();
            let case_failures = std::thread::spawn(move || {
                let rendered = Rendered::new(width, height);
                set_text_scale(&rendered.app, scale);
                settle();
                rendered.wait(200);
                let scopes = prepare(&rendered, &rendered.app, scale);
                let frame = rendered.frame();
                let case = format!("{page} at {:.0}% in {width}x{height}", scale * 100.0);
                save_picture(
                    &frame,
                    &format!("{}_{}x{}_{:.0}", page, width, height, scale * 100.0),
                );
                let mut failures: Vec<String> = Vec::new();
                let mut pending: Vec<Pending> = Vec::new();
                for (scope, expected, origin) in scopes {
                    collect_scope(&scope, origin, expected, &case, &mut pending, &mut failures);
                }
                audit_collected(&pending, &mut failures);
                failures.extend(extra(&rendered.app, &case));
                failures
            })
            .join()
            .expect("the page draws");
            failures.extend(case_failures);
        }
    }
    return failures;
}

/// What:
/// `deck_scopes` lists the visible playback control decks and the round button of the window with
/// their expected texts.
/// Why:
/// a compact window draws the deck as a round button,
/// and a tall one draws it in its place.
fn deck_scopes(
    app: &AppWindow,
    scale: f32,
) -> Vec<(ElementHandle, Vec<Expected>, (f32, f32))> {
    let sizes = theme_sizes(app);
    let mut scopes: Vec<(ElementHandle, Vec<Expected>, (f32, f32))> = Vec::new();
    let folder = app.get_deck_folder().to_string();
    let title = app.get_deck_title().to_string();
    let subtitle = app.get_deck_subtitle().to_string();
    let shuffle = app.get_shuffle_folder_label().to_string();
    for root in ElementHandle::find_by_element_type_name(app, "TransportDeck") {
        if app.get_deck_short() {
            continue;
        }
        let mut expected: Vec<Expected> = Vec::new();
        expected.push(expected_text(
            "TransportDeck::sep-text",
            "/",
            sizes.title_medium,
            400,
            Flow::Plain,
        ));
        expected.push(expected_text(
            "TransportDeck::subtitle-text",
            subtitle.clone(),
            sizes.body_small,
            400,
            Flow::Plain,
        ));
        expected.push(expected_text(
            "TransportDeck::elapsed-text",
            clock_label(app.get_position()),
            sizes.body_small,
            400,
            Flow::Plain,
        ));
        expected.push(expected_text(
            "TransportDeck::total-text",
            clock_label(app.get_duration()),
            sizes.body_small,
            400,
            Flow::Plain,
        ));
        expected.push(expected_text(
            "ModeSegment::label-text",
            "Repeat",
            sizes.label_large,
            500,
            Flow::Plain,
        ));
        expected.push(expected_text(
            "ModeSegment::label-text",
            "In order",
            sizes.label_large,
            500,
            Flow::Plain,
        ));
        expected.push(expected_text(
            "ModeSegment::label-text",
            format!("Shuffle {shuffle}"),
            sizes.label_large,
            500,
            Flow::Elide,
        ));
        expected.push(expected_text(
            "ModeSegment::label-text",
            "Shuffle all",
            sizes.label_large,
            500,
            Flow::Plain,
        ));
        scopes.push((root, expected, (0.0, 0.0)));
    }
    let _ = scale;
    for root in ElementHandle::find_by_element_type_name(app, "DeckAsAButton") {
        if !app.get_deck_short() {
            continue;
        }
        let album_letter = folder
            .chars()
            .next()
            .map(|letter| return letter.to_string())
            .unwrap_or_else(|| return "–".to_owned());
        let track_letter = title
            .chars()
            .next()
            .map(|letter| return letter.to_string())
            .unwrap_or_else(|| return "–".to_owned());
        let expected: Vec<Expected> = vec![
            expected_text(
                "QuarterLetter::letter-text",
                album_letter,
                sizes.title_medium,
                600,
                Flow::Plain,
            ),
            expected_text(
                "QuarterLetter::letter-text",
                track_letter,
                sizes.title_medium,
                600,
                Flow::Plain,
            ),
        ];
        scopes.push((root, expected, (0.0, 0.0)));
    }
    return scopes;
}

/// What:
/// `bar_scopes` lists the visible header bars with their expected texts.
/// Why:
/// the folded cover has its top row and the unfolded layout has its two pane headers.
fn bar_scopes(
    app: &AppWindow,
    folder: &str,
    library: &str,
) -> Vec<(ElementHandle, Vec<Expected>, (f32, f32))> {
    let sizes = theme_sizes(app);
    let mut scopes: Vec<(ElementHandle, Vec<Expected>, (f32, f32))> = Vec::new();
    if app.get_unfolded() {
        for root in ElementHandle::find_by_element_type_name(app, "UnfoldedFoldersHeader") {
            scopes.push((
                root,
                vec![
                    expected_text(
                        "UnfoldedFoldersHeader::title-text",
                        library,
                        sizes.pane_title,
                        400,
                        Flow::Elide,
                    ),
                    optional_text(
                        "OpenPill::open-label",
                        "Open folder",
                        sizes.label_large,
                        500,
                        Flow::Plain,
                    ),
                ],
                (0.0, 0.0),
            ));
        }
        for root in ElementHandle::find_by_element_type_name(app, "UnfoldedTrackHeader") {
            scopes.push((
                root,
                vec![expected_text(
                    "UnfoldedTrackHeader::pane-title",
                    folder,
                    sizes.pane_title,
                    400,
                    Flow::Elide,
                )],
                (0.0, 0.0),
            ));
        }
    } else {
        for root in ElementHandle::find_by_element_type_name(app, "CoverTopRow") {
            scopes.push((
                root,
                vec![
                    expected_text(
                        "CoverTopRow::title",
                        folder,
                        sizes.title_medium,
                        500,
                        Flow::Elide,
                    ),
                    optional_text(
                        "OpenPill::open-label",
                        "Open folder",
                        sizes.label_large,
                        500,
                        Flow::Plain,
                    ),
                ],
                (0.0, 0.0),
            ));
        }
    }
    for root in ElementHandle::find_by_element_type_name(app, "HeaderActions") {
        scopes.push((root, Vec::new(), (0.0, 0.0)));
    }
    return scopes;
}

#[test]
fn the_clocks_keep_their_line_at_twice_the_largest_audited_text_scale() {
    let failures = std::thread::spawn(move || {
        // Twice the tall window keeps the deck in its place at this scale instead of the round button.
        let rendered = Rendered::new(NARROW_PX, TALL_PX * 2);
        set_text_scale(&rendered.app, TALL_CLOCK_SCALE);
        settle();
        rendered.wait(200);
        load_short_library(&rendered.app);
        settle();
        let case = format!("playback controls at {:.0}%", TALL_CLOCK_SCALE * 100.0);
        let sizes = theme_sizes(&rendered.app);
        let clocks = [
            (
                "TransportDeck::elapsed-text",
                clock_label(rendered.app.get_position()),
            ),
            (
                "TransportDeck::total-text",
                clock_label(rendered.app.get_duration()),
            ),
        ];
        let mut pending: Vec<Pending> = Vec::new();
        let mut failures: Vec<String> = Vec::new();
        for (id, text) in clocks {
            let clock = ElementHandle::find_by_element_id(&rendered.app, id)
                .next()
                .expect("the clock label is drawn");
            let position = clock.absolute_position();
            let size = clock.size();
            pending.push(Pending {
                name: format!("{case}: {id} ({text:?})"),
                bounds: (position.x, position.y, size.width, size.height),
                expected: expected_text(id, text, sizes.body_small, 400, Flow::Plain),
            });
        }
        audit_collected(&pending, &mut failures);
        failures
    })
    .join()
    .expect("the playback controls draw");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_playback_controls() {
    let failures = audit_every_scale(
        "playback_controls",
        &[(NARROW_PX, TALL_PX), (WIDE_PX, 700), (370, 427)],
        |_rendered, app, scale| {
            load_japanese_library(app);
            settle();
            deck_scopes(app, scale)
        },
        deck_failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_header_bars_and_badges() {
    let failures = audit_every_scale(
        "header_bars",
        &[(NARROW_PX, TALL_PX), (WIDE_PX, 700)],
        |_rendered, app, _scale| {
            load_japanese_library(app);
            app.set_folded_title(JAPANESE_FOLDER.into());
            app.set_folder_title(JAPANESE_FOLDER.into());
            app.set_library_name(JAPANESE_FOLDER.into());
            settle();
            bar_scopes(app, JAPANESE_FOLDER, JAPANESE_FOLDER)
        },
        no_extra_failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_song_menu() {
    let failures = audit_every_scale(
        "song_menu",
        &[(NARROW_PX, TALL_PX), (WIDE_PX, 700)],
        |rendered, app, _scale| {
            load_japanese_library(app);
            settle();
            tab_to(rendered, "track-list");
            tap(app, "Menu");
            rendered.wait(200);
            assert!(app.get_menu_open(), "the menu is open");
            let menu = ElementHandle::find_by_element_type_name(app, "TrackMenu")
                .find(|found| {
                    let size = found.size();
                    return size.width > 1.0 && size.height > 1.0;
                })
                .expect("the menu card is drawn");
            let sizes = theme_sizes(app);
            let mut expected: Vec<Expected> = vec![expected_text(
                "TrackMenu::heading-text",
                app.get_menu_title().to_string(),
                sizes.body_small,
                400,
                Flow::Elide,
            )];
            let items = app.get_menu_items();
            for index in 0..items.row_count() {
                let item = items.row_data(index).expect("the menu row exists");
                expected.push(expected_text(
                    "TrackMenu::row-label",
                    item.label.to_string(),
                    sizes.label_large,
                    400,
                    Flow::Wrap,
                ));
                if !item.value.is_empty() {
                    expected.push(expected_text(
                        "TrackMenu::row-value",
                        format!(" · {}", item.value),
                        sizes.label_large,
                        400,
                        Flow::Plain,
                    ));
                }
                expected.push(expected_text(
                    "TrackMenu::row-shortcut",
                    item.shortcut.to_string(),
                    sizes.body_small,
                    400,
                    Flow::Plain,
                ));
            }
            // Menu rows report their boxes relative to the popup, so the card's own origin is added
            // to each text box before the overlap comparison.
            vec![(
                menu,
                expected,
                (app.get_menu_card_x(), app.get_menu_card_y()),
            )]
        },
        no_extra_failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_messages() {
    let failures = audit_every_scale(
        "messages",
        &[(NARROW_PX, TALL_PX), (WIDE_PX, 700)],
        |rendered, app, _scale| {
            load_japanese_library(app);
            settle();
            let long_name =
                format!("{JAPANESE_FOLDER} - {JAPANESE_TRACK} (ライブ版 完全収録).flac");
            crate::ui_overlays::show_undo(
                app,
                &crate::ui_menu_model::moved_to_trash_text(&long_name),
                PathBuf::from("/nonexistent-library").join(&long_name),
            );
            crate::ui_overlays::show_notice(
                app,
                "クリップボードへコピーしました: ひかりの庭 (ライブ版) 完全収録.flac",
            );
            settle();
            rendered.wait(300);
            let overlay = ElementHandle::find_by_element_type_name(app, "FeedbackOverlay")
                .find(|found| {
                    let size = found.size();
                    return size.width > 1.0 && size.height > 1.0;
                })
                .expect("the feedback overlay is drawn");
            let sizes = theme_sizes(app);
            let mut expected: Vec<Expected> = Vec::new();
            let items = app.get_feedback_items();
            for index in 0..items.row_count() {
                let item = items.row_data(index).expect("the message exists");
                expected.push(expected_text(
                    "FeedbackOverlay::message-text",
                    item.text.to_string(),
                    sizes.body_medium,
                    400,
                    Flow::Wrap,
                ));
                if !item.action_label.is_empty() {
                    expected.push(expected_text(
                        "FeedbackOverlay::action-text",
                        item.action_label.to_string(),
                        sizes.label_large,
                        700,
                        Flow::Plain,
                    ));
                }
            }
            vec![(overlay, expected, (0.0, 0.0))]
        },
        no_extra_failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_on_the_page_without_music() {
    let failures = audit_every_scale(
        "page_without_music",
        &[(NARROW_PX, TALL_PX), (WIDE_PX, 700)],
        |_rendered, app, _scale| {
            crate::ui_screen::apply_update(app, &Update::SourceRoot(None));
            app.set_first_run_state(1);
            let title = "音楽フォルダーが見つかりません";
            let body = "このフォルダーを開いて、その中の曲を一覧にしてください。サブフォルダーも含めて探します。";
            let label = "フォルダーを開く";
            app.set_first_run_title(title.into());
            app.set_first_run_body(body.into());
            app.set_first_run_primary_label(label.into());
            settle();
            let sizes = theme_sizes(app);
            let mut scopes: Vec<(ElementHandle, Vec<Expected>, (f32, f32))> = Vec::new();
            for root in ElementHandle::find_by_element_type_name(app, "FirstRunPane") {
                if root.size().width < 1.0 {
                    continue;
                }
                scopes.push((
                    root,
                    vec![
                        expected_text(
                            "FirstRunWords::headline",
                            title,
                            sizes.title_large,
                            400,
                            Flow::Wrap,
                        ),
                        expected_text(
                            "FirstRunWords::body-line",
                            body,
                            sizes.body_large,
                            400,
                            Flow::Wrap,
                        ),
                        expected_text(
                            "FirstRunPane::primary-label-text",
                            label,
                            sizes.label_large,
                            500,
                            Flow::Plain,
                        ),
                    ],
                    (0.0, 0.0),
                ));
            }
            for root in ElementHandle::find_by_element_type_name(app, "FirstRunInControls") {
                if root.size().width < 1.0 {
                    continue;
                }
                scopes.push((
                    root,
                    vec![
                        expected_text(
                            "FirstRunInControls::headline-text",
                            title,
                            sizes.body_medium,
                            500,
                            Flow::Wrap,
                        ),
                        expected_text(
                            "FirstRunInControls::body-line",
                            body,
                            sizes.body_small,
                            400,
                            Flow::Wrap,
                        ),
                    ],
                    (0.0, 0.0),
                ));
            }
            scopes
        },
        no_extra_failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_tips_and_badges() {
    let mut failures: Vec<String> = Vec::new();
    for scale in SCALES {
        let case_failures = std::thread::spawn(move || {
            let long_tip =
                "Show the folder of the playing track (夜明けのランタン コレクション 1999–2026 完全版)";
            let window = install_software_platform();
            let tip_window =
                TipWindow::new().expect("the tip window builds on the software renderer");
            tip_window
                .window()
                .set_size(slint::PhysicalSize::new(480, 320));
            tip_window
                .global::<crate::Theme>()
                .set_scheme_override(1);
            set_text_scale_on(&tip_window, scale);
            tip_window.set_tip_text(long_tip.into());
            tip_window.set_badge_text("Ctrl+Shift+E".into());
            tip_window.show().expect("the tip window shows");
            slint::platform::update_timers_and_animations();
            let frame = draw_frame(&window, 480, 320);
            let case = format!("tips and badges at {:.0}%", scale * 100.0);
            save_picture(&frame, &format!("tips_and_badges_{:.0}", scale * 100.0));
            let theme = tip_window.global::<crate::Theme>();
            let sizes = ThemeSizes {
                body_small: theme.get_body_small(),
                body_medium: theme.get_body_medium(),
                body_large: theme.get_body_large(),
                label_large: theme.get_label_large(),
                title_medium: theme.get_title_medium(),
                title_large: theme.get_title_large(),
                pane_title: 0.0,
            };
            let mut failures: Vec<String> = Vec::new();
            let mut pending: Vec<Pending> = Vec::new();
            let tip = ElementHandle::find_by_element_type_name(&tip_window, "Tip")
                .find(|found| return found.size().width > 1.0)
                .expect("the tip is drawn");
            collect_scope(
                &tip,
                (0.0, 0.0),
                vec![expected_text(
                    "Tip::label",
                    long_tip,
                    sizes.body_medium,
                    400,
                    Flow::Wrap,
                )],
                &case,
                &mut pending,
                &mut failures,
            );
            let badge = ElementHandle::find_by_element_type_name(&tip_window, "KeyBadge")
                .find(|found| return found.size().width > 1.0)
                .expect("the badge is drawn");
            collect_scope(
                &badge,
                (0.0, 0.0),
                vec![expected_text(
                    "KeyBadge::label",
                    "Ctrl+Shift+E",
                    sizes.body_small,
                    700,
                    Flow::Plain,
                )],
                &case,
                &mut pending,
                &mut failures,
            );
            audit_collected(&pending, &mut failures);
            failures
        })
        .join()
        .expect("the tip window draws");
        failures.extend(case_failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What:
/// `short_names_also_fit` runs the playback controls and the headers with short names at every
/// scale.
/// Why:
/// a page that only fits a long name because it wrapped might still cut a short one.
#[test]
fn short_names_also_fit_in_the_playback_controls_and_headers() {
    let mut failures: Vec<String> = Vec::new();
    for &(width, height) in &[(NARROW_PX, TALL_PX), (WIDE_PX, 700)] {
        for scale in SCALES {
            let case_failures = std::thread::spawn(move || {
                let rendered = Rendered::new(width, height);
                set_text_scale(&rendered.app, scale);
                settle();
                rendered.wait(200);
                load_short_library(&rendered.app);
                rendered.app.set_folded_title(SHORT_FOLDER.into());
                rendered.app.set_folder_title(SHORT_FOLDER.into());
                rendered.app.set_library_name(SHORT_FOLDER.into());
                settle();
                rendered.wait(100);
                let frame = rendered.frame();
                let case = format!("short names at {:.0}% in {width}x{height}", scale * 100.0);
                save_picture(
                    &frame,
                    &format!("short_names_{width}x{height}_{:.0}", scale * 100.0),
                );
                let mut failures: Vec<String> = Vec::new();
                let mut pending: Vec<Pending> = Vec::new();
                let mut scopes = deck_scopes(&rendered.app, scale);
                scopes.extend(bar_scopes(&rendered.app, SHORT_FOLDER, SHORT_FOLDER));
                for (scope, expected, origin) in scopes {
                    collect_scope(&scope, origin, expected, &case, &mut pending, &mut failures);
                }
                audit_collected(&pending, &mut failures);
                failures.extend(deck_failures(&rendered.app, &case));
                failures
            })
            .join()
            .expect("the short names draw");
            failures.extend(case_failures);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
