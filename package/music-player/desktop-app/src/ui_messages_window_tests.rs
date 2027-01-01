//! Window tests of the two messages the player shows:
//! the feedback card of the player page,
//! and the folder write line of Settings.
//! They grow with their text,
//! keep every button at least 48 by 48,
//! keep text clear of the card edge and controls below text that would be squeezed,
//! keep text and controls clear of a fold,
//! and keep the keyboard order and the screen reader's words at every width and text size.

use std::path::PathBuf;

use crate::AppWindow;
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};
use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use music_player::fold::FoldAnswer;

/// The three widths at which the messages are measured.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// The three system text sizes at which message room,
/// wrapping,
/// folds,
/// buttons and speech are checked.
const SCALES: [f32; 3] = [1.0, 1.5, 2.0];
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// An invented folder name long enough to wrap at every width and text size.
const LONG_FOLDER: &str = "音楽フォルダーのとても長い名前 — Ωμέγα — Кириллица — العربية — very long folder name with many more words to wrap over three lines in the widest pane at the ordinary text size — 日本語の長い名前 — русское длинное имя — اسم مجلد طويل — a name that reaches past every line and keeps going";

/// A made-up lying fold across the whole window width at `centre_y`,
/// `height` logical pixels tall.
fn lying_fold(
    centre_y: f32,
    height: f32,
    width: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: 0.0,
            top: centre_y - height / 2.0,
            right: width,
            bottom: centre_y + height / 2.0,
        },
        orientation: music_player::fold::FoldOrientation::Lying,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
}

/// A made-up upright fold of `width` logical pixels centred at `centre_x`,
/// running the whole window height.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: centre_x - width / 2.0,
            top: 0.0,
            right: centre_x + width / 2.0,
            bottom: height,
        },
        orientation: music_player::fold::FoldOrientation::Upright,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
}

/// Applies a made-up fold and lets the window settle.
fn apply_fold(
    app: &AppWindow,
    answer: &FoldAnswer,
) {
    crate::ui_fold::apply_answer(app, answer);
    settle();
    advance(200);
}

/// Gives an element's box as `(x, y, width, height)` in window pixels.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Gives the one element with the qualified id `id`.
fn only(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id).collect();
    assert_eq!(found.len(), 1, "exactly one {id}, found {}", found.len());
    return found.remove(0);
}

/// Says that no box crosses the horizontal band `band` at `case`.
fn assert_clear_of_band(
    boxes: &[(f32, f32, f32, f32)],
    band: (f32, f32),
    case: &str,
) {
    for (x, y, width, height) in boxes {
        let top = *y;
        let bottom = *y + *height;
        let touches = bottom > band.0 + 0.5 && top < band.1 - 0.5;
        assert!(
            !touches,
            "{case}: a box at x {x}, y {top}..{bottom} (width {width}) sits on the lying fold band {band:?}"
        );
    }
}

/// Opens the player with the library loaded and one long Undo message shown.
fn player_with_undo_message(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    load_library(&app);
    settle();
    crate::ui_overlays::show_undo(
        &app,
        &format!("Moved {LONG_FOLDER} to trash"),
        PathBuf::from("/nonexistent-library").join(LONG_FOLDER),
    );
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// A lying fold moves the feedback message's text and controls below its band at every width and text size.
#[test]
fn a_lying_fold_moves_a_feedback_message_off_its_band_at_every_width_and_text_size() {
    const HEIGHT: f32 = 900.0;
    for width in WIDTHS {
        for scale in SCALES {
            let app = player_with_undo_message(width, HEIGHT, scale);
            let before = box_of(&only(&app, "FeedbackOverlay::message-text"));
            let centre = before.1 + before.3 / 2.0;
            let fold = lying_fold(centre, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, HEIGHT)
                .expect("the lying fold crosses the window");
            apply_fold(&app, &fold);
            let text = box_of(&only(&app, "FeedbackOverlay::message-text"));
            let action = box_of(&only(&app, "FeedbackOverlay::action-target"));
            let dismiss = box_of(&only(&app, "FeedbackOverlay::dismiss-target"));
            assert_clear_of_band(
                &[text, action, dismiss],
                band,
                &format!("at {width} px and {scale} scale"),
            );
            assert!(
                text.1 >= band.1 - 0.5,
                "at {width} px and {scale} scale the crossed message text starts at {} above the band bottom {}",
                text.1,
                band.1
            );
            assert!(
                text.1 > before.1 + 0.5,
                "at {width} px and {scale} scale the crossed message moved down from {} to {}",
                before.1,
                text.1
            );
        }
    }
}

/// An upright fold keeps the wide feedback message's text and controls clear of its band.
#[test]
fn an_upright_fold_keeps_the_feedback_message_clear_of_its_band() {
    const HEIGHT: f32 = 1000.0;
    for width in [850.0_f32, 1100.0_f32] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, HEIGHT);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            load_library(&app);
            settle();
            crate::ui_overlays::show_undo(
                &app,
                &format!("Moved {LONG_FOLDER} to trash"),
                PathBuf::from("/nonexistent-library").join(LONG_FOLDER),
            );
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            for id in [
                "FeedbackOverlay::card",
                "FeedbackOverlay::message-text",
                "FeedbackOverlay::action-target",
                "FeedbackOverlay::dismiss-target",
            ] {
                let (x, y, box_width, box_height) = box_of(&only(&app, id));
                assert!(
                    x >= split_x + clearance - 0.5,
                    "at {width} px and {scale} scale {id} at x {x}, y {y}..{} (width {box_width}, height {box_height}) starts left of the fold clearance {}",
                    y + box_height,
                    split_x + clearance
                );
            }
        }
    }
}

