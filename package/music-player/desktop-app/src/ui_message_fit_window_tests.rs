//! Window tests that every message of the feedback overlay can be read whole,
//! and that a message of one or two lines keeps its size.
//!
//! What:
//! each case draws the composed window on the software renderer,
//! which lays text out with real fonts,
//! shows one message through `ui_overlays`,
//! and compares the box of the drawn text with the height the same words take at the same width.
//! Why:
//! the card once gave its text a fixed height of two lines,
//! so a longer message lost its first and last lines.
//! Each case runs on its own thread,
//! because a thread takes one software platform.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use std::path::{
    Path,
    PathBuf,
};

use i_slint_backend_testing::{
    ElementHandle,
    ElementQuery,
};
use music_player::folder_chooser::{
    ChooserFailure,
    failure_message,
};
use music_player::text_size::{
    MAX_TEXT_SIZE_PX,
    TextElement,
    TextSizes,
};

use crate::AppWindow;
use crate::ui_render_support::{
    Rendered,
    box_of,
};

// The height a message's words take when they are wrapped at a width, asked of a text with nothing holding its height.
slint::slint! {
    #[edition = "1.20"]
    import "../../../font/roboto-flex/android-res/font/roboto_flex.ttf";
    import { Theme } from "../ui/theme.slint";

    export component MessageHeightProbe inherits Window {
        in property <string> message;
        in property <length> text-width;
        in property <length> font-size;
        default-font-family: "Roboto Flex";
        out property <length> needed: probe.preferred-height;
        probe := Text {
            font-variations: Theme.variations(self.font-size, 0);
            width: root.text-width;
            text: root.message;
            font-size: root.font-size;
            wrap: word-wrap;
        }
    }
}

/// The wide window,
/// the narrow window and the smallest window.
const WINDOWS: [(usize, usize); 3] = [(900, 600), (480, 600), (360, 360)];

/// How long a message is given to finish its fade in before a box is read.
const FADE_IN_MS: u64 = 300;

/// How far two lengths may differ and still count as the same,
/// for text laid out in fractions of a pixel.
const TOLERANCE_PX: f32 = 0.5;

/// The height of the box of a message of one or two lines,
/// in font sizes,
/// which is the look these messages keep.
const TWO_LINE_BOX_IN_FONT_SIZES: f32 = 2.5;

/// The room the card keeps to the right of its dismiss control,
/// its right padding.
const DISMISS_INSET_PX: f32 = 8.0;

/// A file name far longer than any line of a message.
const LONG_NAME: &str = "Camellia - Quaoar (Extended Edition, remastered from the original tapes) feat. a very long list of guest performers.flac";

/// A file name with no place to break a line.
const UNBROKEN_NAME: &str = "Camellia_Quaoar_Extended_Edition_remastered_from_the_original_tapes_feat_a_very_long_list_of_guest_performers.flac";

/// What a case shows.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Error,
    Notice,
    Undo,
}

/// What one drawn message measured,
/// each box as `(x, y, width, height)`.
#[derive(Debug)]
struct Drawn {
    card: (f32, f32, f32, f32),
    text: (f32, f32, f32, f32),
    dismiss: (f32, f32, f32, f32),
    /// The top of the playback buttons and the columns they take.
    play: (f32, f32, f32, f32),
    /// The height the words take at the drawn width.
    needed: f32,
    font_size: f32,
    /// The height of a control's target,
    /// which a card of one or two lines takes.
    touch_target: f32,
}

fn only_element(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    return ElementHandle::find_by_element_id(app, id)
        .next()
        .unwrap_or_else(|| panic!("{id} is drawn"));
}

fn draw(
    size: (usize, usize),
    largest_text: bool,
    kind: Kind,
    message: String,
) -> Drawn {
    return std::thread::spawn(move || {
        let rendered = Rendered::new(size.0, size.1);
        let app = &rendered.app;
        if largest_text {
            let mut sizes = TextSizes::default();
            for element in TextElement::ALL {
                sizes = sizes.with(element, MAX_TEXT_SIZE_PX);
            }
            crate::ui_text_size::apply_sizes(app, sizes);
        }
        match kind {
            Kind::Error => crate::ui_overlays::show_error(app, &message),
            Kind::Notice => crate::ui_overlays::show_notice(app, &message),
            Kind::Undo => {
                crate::ui_overlays::show_undo(
                    app,
                    &message,
                    PathBuf::from("/nonexistent-library/a"),
                );
            }
        }
        rendered.wait(FADE_IN_MS);
        let card = box_of(&only_element(app, "FeedbackOverlay::card"));
        let dismiss = box_of(&only_element(app, "FeedbackOverlay::dismiss-target"));
        let text = box_of(&only_element(app, "FeedbackOverlay::message-text"));
        // In a short window the round button stands for the deck (D162), so the message keeps clear of that instead.
        let play = ElementHandle::find_by_accessible_label(app, "Play")
            .next()
            .or_else(|| {
                return ElementQuery::from_root(app)
                    .match_descendants()
                    .match_predicate(|element| {
                        return element
                            .accessible_label()
                            .is_some_and(|label| return label.starts_with("Playback controls."));
                    })
                    .find_first();
            })
            .map(|button| return box_of(&button))
            .expect("the Play button or the round button is drawn");
        let theme = slint::ComponentHandle::global::<crate::Theme>(app);
        let font_size = theme.get_body_medium();
        let touch_target = theme.get_touch_target();
        // Built last: it takes the thread's window from the app.
        let probe = MessageHeightProbe::new().expect("the probe builds");
        probe.set_message(message.as_str().into());
        probe.set_text_width(text.2);
        probe.set_font_size(font_size);
        let needed = probe.get_needed();
        return Drawn {
            card,
            dismiss,
            text,
            play,
            needed,
            font_size,
            touch_target,
        };
    })
    .join()
    .expect("the message draws");
}

