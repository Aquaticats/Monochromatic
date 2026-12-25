//! Window tests of the player without tracks and of the line "No sound output" (D150).

use i_slint_backend_testing::ElementHandle;
use music_player::command::Update;
use slint::ComponentHandle;

use crate::TextSize;
use crate::ui_test_support::{
    fresh_window_at,
    load_library,
    settle,
};
use crate::ui_render_support::Rendered;

/// The name one announced message has:
/// the headline,
/// then the sentence.
const NOTHING_CHOSEN: &str = "No folder is open\nOpen a folder to start. The player lists the audio files in it and in its subfolders.";

/// A window with no folder open.
fn without_folder(width: f32, height: f32) -> crate::AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    crate::ui_screen::apply_update(&app, &Update::SourceRoot(None));
    settle();
    return app;
}

/// How many elements assistive technology finds under `label`.
fn named(app: &crate::AppWindow, label: &str) -> usize {
    return ElementHandle::find_by_accessible_label(app, label).count();
}

/// Where the words start in the list's place:
/// left edge and top edge of the padded column.
fn words_at(app: &crate::AppWindow) -> (f32, f32) {
    let words = ElementHandle::find_by_element_id(app, "FirstRunPane::words")
        .next()
        .expect("the words stand in the list's place");
    let position = words.absolute_position();
    return (position.x, position.y);
}

#[test]
fn the_message_starts_on_the_first_track_titles_left_edge_and_middle_at_every_title_size() {
    for size in [14.0_f32, 32.0] {
        let app = without_folder(900.0, 600.0);
        app.global::<TextSize>().set_track_title(size);
        settle();
        let (x, y) = words_at(&app);
        assert_eq!(x, 450.0, "the column starts at the track pane, its text 16 px inside");
        assert_eq!(y, 56.0, "the column starts under the header");
        let headline = ElementHandle::find_by_element_type_name(&app, "EvenHeadline")
            .find(|one| return one.absolute_position().x > 450.0)
            .expect("the headline");
        assert_eq!(headline.absolute_position().x, 466.0);
        let line = headline.size().height;
        let middle = headline.absolute_position().y + line / 2.0;
        let title_middle = 56.0 + 12.0 + (size * 1.3).max(24.0) / 2.0;
        assert!(
            (middle - title_middle).abs() <= 1.0,
            "headline middle {middle}, first track title middle {title_middle} at {size} px"
        );
    }
}

#[test]
fn the_message_stands_above_the_controls_or_in_their_title_lines_never_both() {
    for (width, height, in_controls) in [
        (900.0, 600.0, false),
        (900.0, 360.0, false),
        (480.0, 600.0, false),
        // Short (D162): the deck is the round button, so the words stay in the pane.
        (360.0, 360.0, false),
    ] {
        let app = without_folder(width, height);
        assert_eq!(
            app.get_first_run_in_controls(),
            in_controls,
            "{width} x {height}"
        );
        assert_eq!(named(&app, NOTHING_CHOSEN), 1, "{width} x {height}: said once");
        assert_eq!(
            named(&app, "Open a folder"),
            usize::from(!in_controls),
            "{width} x {height}: the button only above the controls"
        );
        assert_eq!(named(&app, "Settings"), 1, "{width} x {height}: only the header's");
    }
}

#[test]
fn the_narrow_window_moves_the_words_into_the_controls_once_and_out_when_the_button_takes_over() {
    let app = without_folder(360.0, 900.0);
    // The largest text, at which the words need more room than the two rows that make a window short (D162).
    let mut sizes = music_player::text_size::TextSizes::default();
    for element in music_player::text_size::TextElement::ALL {
        sizes = sizes.with(element, music_player::text_size::MAX_TEXT_SIZE_PX);
    }
    crate::ui_text_size::apply_sizes(&app, sizes);
    settle();
    let mut places = Vec::new();
    for height in (360..=900).rev() {
        app.window()
            .set_size(slint::LogicalSize::new(360.0, height as f32));
        settle();
        let in_controls = app.get_first_run_in_controls();
        assert!(!(in_controls && app.get_deck_short()), "{height}: no controls to stand in");
        places.push((in_controls, app.get_deck_short()));
        if (height % 40) == 0 {
            let size = |id: &str| {
                return ElementHandle::find_by_element_id(&app, id).next().map(|element| return (element.size().height, element.absolute_position().y));
            };
            println!("probe {height} {:?} {:?} {:?}", size("FirstRunPane::words"), size("AppWindow::deck"), size("AppWindow::cover-top"));
        }
    }
    places.dedup();
    assert_eq!(
        places,
        [(false, false), (true, false), (false, true)],
        "above the controls, then in their title lines, then above the button"
    );
}

#[test]
fn the_drawn_headline_is_not_read_a_second_time() {
    let app = without_folder(900.0, 600.0);
    assert_eq!(named(&app, "No folder is open"), 0, "only the whole message has a name");
}

#[test]
fn the_tracks_take_the_messages_place() {
    let app = without_folder(360.0, 360.0);
    load_library(&app);
    assert!(!app.get_first_run_in_controls());
    assert_eq!(named(&app, NOTHING_CHOSEN), 0);
}

#[test]
fn no_sound_output_is_said_under_the_title_and_on_the_transport_buttons_and_moves_nothing() {
    let (app, _host) = fresh_window_at(900.0, 600.0);
    load_library(&app);
    let places = |window: &crate::AppWindow| {
        let mut at = Vec::new();
        for label in ["Track position", "Previous track", "Play", "Next track"] {
            let found = ElementHandle::find_by_accessible_label(window, label)
                .next()
                .expect(label);
            at.push((
                found.absolute_position().y,
                found.accessible_description().map(|text| return text.to_string()),
            ));
        }
        return at;
    };
    let before = places(&app);
    assert_eq!(named(&app, "No sound output"), 0);
    crate::ui_screen::apply_update(
        &app,
        &Update::AudioUnavailable {
            reason: "no sound server".to_string(),
        },
    );
    settle();
    let after = places(&app);
    assert_eq!(named(&app, "No sound output"), 1, "the words under the title");
    for (was, is) in before.iter().zip(&after) {
        assert_eq!(was.0, is.0, "nothing moves");
    }
    for button in &after[1..] {
        assert_eq!(button.1.as_deref(), Some("No sound output"));
    }
    app.set_sound_output_missing(false);
    settle();
    assert_eq!(named(&app, "No sound output"), 0, "it goes when the output is back");
}

#[test]
fn a_two_line_headline_is_broken_evenly_with_the_drawn_font() {
    let rendered = Rendered::new(900, 600);
    crate::ui_deck_labels::wire_deck_labels(rendered.app.global::<crate::DeckLabels>());
    let labels = rendered.app.global::<crate::DeckLabels>();
    let broken = labels.invoke_even_headline(
        "The folder “Music” is not there right now.".into(),
        300.0,
        22.0,
        400,
        "Inter Variable".into(),
    );
    assert_eq!(broken.as_str(), "The folder “Music”\nis not there right now.");
    let whole = labels.invoke_even_headline(
        "No folder is open".into(),
        418.0,
        22.0,
        400,
        "Inter Variable".into(),
    );
    assert_eq!(whole.as_str(), "No folder is open");
}