/// The feedback card grows with its text at every width and text size,
/// and every button stays 48 by 48.
#[test]
fn the_feedback_card_grows_with_its_text_and_every_button_stays_48_by_48() {
    for width in WIDTHS {
        for scale in SCALES {
            let mut heights: Vec<f32> = Vec::new();
            for message in [
                "Moved One to trash".to_owned(),
                format!("Moved {LONG_FOLDER} to trash"),
            ] {
                let (app, _host) = fresh_window_at(width, 900.0);
                load_library(&app);
                settle();
                crate::ui_overlays::show_undo(
                    &app,
                    &message,
                    PathBuf::from("/nonexistent-library/One.flac"),
                );
                crate::ui_text_scale::set_text_scale(&app, scale);
                settle();
                advance(200);
                heights.push(box_of(&only(&app, "FeedbackOverlay::card")).3);
                for id in [
                    "FeedbackOverlay::action-target",
                    "FeedbackOverlay::action-touch",
                    "FeedbackOverlay::dismiss-target",
                    "FeedbackOverlay::dismiss-touch",
                ] {
                    let element = only(&app, id);
                    let size = element.size();
                    assert!(
                        size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                        "at {width} px and {scale} scale {id} is {} by {} px",
                        size.width,
                        size.height
                    );
                }
            }
            assert!(
                heights[1] > heights[0] + 1.0,
                "at {width} px and {scale} scale the card is {} px for the short message and {} px for the long one",
                heights[0],
                heights[1]
            );
        }
    }
}

/// The keyboard reaches the feedback card's controls in the same order at every width and text size.
#[test]
fn the_keyboard_reaches_the_feedback_controls_in_the_same_order() {
    for width in WIDTHS {
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, 900.0);
            load_library(&app);
            settle();
            crate::ui_overlays::show_undo(
                &app,
                "Moved One Song.flac to trash",
                PathBuf::from("/nonexistent-library/Album/One Song.flac"),
            );
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let mut reached: Vec<String> = Vec::new();
            let mut left_message = false;
            for _ in 0..120 {
                tap(&app, "Tab");
                let label = focus_label(&app);
                if label.starts_with("feedback-") {
                    if left_message {
                        break;
                    }
                    reached.push(label);
                } else if !reached.is_empty() {
                    left_message = true;
                }
                if reached == ["feedback-action", "feedback-dismiss"] && left_message {
                    break;
                }
            }
            assert_eq!(
                reached,
                ["feedback-action", "feedback-dismiss"],
                "at {width} px and {scale} scale"
            );
        }
    }
}

/// A screen reader hears the same feedback message at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_feedback_message() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = player_with_undo_message(width, 900.0, scale);
            let card = only(&app, "FeedbackOverlay::card");
            let mut labels: Vec<String> = card
                .query_descendants()
                .find_all()
                .into_iter()
                .filter(|element| return element.accessible_label().is_some())
                .filter_map(|element| return element.accessible_label())
                .map(|label| return label.to_string())
                .collect();
            labels.sort();
            labels.dedup();
            let mut expected: Vec<String> = vec![
                "Dismiss".to_owned(),
                format!("Moved {LONG_FOLDER} to trash"),
                "Undo".to_owned(),
            ];
            expected.sort();
            assert_eq!(labels, expected, "at {width} px and {scale} scale");
            let action = only(&app, "FeedbackOverlay::action-stop");
            assert_eq!(action.accessible_label().as_deref(), Some("Undo"));
            let dismiss = only(&app, "FeedbackOverlay::dismiss-stop");
            assert_eq!(dismiss.accessible_label().as_deref(), Some("Dismiss"));
        }
    }
}