/// The longest messages the window has,
/// each built by the code that shows it.
fn longest_messages() -> Vec<(&'static str, Kind, String)> {
    let chooser = failure_message(&ChooserFailure {
        cause: "zenity exited with status 1".to_owned(),
        standard_error: "(zenity:12345): Gtk-WARNING **: 12:00:00.000: cannot open display: wayland-0; the portal service org.freedesktop.portal.FileChooser did not answer".to_owned(),
    });
    return vec![
        (
            "no sound output",
            Kind::Notice,
            crate::ui_notices::audio_unavailable_message().to_owned(),
        ),
        (
            "no folder chooser",
            Kind::Error,
            music_player::dialog_backend::NO_DIALOG_MESSAGE.to_owned(),
        ),
        ("folder chooser failure", Kind::Error, chooser),
        (
            "moved to trash",
            Kind::Undo,
            crate::ui_menu_model::moved_to_trash_text(LONG_NAME),
        ),
        (
            "moved to trash, unbroken name",
            Kind::Undo,
            crate::ui_menu_model::moved_to_trash_text(UNBROKEN_NAME),
        ),
        (
            "copied",
            Kind::Notice,
            crate::ui_menu_model::copied_text(LONG_NAME),
        ),
        (
            "shown in the file manager",
            Kind::Notice,
            crate::ui_menu_model::shown_in_file_manager_text(LONG_NAME),
        ),
        (
            "opened the folder in the file manager",
            Kind::Notice,
            crate::ui_menu_model::opened_folder_in_file_manager_text(LONG_NAME),
        ),
        (
            "cannot be played",
            Kind::Notice,
            crate::ui_notices::chosen_file_unplayable_message(Path::new(LONG_NAME)),
        ),
        (
            "trash refused",
            Kind::Error,
            crate::ui_files::FileActionError::Trash(format!("{LONG_NAME} is busy")).to_string(),
        ),
    ];
}

#[test]
fn a_long_message_is_drawn_whole_and_clear_of_the_playback_buttons() {
    let mut failures: Vec<String> = Vec::new();
    for size in WINDOWS {
        for largest_text in [false, true] {
            for (name, kind, message) in longest_messages() {
                let characters = message.chars().count();
                let drawn = draw(size, largest_text, kind, message);
                let case = format!(
                    "{name} ({characters} characters) in {}x{}, largest text {largest_text}",
                    size.0, size.1
                );
                let (card, text, play) = (drawn.card, drawn.text, drawn.play);
                if text.3 + TOLERANCE_PX < drawn.needed {
                    failures.push(format!(
                        "{case}: the text box is {} px high and its words take {} px",
                        text.3, drawn.needed
                    ));
                }
                if text.1 + TOLERANCE_PX < card.1
                    || text.1 + text.3 > card.1 + card.3 + TOLERANCE_PX
                {
                    failures.push(format!(
                        "{case}: the text {text:?} leaves the card {card:?}"
                    ));
                }
                // The dismiss control keeps the card's right padding, so no text pushed it aside.
                let dismiss_end = drawn.dismiss.0 + drawn.dismiss.2;
                if dismiss_end + DISMISS_INSET_PX > card.0 + card.2 + TOLERANCE_PX {
                    failures.push(format!(
                        "{case}: the dismiss control ends at {dismiss_end} px in a card that ends at {} px",
                        card.0 + card.2
                    ));
                }
                // Beside a tall text the controls stand at the middle of the card, as the warning glyph does.
                let dismiss_middle = drawn.dismiss.1 + drawn.dismiss.3 / 2.0;
                if (dismiss_middle - (card.1 + card.3 / 2.0)).abs() > TOLERANCE_PX {
                    failures.push(format!(
                        "{case}: the dismiss control is centred at {dismiss_middle} px in the card {card:?}"
                    ));
                }
                if card.1 < 0.0 {
                    failures.push(format!(
                        "{case}: the card starts at {} px, above the window",
                        card.1
                    ));
                }
                // The buttons are beside the card on the wide layout, and under it on the folded one.
                if card.0 < play.0 + play.2 && play.0 < card.0 + card.2 && card.1 + card.3 > play.1
                {
                    failures.push(format!(
                        "{case}: the card ends at {} px and the playback buttons start at {} px",
                        card.1 + card.3,
                        play.1
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_message_of_one_or_two_lines_keeps_its_size() {
    for size in WINDOWS {
        for message in [
            "Copied 04 Quo Vadis.wav to the clipboard",
            "That folder can't be kept open. Choose it again.",
        ] {
            let drawn = draw(size, false, Kind::Notice, message.to_owned());
            assert!(
                drawn.needed <= drawn.font_size * TWO_LINE_BOX_IN_FONT_SIZES + TOLERANCE_PX,
                "{message:?} takes at most two lines at {}x{}, it takes {} px",
                size.0,
                size.1,
                drawn.needed
            );
            assert_eq!(
                (drawn.text.3, drawn.card.3),
                (
                    drawn.font_size * TWO_LINE_BOX_IN_FONT_SIZES,
                    drawn.touch_target
                ),
                "{message:?} at {}x{}",
                size.0,
                size.1
            );
        }
    }
}
