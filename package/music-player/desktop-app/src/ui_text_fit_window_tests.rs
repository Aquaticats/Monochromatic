//! Window tests that every visible text on the pages the system text size grows fits its box and
//! overlaps no other text,
//! at 100,
//! 130 and 200 percent,
//! in a wide and a narrow window.
//! What:
//! each test draws the real window on the software renderer,
//! walks the visible text elements of
//! one page,
//! and reads their boxes and pixels.
//! Why:
//! a fixed height that was right for one line cuts the top or bottom of a larger line,
//! and a line
//! that grew into the line below overlaps it;
//! neither shows in a property,
//! only in the drawn box
//! and the pixels.
//! Note:
//! element lookup by type name and inherits needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which
//! the repo test task sets.

/// Imports the map that counts the colours of one text box.
use std::collections::HashMap;
/// Imports the folder path type for the optional pictures of the pages.
use std::path::PathBuf;

/// Imports the element handle that points at a drawn element.
use i_slint_backend_testing::ElementHandle;
/// Imports the component handle that sizes and shows a window.
use slint::ComponentHandle;

/// Imports the engine update that loads the invented library.
use music_player::command::Update;

/// Imports the window under test and the standalone tip and badge window.
use crate::{
    AppWindow,
    TipWindow,
};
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
/// Imports the function that writes a text scale into the `Sp` global.
use crate::ui_text_scale::{
    set_text_scale,
    set_text_scale_on,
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
/// How far a pixel may differ from its box's background colour and still count as background.
const INK_DIFFERENCE: u8 = 40;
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
/// `dominant_colour` gives the colour most pixels of a rectangle hold.
/// Why:
/// the background of a text box is the majority colour,
/// and every other colour is glyph ink.
fn dominant_colour(
    frame: &Frame,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> [u8; 3] {
    let mut counts: HashMap<[u8; 3], usize> = HashMap::new();
    for y in y0..y1 {
        for x in x0..x1 {
            *counts.entry(frame.at(x, y)).or_insert(0) += 1;
        }
    }
    let (colour, _) = counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .unwrap_or(([0, 0, 0], 0));
    return colour;
}

/// What:
/// `is_ink` says whether one pixel differs enough from the box background to be part of a glyph.
fn is_ink(
    pixel: [u8; 3],
    background: [u8; 3],
) -> bool {
    return pixel
        .iter()
        .zip(background.iter())
        .any(|(one, other)| return one.abs_diff(*other) > INK_DIFFERENCE);
}

/// What:
/// `DrawnText` is one visible text element:
/// where its box stands and where its ink lies.
/// Why:
/// the cut check compares the ink's rows with the box's edges,
/// and the overlap check compares
/// one text's box with another's ink.
struct DrawnText {
    /// A readable name for the failure message,
    /// its id or type and position.
    name: String,
    /// Left edge of the box in the window.
    x: f32,
    /// Top edge of the box in the window.
    y: f32,
    /// Width of the box.
    width: f32,
    /// Height of the box.
    height: f32,
    /// Every pixel of the box that differs from its background.
    ink: Vec<(usize, usize)>,
}

/// What:
/// `audit_texts` walks the visible text elements under `root`,
/// refuses one whose ink touches the
/// top or bottom of its box,
/// and refuses two whose boxes and ink overlap.
/// Why:
/// the pages this branch grows must show every line whole and clear of the next at every scale.
fn audit_texts(
    root: &ElementHandle,
    frame: &Frame,
    origin: (f32, f32),
    context: &str,
) -> Vec<String> {
    let mut failures: Vec<String> = Vec::new();
    let texts = root.query_descendants().match_inherits("Text").find_all();
    let mut drawn: Vec<DrawnText> = Vec::new();
    let text_boxes = texts;
    // The page's own box clips what lies outside it, such as a scrolled-out line of a Flickable.
    let root_position = root.absolute_position();
    let root_size = root.size();
    let clip_left = root_position.x + origin.0;
    let clip_top = root_position.y + origin.1;
    let clip_right = clip_left + root_size.width;
    let clip_bottom = clip_top + root_size.height;
    for element in text_boxes {
        // A hidden probe text of zero opacity is laid out but never drawn; its box overlaps real
        // text without drawing anything.
        if element.computed_opacity() < 0.9 {
            continue;
        }
        let position = element.absolute_position();
        let size = element.size();
        if size.width < 1.0 || size.height < 1.0 {
            continue;
        }
        let x = position.x + origin.0;
        let y = position.y + origin.1;
        let width = size.width;
        let height = size.height;
        let x0 = x.floor();
        let y0 = y.floor();
        let x1 = (x + width).ceil();
        let y1 = (y + height).ceil();
        // A text scrolled out of the window or out of its page's own clipped box is not visible in
        // the picture the listener sees.
        if x0 < 0.0 || y0 < 0.0 || x1 > frame.width as f32 || y1 > frame.height as f32 {
            continue;
        }
        if x0 + 0.5 < clip_left
            || y0 + 0.5 < clip_top
            || x1 - 0.5 > clip_right
            || y1 - 0.5 > clip_bottom
        {
            continue;
        }
        let x0 = x0 as usize;
        let y0 = y0 as usize;
        let x1 = x1 as usize;
        let y1 = y1 as usize;
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        let background = dominant_colour(frame, x0, y0, x1, y1);
        let mut ink: Vec<(usize, usize)> = Vec::new();
        for row in y0..y1 {
            for column in x0..x1 {
                if is_ink(frame.at(column, row), background) {
                    ink.push((column, row));
                }
            }
        }
        // A text with no ink at all is either hidden or drawn transparent; it cannot be cut or
        // overlap another.
        if ink.is_empty() {
            continue;
        }
        let name = element.id().map(|id| return id.to_string()).unwrap_or_else(|| {
            return format!(
                "{} at {:.0},{:.0}",
                element.type_name().unwrap_or_default(),
                x,
                y
            );
        });
        // A clip cuts a glyph across several rows: the first rows of the box hold glyph ink that
        // continues downward. A neighbouring outline that merely crosses the box edge holds ink on
        // one row only, so a cut needs three rows of ink against the edge.
        let row_has_ink = |row: usize| -> bool {
            return ink.iter().any(|(_, ink_row)| return *ink_row == row);
        };
        let top_cut = y1 - y0 >= 3 && row_has_ink(y0) && row_has_ink(y0 + 1) && row_has_ink(y0 + 2);
        let bottom_cut = y1 - y0 >= 3
            && row_has_ink(y1 - 1)
            && row_has_ink(y1 - 2)
            && row_has_ink(y1 - 3);
        if top_cut {
            failures.push(format!(
                "{context}: {name} is cut at its top: ink at the first rows of its box {y0}..{y1}"
            ));
        }
        if bottom_cut {
            failures.push(format!(
                "{context}: {name} is cut at its bottom: ink at the last rows of its box {y0}..{y1}"
            ));
        }
        drawn.push(DrawnText {
            name,
            x,
            y,
            width,
            height,
            ink,
        });
    }
    for first in 0..drawn.len() {
        for second in first + 1..drawn.len() {
            let a = &drawn[first];
            let b = &drawn[second];
            let overlap_left = a.x.max(b.x);
            let overlap_top = a.y.max(b.y);
            let overlap_right = (a.x + a.width).min(b.x + b.width);
            let overlap_bottom = (a.y + a.height).min(b.y + b.height);
            if overlap_right - overlap_left <= 1.5 || overlap_bottom - overlap_top <= 1.5 {
                continue;
            }
            let left = overlap_left.floor() as usize;
            let top = overlap_top.floor() as usize;
            let right = overlap_right.ceil() as usize;
            let bottom = overlap_bottom.ceil() as usize;
            let a_ink_inside_b = a
                .ink
                .iter()
                .any(|(column, row)| return *column >= left && *column < right && *row >= top && *row < bottom);
            let b_ink_inside_a = b
                .ink
                .iter()
                .any(|(column, row)| return *column >= left && *column < right && *row >= top && *row < bottom);
            if a_ink_inside_b || b_ink_inside_a {
                failures.push(format!(
                    "{context}: {} and {} overlap between x {left}..{right} and y {top}..{bottom}",
                    a.name, b.name
                ));
            }
        }
    }
    return failures;
}

/// What:
/// `scoped` finds the first visible element of `component_type` and returns it with the origin of
/// its own descendant boxes.
/// Why:
/// a page's texts are read as one set,
/// and a popup reports its boxes relative to the popup.
fn scoped(
    app: &AppWindow,
    component_type: &str,
) -> Option<ElementHandle> {
    return ElementHandle::find_by_element_type_name(app, component_type)
        .find(|found| {
            let size = found.size();
            return size.width > 1.0 && size.height > 1.0;
        });
}

/// What:
/// `audit_every_scale` runs `prepare` at each scale on both window shapes,
/// draws the page and
/// collects every audit failure and one picture per case.
/// Why:
/// the brief asks for every page at 100,
/// 130 and 200 percent,
/// wide and narrow.
fn audit_every_scale(
    page: &str,
    windows: &[(usize, usize)],
    prepare: fn(&Rendered, &AppWindow, f32) -> Vec<(ElementHandle, (f32, f32), String)>,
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
                for (root, origin, scope_name) in scopes {
                    let scope_failures = audit_texts(&root, &frame, origin, &case);
                    for failure in scope_failures {
                        failures.push(format!("{scope_name}: {failure}"));
                    }
                }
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
/// `deck_scopes` lists the visible playback control decks of the window.
/// Why:
/// a compact window draws the deck in a card that travels,
/// and a tall one draws it in its place.
fn deck_scopes(app: &AppWindow) -> Vec<(ElementHandle, (f32, f32), String)> {
    let roots = ElementHandle::find_by_element_type_name(app, "TransportDeck");
    let mut scopes: Vec<(ElementHandle, (f32, f32), String)> = Vec::new();
    for root in roots {
        let position = root.absolute_position();
        scopes.push((
            root,
            (0.0, 0.0),
            format!("playback controls at {:.0},{:.0}", position.x, position.y),
        ));
    }
    return scopes;
}

/// What:
/// `bar_scopes` lists the visible header bars and header action buttons of the window.
/// Why:
/// the folded cover has its top row and the unfolded layout has its two pane headers,
/// both with
/// the search and settings buttons.
fn bar_scopes(app: &AppWindow) -> Vec<(ElementHandle, (f32, f32), String)> {
    let mut scopes: Vec<(ElementHandle, (f32, f32), String)> = Vec::new();
    for component_type in [
        "CoverTopRow",
        "UnfoldedFoldersHeader",
        "UnfoldedTrackHeader",
        "HeaderActions",
    ] {
        for root in ElementHandle::find_by_element_type_name(app, component_type) {
            scopes.push((
                root,
                (0.0, 0.0),
                format!("header {component_type}"),
            ));
        }
    }
    return scopes;
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_playback_controls() {
    let failures = audit_every_scale(
        "playback_controls",
        &[(NARROW_PX, TALL_PX), (WIDE_PX, 700)],
        |_rendered, app, _scale| {
            load_japanese_library(app);
            settle();
            deck_scopes(app)
        },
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
            bar_scopes(app)
        },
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
            let origin = (app.get_menu_card_x(), app.get_menu_card_y());
            let menu = scoped(app, "TrackMenu").expect("the menu card is drawn");
            vec![(menu, origin, "song menu".to_owned())]
        },
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_messages() {
    let failures = audit_every_scale(
        "messages",
        &[(NARROW_PX, TALL_PX), (WIDE_PX, 700)],
        |_rendered, app, _scale| {
            load_japanese_library(app);
            settle();
            let long_name = format!("{JAPANESE_FOLDER} - {JAPANESE_TRACK} (ライブ版 完全収録).flac");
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
            _rendered.wait(300);
            let overlay = scoped(app, "FeedbackOverlay").expect("the feedback overlay is drawn");
            vec![(overlay, (0.0, 0.0), "messages".to_owned())]
        },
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
            settle();
            app.set_first_run_title("音楽フォルダーが見つかりません".into());
            app.set_first_run_body(
                "このフォルダーを開いて、その中の曲を一覧にしてください。サブフォルダーも含めて探します。"
                    .into(),
            );
            app.set_first_run_primary_label("フォルダーを開く".into());
            settle();
            let mut scopes: Vec<(ElementHandle, (f32, f32), String)> = Vec::new();
            for component_type in ["FirstRunPane", "FirstRunInControls"] {
                for root in ElementHandle::find_by_element_type_name(app, component_type) {
                    scopes.push((
                        root,
                        (0.0, 0.0),
                        format!("page without music {component_type}"),
                    ));
                }
            }
            scopes
        },
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_text_is_cut_or_overlaps_in_the_tips_and_badges() {
    let mut failures: Vec<String> = Vec::new();
    for scale in SCALES {
        let case_failures = std::thread::spawn(move || {
            let mut failures: Vec<String> = Vec::new();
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
            save_picture(
                &frame,
                &format!("tips_and_badges_{:.0}", scale * 100.0),
            );
            for component_type in ["Tip", "KeyBadge"] {
                let root = ElementHandle::find_by_element_type_name(&tip_window, component_type)
                    .next()
                    .expect("the tip and the badge are drawn");
                let scope_failures = audit_texts(&root, &frame, (0.0, 0.0), &case);
                for failure in scope_failures {
                    failures.push(format!("{component_type}: {failure}"));
                }
            }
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
                rendered.app.set_deck_title(SHORT_TRACK.into());
                rendered.app.set_deck_folder(SHORT_FOLDER.into());
                rendered.app.set_shuffle_folder_label(SHORT_FOLDER.into());
                rendered.app.set_folded_title(SHORT_FOLDER.into());
                rendered.app.set_folder_title(SHORT_FOLDER.into());
                rendered.app.set_library_name(SHORT_FOLDER.into());
                settle();
                rendered.wait(100);
                let frame = rendered.frame();
                let case = format!("short names at {:.0}% in {width}x{height}", scale * 100.0);
                let mut scopes = deck_scopes(&rendered.app);
                scopes.extend(bar_scopes(&rendered.app));
                let mut failures: Vec<String> = Vec::new();
                for (root, origin, scope_name) in scopes {
                    let scope_failures = audit_texts(&root, &frame, origin, &case);
                    for failure in scope_failures {
                        failures.push(format!("{scope_name}: {failure}"));
                    }
                }
                failures
            })
            .join()
            .expect("the short names draw");
            failures.extend(case_failures);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