/// Gives the body text size at `scale`,
/// through the same table the window uses.
fn body_text_at(scale: f32) -> f32 {
    let table = music_player::text_scale::table_for_factor(scale);
    return music_player::text_scale::scaled_px(14.0, &table);
}

/// Gives the height of one body line at `scale`,
/// through the same table the window uses.
fn body_line_at(scale: f32) -> f32 {
    return body_text_at(scale) * 10.0 / 7.0;
}

/// The text of a message keeps at least the floor of body-line room above and below its lines at 100,
/// 150 and 200 percent,
/// for messages of one to five lines.
#[test]
fn a_message_keeps_room_above_and_below_its_lines_from_one_to_five() {
    for width in WIDTHS {
        for scale in SCALES {
            for lines in 1..=5 {
                // A made-up boundary input with one line per word group, so the line count is exact at every width.
                let message: String = (1..=lines)
                    .map(|line| return format!("Message line {line}"))
                    .collect::<Vec<String>>()
                    .join("\n");
                let (app, _host) = fresh_window_at(width, 900.0);
                load_library(&app);
                settle();
                crate::ui_overlays::show_error(&app, &message);
                crate::ui_text_scale::set_text_scale(&app, scale);
                settle();
                advance(200);
                let card = box_of(&only(&app, "FeedbackOverlay::card"));
                let text = box_of(&only(&app, "FeedbackOverlay::message-text"));
                let room_above = text.1 - card.1;
                let room_below = card.1 + card.3 - (text.1 + text.3);
                let least = body_line_at(scale) / 4.0;
                assert!(
                    room_above + 0.5 >= least,
                    "at {width} px, {scale} scale and {lines} lines the message text starts {room_above} px below the card top, under the least {least} px"
                );
                assert!(
                    room_below + 0.5 >= least,
                    "at {width} px, {scale} scale and {lines} lines the message text ends {room_below} px above the card bottom, under the least {least} px"
                );
            }
        }
    }
}

/// The folder write line keeps at least ten body text sizes of width beside its button,
/// and at 850 px and 200 percent the Learn more button stands under the text.
#[test]
fn the_folder_line_keeps_its_text_wide_before_the_button_moves_below_it() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = folder_line_app(width, 900.0, scale, None, FOLDER_LINE);
            let text = box_of(&only(&app, "FolderWriteNoticeSettingsLine::line-text"));
            let learn = box_of(&only(
                &app,
                "FolderWriteNoticeSettingsLine::line-learn-touch",
            ));
            let beside = learn.0 >= text.0 + text.2 - 0.5;
            let below = learn.1 >= text.1 + text.3 - 0.5;
            let least = 10.0 * body_text_at(scale);
            assert!(
                beside || below,
                "at {width} px and {scale} scale the Learn more button at x {}..{} and text at x {}..{} are neither beside nor below",
                learn.0,
                learn.0 + learn.2,
                text.0,
                text.0 + text.2
            );
            if beside {
                assert!(
                    text.2 + 0.5 >= least,
                    "at {width} px and {scale} scale the folder line text is {} px wide beside the button, under the least {least} px",
                    text.2
                );
            }
            if below {
                assert!(
                    text.2 + 0.5 >= least,
                    "at {width} px and {scale} scale the folder line text is {} px wide under the button, under the least {least} px",
                    text.2
                );
            }
            if (scale - 1.0).abs() < 0.01 {
                assert!(
                    beside,
                    "at {width} px and 100 percent the Learn more button stays beside the folder line text"
                );
            }
            if width == 850.0 && (scale - 2.0).abs() < 0.01 {
                assert!(
                    below,
                    "at 850 px and 200 percent the Learn more button stands under the folder line text"
                );
            }
            if below {
                let text_end = text.0 + text.2;
                let learn_end = learn.0 + learn.2;
                assert!(
                    (text_end - learn_end).abs() <= 1.0,
                    "at {width} px and {scale} scale the Learn more button under the text ends at x {learn_end}, the line at {text_end}"
                );
            }
        }
    }
}

/// The feedback message's controls stay beside its text while the text keeps its least width,
/// and at 443 px and 200 percent the Undo and dismiss controls stand under a long folder message's text.
#[test]
fn the_feedback_controls_move_below_a_message_text_that_would_be_squeezed() {
    for width in WIDTHS {
        // How far the cross stays from the end of its card beside the text, which it keeps under the text.
        let end_gap_beside = {
            let app = player_with_undo_message(width, 900.0, 1.0);
            let card = box_of(&only(&app, "FeedbackOverlay::card"));
            let dismiss = box_of(&only(&app, "FeedbackOverlay::dismiss-target"));
            card.0 + card.2 - dismiss.0 - dismiss.2
        };
        for scale in SCALES {
            let app = player_with_undo_message(width, 900.0, scale);
            let card = box_of(&only(&app, "FeedbackOverlay::card"));
            let cross = box_of(&only(&app, "FeedbackOverlay::dismiss-target"));
            let end_gap = card.0 + card.2 - cross.0 - cross.2;
            assert!(
                (end_gap - end_gap_beside).abs() <= 1.0,
                "at {width} px and {scale} scale the cross stands {end_gap} px from the end of its card, {end_gap_beside} px at 100 percent"
            );
            let text = box_of(&only(&app, "FeedbackOverlay::message-text"));
            let action = box_of(&only(&app, "FeedbackOverlay::action-target"));
            let dismiss = box_of(&only(&app, "FeedbackOverlay::dismiss-target"));
            let least = 10.0 * body_text_at(scale);
            for (name, control) in [("Undo", action), ("Dismiss", dismiss)] {
                let beside = control.0 >= text.0 + text.2 - 0.5;
                let below = control.1 >= text.1 + text.3 - 0.5;
                assert!(
                    beside || below,
                    "at {width} px and {scale} scale the {name} control is neither beside nor below the message text"
                );
                if beside {
                    assert!(
                        text.2 + 0.5 >= least,
                        "at {width} px and {scale} scale the message text is {} px wide beside {name}, under the least {least} px",
                        text.2
                    );
                }
            }
            if (scale - 1.0).abs() < 0.01 {
                for (name, control) in [("Undo", action), ("Dismiss", dismiss)] {
                    assert!(
                        control.0 >= text.0 + text.2 - 0.5,
                        "at {width} px and 100 percent the {name} control stays beside the message text"
                    );
                }
            }
            if width == 443.0 && (scale - 2.0).abs() < 0.01 {
                for (name, control) in [("Undo", action), ("Dismiss", dismiss)] {
                    assert!(
                        control.1 >= text.1 + text.3 - 0.5,
                        "at 443 px and 200 percent the {name} control stands under the message text"
                    );
                }
            }
        }
    }
}

/// The long folder write line with an invented read-only folder notice.
fn folder_line_app(
    width: f32,
    height: f32,
    scale: f32,
    fold: Option<FoldAnswer>,
    line: &str,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    if let Some(answer) = fold {
        crate::ui_fold::apply_answer(&app, &answer);
        settle();
    }
    crate::ui_folder_write_notice::wire(&app, |_url: &str| {});
    app.set_folder_write_notice_settings_line(line.into());
    app.set_folder_write_notice_help_url("https://example.invalid/help".into());
    open_settings(&app);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// The title of the read-only folder notice,
/// the longest line Settings can show.
const FOLDER_LINE: &str = "The app can no longer add files to this folder.";

/// A lying fold moves the folder write line off its band at every width and text size.
#[test]
fn a_lying_fold_moves_the_folder_write_line_off_its_band_at_every_width_and_text_size() {
    const HEIGHT: f32 = 900.0;
    for width in WIDTHS {
        for scale in SCALES {
            let app = folder_line_app(width, HEIGHT, scale, None, FOLDER_LINE);
            let before = box_of(&only(&app, "FolderWriteNoticeSettingsLine::line-text"));
            let centre = before.1 + before.3 / 2.0;
            let fold = lying_fold(centre, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, HEIGHT)
                .expect("the lying fold crosses the window");
            apply_fold(&app, &fold);
            let text = box_of(&only(&app, "FolderWriteNoticeSettingsLine::line-text"));
            let learn = box_of(&only(
                &app,
                "FolderWriteNoticeSettingsLine::line-learn-touch",
            ));
            assert_clear_of_band(
                &[text, learn],
                band,
                &format!("at {width} px and {scale} scale"),
            );
            assert!(
                text.1 >= band.1 - 0.5,
                "at {width} px and {scale} scale the crossed folder line text starts at {} above the band bottom {}",
                text.1,
                band.1
            );
            assert_eq!(
                ElementHandle::find_by_element_type_name(&app, "FolderWriteNoticeSettingsLine")
                    .count(),
                1,
                "the folder write line stays drawn at {width} px and {scale} scale"
            );
            assert!(
                text.1 > before.1 + 0.5,
                "at {width} px and {scale} scale the crossed folder line moved down from {} to {}",
                before.1,
                text.1
            );
        }
    }
}

/// An upright fold keeps the wide folder write line's text and Learn more button clear of its band.
#[test]
fn an_upright_fold_keeps_the_wide_folder_write_line_clear_of_its_band() {
    const HEIGHT: f32 = 1000.0;
    for width in [850.0_f32, 1100.0_f32] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in SCALES {
            let app = folder_line_app(width, HEIGHT, scale, Some(fold), FOLDER_LINE);
            for id in [
                "FolderWriteNoticeSettingsLine::line-text",
                "FolderWriteNoticeSettingsLine::line-learn-touch",
            ] {
                let (x, _y, box_width, _box_height) = box_of(&only(&app, id));
                assert!(
                    x + box_width <= split_x - clearance + 0.5,
                    "at {width} px and {scale} scale {id} ends at {}, past the fold clear limit {}",
                    x + box_width,
                    split_x - clearance
                );
            }
        }
    }
}

/// The folder write line grows with its text at every width,
/// and its Learn more button stays 48 by 48.
#[test]
fn the_folder_write_line_grows_with_its_text_at_every_width() {
    for width in WIDTHS {
        let small = folder_line_app(width, 900.0, 1.0, None, FOLDER_LINE);
        let large = folder_line_app(width, 900.0, 2.0, None, FOLDER_LINE);
        let small_height = box_of(&only(&small, "FolderWriteNoticeSettingsLine::line-text")).3;
        let large_height = box_of(&only(&large, "FolderWriteNoticeSettingsLine::line-text")).3;
        assert!(
            large_height > small_height + 1.0,
            "at {width} px the folder line text is {small_height} px at 100 percent and {large_height} px at 200 percent"
        );
        for id in [
            "FolderWriteNoticeSettingsLine::line-learn-touch",
            "FolderWriteNoticeSettingsLine::line-learn-stop",
        ] {
            for element in ElementHandle::find_by_element_id(&large, id) {
                let size = element.size();
                assert!(
                    size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                    "at {width} px and 200 percent {id} is {} by {} px",
                    size.width,
                    size.height
                );
            }
        }
        let small_touch = box_of(&only(
            &small,
            "FolderWriteNoticeSettingsLine::line-learn-touch",
        ));
        let large_touch = box_of(&only(
            &large,
            "FolderWriteNoticeSettingsLine::line-learn-touch",
        ));
        assert!(
            small_touch.3 >= TARGET_SIZE && small_touch.2 >= TARGET_SIZE,
            "at {width} px and 100 percent the Learn more target is {} by {}",
            small_touch.2,
            small_touch.3
        );
        assert!(
            large_touch.3 >= TARGET_SIZE && large_touch.2 >= TARGET_SIZE,
            "at {width} px and 200 percent the Learn more target is {} by {}",
            large_touch.2,
            large_touch.3
        );
    }
}

/// The keyboard reaches the folder write line's Learn more control at every width and text size.
#[test]
fn the_keyboard_reaches_the_folder_write_line_control_in_the_same_order() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = folder_line_app(width, 900.0, scale, None, FOLDER_LINE);
            let mut reached = false;
            for _ in 0..80 {
                tap(&app, "Tab");
                if focus_label(&app) == "settings-folder-write-learn-more" {
                    reached = true;
                    break;
                }
            }
            assert!(
                reached,
                "at {width} px and {scale} scale Tab reaches Learn more"
            );
            assert_eq!(
                crate::ui_test_support::focused_accessible(&app),
                (AccessibleRole::Button, Some("Learn more".to_owned())),
                "at {width} px and {scale} scale"
            );
        }
    }
}

/// A screen reader hears the same folder write line at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_folder_write_line() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = folder_line_app(width, 900.0, scale, None, FOLDER_LINE);
            let component =
                ElementHandle::find_by_element_type_name(&app, "FolderWriteNoticeSettingsLine")
                    .next()
                    .expect("the folder write line is drawn");
            let mut labels: Vec<String> = component
                .query_descendants()
                .find_all()
                .into_iter()
                .filter_map(|element| return element.accessible_label())
                .map(|label| return label.to_string())
                .collect();
            labels.sort();
            labels.dedup();
            assert_eq!(
                labels,
                ["Learn more", FOLDER_LINE],
                "at {width} px and {scale} scale"
            );
        }
    }
}
