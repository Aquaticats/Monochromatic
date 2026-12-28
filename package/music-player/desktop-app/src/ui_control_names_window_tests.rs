//! Window tests of the names and roles the controls that take keyboard focus tell a screen reader (D197).
//!
//! What:
//! the tests open each page of the composed window,
//! walk the stops with real Tab presses and ask the item that holds keyboard focus for its own accessible role and
//! name;
//! a second check walks every focus stop and text field of each page and fails on a control left without a name.
//! Why:
//! names left on the pointer areas beside a focus stop answer an element search but are not heard while the keyboard
//! sits on the stop;
//! only the focused item's own accessibility answers that.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
    ElementQuery,
};
use music_player::keymap::ShortcutAction;

use crate::AppWindow;
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    advance,
    focus_label,
    focused_accessible,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// What:
/// `assert_every_control_named` walks every focus stop and text field under the window.
/// Why:
/// a focus stop defaults to the button role,
/// so a new control that gives no spoken name is found here;
/// stops that are lists or messages opt out with the none role and are the other tasks.
fn assert_every_control_named(app: &AppWindow) {
    let stops = ElementQuery::from_root(app)
        .match_descendants()
        .match_inherits("FocusStop")
        .find_all();
    assert!(!stops.is_empty(), "the window has at least one focus stop");
    for stop in stops {
        let Some(role) = stop.accessible_role() else {
            continue;
        };
        if role == AccessibleRole::None {
            continue;
        }
        if role == AccessibleRole::RadioGroup {
            // A radio group delegates focus to its named options, so its own empty name is not announced once more.
            let options = stop
                .query_descendants()
                .match_accessible_role(AccessibleRole::RadioButton)
                .find_all();
            assert!(
                !options.is_empty(),
                "{} is a radio group with no options",
                stop.id().unwrap_or_default()
            );
            for option in options {
                assert!(
                    !option
                        .accessible_label()
                        .unwrap_or_default()
                        .trim()
                        .is_empty(),
                    "{} is an option with no name",
                    option.id().unwrap_or_default()
                );
            }
            continue;
        }
        let name = stop.accessible_label().unwrap_or_default();
        assert!(
            !name.trim().is_empty(),
            "{} has role {role:?} and no name",
            stop.id().unwrap_or_default()
        );
    }
    let fields = ElementQuery::from_root(app)
        .match_descendants()
        .match_inherits("TextInput")
        .find_all();
    for field in fields {
        let role = field.accessible_role();
        let name = field.accessible_label().unwrap_or_default();
        if role == Some(AccessibleRole::None) {
            // Slint's wrapper rule: the element around a TextInput takes the text-input role and describes its text,
            // so the input gives up its own role. The enclosing element is checked in the loop below.
            continue;
        }
        assert_eq!(
            role,
            Some(AccessibleRole::TextInput),
            "{} is a text input",
            field.id().unwrap_or_default()
        );
        assert!(
            !name.trim().is_empty(),
            "{} is a text input with no name",
            field.id().unwrap_or_default()
        );
    }
    let text_input_roles = ElementQuery::from_root(app)
        .match_descendants()
        .match_accessible_role(AccessibleRole::TextInput)
        .find_all();
    for input in text_input_roles {
        assert!(
            !input
                .accessible_label()
                .unwrap_or_default()
                .trim()
                .is_empty(),
            "{} is a text-input-role element with no name",
            input.id().unwrap_or_default()
        );
    }
}

/// What:
/// `focused_control` reads the focus label and asks the focused item itself for its role and name.
/// Why:
/// every page walk reports the same three values beside a failed assertion.
fn focused_control(app: &AppWindow) -> (String, AccessibleRole, String) {
    let label = focus_label(app);
    let (role, spoken) = focused_accessible(app);
    let name = spoken.unwrap_or_default();
    // An element without a role is not there for a screen reader, so the keyboard on it is silent.
    assert_ne!(
        role,
        AccessibleRole::None,
        "{label} holds the keyboard and has no role"
    );
    assert!(
        !name.trim().is_empty(),
        "{label} holds the keyboard with role {role:?} and no name"
    );
    return (label, role, name);
}

/// What:
/// `assert_focused_name` checks the focused element's focus label,
/// role and name.
/// Why:
/// each page walk names the control the keyboard is on and what it should answer.
fn assert_focused_name(
    app: &AppWindow,
    expected_label: &str,
    expected_role: AccessibleRole,
    expected_name: &str,
) {
    let (label, role, name) = focused_control(app);
    assert_eq!(label, expected_label, "focus label");
    assert_eq!(role, expected_role, "{expected_label} role");
    assert_eq!(name, expected_name, "{expected_label} name");
}

/// What:
/// `tab_controls_until` presses Tab until the focus label matches `wanted`.
/// Why:
/// a page opened from another page may leave the keyboard anywhere in its order;
/// walking to the named control checks every stop it passes.
fn tab_controls_until(
    app: &AppWindow,
    wanted: &str,
) {
    for _ in 0..64 {
        tap(app, "Tab");
        let (_label, _role, _name) = focused_control(app);
        if focus_label(app) == wanted {
            return;
        }
    }
    panic!("Tab never reached {wanted}, last {}", focus_label(app));
}

/// What:
/// `the_player_controls_are_named_when_the_keyboard_reaches_them` walks both player forms and checks every control
/// the keyboard stops on and its dynamic names.
/// Why:
/// the player holds the deck controls,
/// folder buttons,
/// mode group and header buttons whose names change with state.
#[test]
fn the_player_controls_are_named_when_the_keyboard_reaches_them() {
    for (width, order) in [
        (
            443.0,
            [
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
            ]
            .as_slice(),
        ),
        (
            850.0,
            [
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
            ]
            .as_slice(),
        ),
    ] {
        let (app, _host) = fresh_window_at(width, 900.0);
        load_library(&app);
        settle();
        assert_every_control_named(&app);
        for wanted in order {
            tap(&app, "Tab");
            let (label, role, name) = focused_control(&app);
            assert_eq!(&label, wanted, "width {width}");
            match label.as_str() {
                "folder-trigger" => {
                    assert_eq!(role, AccessibleRole::Button);
                    assert!(
                        name.starts_with("Folder: ") && name.len() > "Folder: ".len(),
                        "folder trigger says {name}"
                    );
                }
                "open-pill" => {
                    assert_eq!(role, AccessibleRole::Button);
                    assert_eq!(name, "Open folder");
                }
                "folder-list" | "track-list" => {
                    // The list delegates its keyboard focus to the row that has the ring, so the focused element is the
                    // row itself with its name and its state; `ui_screen_reader_rows_window_tests` checks each list.
                    assert_eq!(role, AccessibleRole::ListItem, "the focused row of {label}");
                    assert!(!name.trim().is_empty(), "{label} row has a name");
                }
                "seek" => {
                    assert_eq!(role, AccessibleRole::Slider);
                    assert_eq!(name, "Track position");
                }
                "previous" => {
                    assert_eq!(role, AccessibleRole::Button);
                    assert_eq!(name, "Previous track");
                }
                "play" => {
                    assert_eq!(role, AccessibleRole::Button);
                    assert_eq!(name, if app.get_playing() { "Pause" } else { "Play" });
                    let before = app.get_playing();
                    app.set_playing(!before);
                    settle();
                    assert_focused_name(
                        &app,
                        "play",
                        AccessibleRole::Button,
                        if before { "Play" } else { "Pause" },
                    );
                    app.set_playing(before);
                    settle();
                }
                "next" => {
                    assert_eq!(role, AccessibleRole::Button);
                    assert_eq!(name, "Next track");
                }
                "mode-group" => {
                    assert_eq!(role, AccessibleRole::RadioButton);
                    for (mode, expected) in [
                        (0, "Repeat track"),
                        (1, "Play in order"),
                        (2, "Shuffle "),
                        (3, "Shuffle all folders"),
                    ] {
                        app.set_playback_mode(mode);
                        settle();
                        let (still, still_role, still_name) = focused_control(&app);
                        assert_eq!(still, "mode-group");
                        assert_eq!(still_role, AccessibleRole::RadioButton);
                        if mode == 2 {
                            assert!(
                                still_name.starts_with(expected)
                                    && still_name.len() > expected.len(),
                                "shuffle folder says {still_name}"
                            );
                        } else {
                            assert_eq!(still_name, expected, "mode {mode}");
                        }
                    }
                    app.set_playback_mode(1);
                    settle();
                }
                "search" => {
                    assert_eq!(role, AccessibleRole::Button);
                    assert_eq!(name, "Search music");
                }
                "settings" => {
                    assert_eq!(role, AccessibleRole::Button);
                    assert_eq!(name, "Settings");
                }
                other => panic!("unexpected focus stop {other}"),
            }
        }
    }
}

/// What:
/// `the_four_play_orders_are_found_by_name_show_which_is_chosen_and_choose_another` finds all four orders by name,
/// checks which one is chosen and picks another by its default action.
/// Why:
/// each order is its own radio button for a screen reader's own navigation;
/// the keyboard stop delegates focus to the chosen segment so the current order is reported once when Tab lands there.
#[test]
fn the_four_play_orders_are_found_by_name_show_which_is_chosen_and_choose_another() {
    let (app, host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    app.set_shuffle_folder_label("Abba".into());
    app.set_playback_mode(1);
    settle();
    let names = [
        "Repeat track",
        "Play in order",
        "Shuffle Abba",
        "Shuffle all folders",
    ];
    let orders: Vec<ElementHandle> = names
        .iter()
        .map(|name| {
            let found: Vec<ElementHandle> =
                ElementHandle::find_by_accessible_label(&app, name).collect();
            assert_eq!(
                found.len(),
                1,
                "{name} is one accessible element, found {}",
                found.len()
            );
            assert_eq!(
                found[0].accessible_role(),
                Some(AccessibleRole::RadioButton)
            );
            assert_eq!(found[0].accessible_checkable(), Some(true));
            return found[0].clone();
        })
        .collect();
    let checked: Vec<bool> = orders
        .iter()
        .map(|order| return order.accessible_checked().unwrap_or(false))
        .collect();
    assert_eq!(checked, [false, true, false, false]);
    for _ in 0..32 {
        tap(&app, "Tab");
        if focus_label(&app) == "mode-group" {
            break;
        }
    }
    assert_eq!(focus_label(&app), "mode-group");
    assert_eq!(
        focused_accessible(&app),
        (
            AccessibleRole::RadioButton,
            Some("Play in order".to_owned())
        ),
        "the focused accessible node is the chosen order itself"
    );
    host.clear();
    orders[2].invoke_accessible_default_action();
    settle();
    assert!(
        host.sent_texts()
            .iter()
            .any(|text| return text == "mode ShufflePage"),
        "choosing Shuffle folder asks for that mode: {:?}",
        host.sent_texts()
    );
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackMode(
            music_player::command::PlaybackMode::ShufflePage,
        ),
    );
    settle();
    let checked_after: Vec<bool> = names
        .iter()
        .map(|name| {
            let order = ElementHandle::find_by_accessible_label(&app, name)
                .find(|element| {
                    return element.accessible_role() == Some(AccessibleRole::RadioButton);
                })
                .expect("the order is still an accessible radio button");
            return order.accessible_checked().unwrap_or(false);
        })
        .collect();
    assert_eq!(checked_after, [false, false, true, false]);
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::RadioButton, Some("Shuffle Abba".to_owned())),
        "focus now reports the newly chosen order once"
    );
}

/// What:
/// `the_deck_as_a_button_tells_its_role_and_what_plays_and_its_open_controls_are_named` checks the short window's
/// round deck button,
/// its changing name and the open deck's controls.
/// Why:
/// the button stands for the whole deck in a short window and is the control the keyboard lands on there.
#[test]
fn the_deck_as_a_button_tells_its_role_and_what_plays_and_its_open_controls_are_named() {
    let (app, _host) = fresh_window_at(370.0, 427.0);
    load_library(&app);
    advance(600);
    assert_every_control_named(&app);
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..20 {
        tap(&app, "Tab");
        let (label, _role, _name) = focused_control(&app);
        seen.push(label);
    }
    assert!(
        seen.iter().any(|label| return label == "deck-button"),
        "{seen:?}"
    );
    tab_controls_until(&app, "deck-button");
    let (label, role, name) = focused_control(&app);
    assert_eq!(label, "deck-button");
    assert_eq!(role, AccessibleRole::Button);
    assert!(
        name.starts_with("Playback controls. Paused: ") && name.contains("Play in order."),
        "the closed button says {name}"
    );
    app.set_playing(true);
    settle();
    let (_label, _role, playing) = focused_control(&app);
    assert!(
        playing.starts_with("Playback controls. Playing: "),
        "the changed button says {playing}"
    );
    tap(&app, "Enter");
    advance(600);
    assert!(app.get_deck_open(), "Enter opens the deck");
    assert_focused_name(&app, "play", AccessibleRole::Button, "Pause");
    let mut deck_controls: Vec<String> = Vec::new();
    for _ in 0..5 {
        tap(&app, "Tab");
        let (stop, stop_role, stop_name) = focused_control(&app);
        assert_ne!(stop_role, AccessibleRole::None);
        assert!(!stop_name.is_empty());
        deck_controls.push(stop);
    }
    deck_controls.sort();
    assert_eq!(
        deck_controls,
        ["mode-group", "next", "play", "previous", "seek"],
        "the open deck's controls are all named"
    );
}

/// What:
/// `the_search_controls_are_named_when_the_keyboard_reaches_them` checks the query field,
/// Back and Clear.
/// Why:
/// the query is a text field rather than a focus stop,
/// so it must carry its role and name on the input itself.
#[test]
fn the_search_controls_are_named_when_the_keyboard_reaches_them() {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    press(&app, ShortcutAction::Search);
    settle();
    assert_eq!(app.get_route(), 1, "Search opened");
    assert_focused_name(
        &app,
        "search-field",
        AccessibleRole::TextInput,
        "Search music",
    );
    assert_every_control_named(&app);
    app.set_search_query("abc".into());
    settle();
    tab_controls_until(&app, "search-back");
    assert_focused_name(&app, "search-back", AccessibleRole::Button, "Back");
    tab_controls_until(&app, "search-clear");
    assert_focused_name(&app, "search-clear", AccessibleRole::Button, "Clear");
    tab_controls_until(&app, "search-field");
    assert_focused_name(
        &app,
        "search-field",
        AccessibleRole::TextInput,
        "Search music",
    );
}

/// What:
/// `the_text_size_page_controls_are_named_when_focused` checks the page's Back,
/// reset,
/// every stepper button and the typed number field.
/// Why:
/// the number is a spinbox at rest and a text field while typing,
/// and its buttons and labels are reused four times.
#[test]
fn the_text_size_page_controls_are_named_when_focused() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    load_library(&app);
    crate::ui_settings::open_settings(&app);
    advance(32);
    app.invoke_settings_open_text_size();
    advance(32);
    assert_eq!(app.get_route(), 5, "the Text size page opened");
    assert_every_control_named(&app);
    assert_eq!(focus_label(&app), "text-size-0-number");
    let (number_role, number_spoken) = focused_accessible(&app);
    let number_name = number_spoken.unwrap_or_default();
    assert_eq!(number_role, AccessibleRole::Spinbox);
    assert!(
        number_name.starts_with("Pane titles, ") && number_name.ends_with(" pixels"),
        "the resting number says {number_name}"
    );
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..40 {
        tap(&app, "Tab");
        let (label, role, name) = focused_control(&app);
        if seen.contains(&label) {
            break;
        }
        seen.push(label.clone());
        let stepper_row = [
            ("text-size-0", "Pane titles"),
            ("text-size-1", "Group heading letter"),
            ("text-size-2", "Folder names"),
            ("text-size-3", "Track titles"),
        ]
        .into_iter()
        .find(|(prefix, _name)| return label.starts_with(prefix));
        match label.as_str() {
            "text-size-back" => {
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, "Back");
            }
            "reset-text-sizes" => {
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, "Reset text sizes");
            }
            _ if label.ends_with("-minus") => {
                let (_, setting) = stepper_row.expect("a stepper row");
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, format!("Smaller {setting}"));
            }
            _ if label.ends_with("-plus") => {
                let (_, setting) = stepper_row.expect("a stepper row");
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, format!("Larger {setting}"));
            }
            _ if label.ends_with("-number") => {
                let (_, setting) = stepper_row.expect("a stepper row");
                assert_eq!(role, AccessibleRole::Spinbox);
                assert!(
                    name.starts_with(&format!("{setting}, ")) && name.ends_with(" pixels"),
                    "{label} says {name}"
                );
            }
            _ if label.ends_with("-field") => {
                let (_, setting) = stepper_row.expect("a stepper row");
                assert_eq!(role, AccessibleRole::TextInput);
                assert_eq!(name, setting);
            }
            other => panic!("unexpected focused control {other}"),
        }
    }
    for suffix in ["-minus", "-plus", "-field"] {
        for index in 0..4 {
            let label = format!("text-size-{index}{suffix}");
            assert!(seen.contains(&label), "{label} was not reached: {seen:?}");
        }
    }
    assert!(seen.contains(&"text-size-back".to_owned()));
    assert!(seen.contains(&"reset-text-sizes".to_owned()));
}

/// What:
/// `the_memory_page_controls_are_named_when_focused` checks the single memory stepper's controls,
/// the reset row and Back.
/// Why:
/// the memory page gives its buttons descriptions with the next allowed size instead of the default wording.
#[test]
fn the_memory_page_controls_are_named_when_focused() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    load_library(&app);
    crate::ui_settings::open_settings(&app);
    advance(32);
    app.invoke_settings_open_memory();
    advance(32);
    assert_eq!(app.get_route(), 6, "the Memory page opened");
    assert_every_control_named(&app);
    assert_eq!(focus_label(&app), "memory-number");
    let (number_role, number_spoken) = focused_accessible(&app);
    let number_name = number_spoken.unwrap_or_default();
    assert_eq!(number_role, AccessibleRole::Spinbox);
    assert!(
        number_name.starts_with("Memory for track levels, ") && number_name.ends_with(" megabytes"),
        "the resting number says {number_name}"
    );
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..20 {
        tap(&app, "Tab");
        let (label, role, name) = focused_control(&app);
        if seen.contains(&label) {
            break;
        }
        seen.push(label.clone());
        match label.as_str() {
            "memory-back" => {
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, "Back");
            }
            "reset-memory" => {
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, "Reset to Automatic");
            }
            "memory-minus" => {
                assert_eq!(role, AccessibleRole::Button);
                assert!(
                    name.starts_with("Smaller, to ") && name.ends_with(" megabytes"),
                    "minus says {name}"
                );
            }
            "memory-plus" => {
                assert_eq!(role, AccessibleRole::Button);
                assert!(
                    name.starts_with("Larger, to ") && name.ends_with(" megabytes"),
                    "plus says {name}"
                );
            }
            "memory-number" => {
                assert_eq!(role, AccessibleRole::Spinbox);
                assert!(
                    name.starts_with("Memory for track levels, ") && name.ends_with(" megabytes"),
                    "the number says {name}"
                );
            }
            "memory-field" => {
                assert_eq!(role, AccessibleRole::TextInput);
                assert_eq!(name, "Memory for track levels");
            }
            other => panic!("unexpected focused control {other}"),
        }
    }
    for wanted in [
        "memory-back",
        "reset-memory",
        "memory-minus",
        "memory-plus",
        "memory-field",
    ] {
        assert!(
            seen.contains(&wanted.to_owned()),
            "{wanted} was not reached: {seen:?}"
        );
    }
}

/// What:
/// `the_settings_and_editor_controls_are_named_when_focused` checks Settings' Back,
/// the Template field,
/// the insert field buttons,
/// the editor's reset and Back,
/// and the Licenses page's Back.
/// Why:
/// the template editor mounts both inside the wide Settings page and alone in the narrow window.
#[test]
fn the_settings_and_editor_controls_are_named_when_focused() {
    for width in [443.0, 850.0] {
        let (app, _host) = fresh_window_at(width, 900.0);
        load_library(&app);
        crate::ui_settings::open_settings(&app);
        advance(32);
        assert_every_control_named(&app);
        assert_eq!(focus_label(&app), "settings-list");
        tab_controls_until(&app, "settings-back");
        assert_focused_name(&app, "settings-back", AccessibleRole::Button, "Back");
        if width == 850.0 {
            app.set_editor_can_reset(true);
            settle();
            let mut seen: Vec<String> = Vec::new();
            for _ in 0..40 {
                tap(&app, "Tab");
                let (label, role, name) = focused_control(&app);
                if seen.contains(&label) {
                    break;
                }
                seen.push(label.clone());
                match label.as_str() {
                    "settings-list" => {
                        // The list delegates its keyboard focus to the row that has the ring.
                        assert_eq!(role, AccessibleRole::Button, "the focused Settings row");
                        assert!(
                            !name.trim().is_empty(),
                            "the focused Settings row has a name"
                        );
                    }
                    "settings-back" => {
                        assert_eq!(role, AccessibleRole::Button);
                        assert_eq!(name, "Back");
                    }
                    "template-field" => {
                        assert_eq!(role, AccessibleRole::TextInput);
                        assert_eq!(name, "Template");
                    }
                    "reset" => {
                        assert_eq!(role, AccessibleRole::Button);
                        assert_eq!(name, "Reset to default");
                    }
                    _ if label.starts_with("insert-field-") => {
                        assert_eq!(role, AccessibleRole::Button);
                        assert!(
                            name.starts_with("Insert ") && name.len() > "Insert ".len(),
                            "{label} says {name}"
                        );
                    }
                    other => panic!("unexpected Settings control {other} at {width}"),
                }
            }
            assert!(seen.contains(&"template-field".to_owned()), "{seen:?}");
            assert!(
                seen.iter()
                    .any(|label| return label.starts_with("insert-field-")),
                "{seen:?}"
            );
            assert!(seen.contains(&"reset".to_owned()), "{seen:?}");
        }
    }
    let (app, _host) = fresh_window_at(443.0, 900.0);
    load_library(&app);
    crate::ui_settings::open_settings(&app);
    advance(32);
    app.invoke_settings_open_template(0);
    advance(200);
    assert_eq!(app.get_route(), 3, "the template editor page opened");
    app.set_editor_can_reset(true);
    settle();
    assert_every_control_named(&app);
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..40 {
        tap(&app, "Tab");
        let (label, role, name) = focused_control(&app);
        if seen.contains(&label) {
            break;
        }
        seen.push(label.clone());
        match label.as_str() {
            "editor-back" => {
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, "Back");
            }
            "template-field" => {
                assert_eq!(role, AccessibleRole::TextInput);
                assert_eq!(name, "Template");
            }
            "reset" => {
                assert_eq!(role, AccessibleRole::Button);
                assert_eq!(name, "Reset to default");
            }
            _ if label.starts_with("insert-field-") => {
                assert_eq!(role, AccessibleRole::Button);
                assert!(name.starts_with("Insert "), "{label} says {name}");
            }
            other => panic!("unexpected editor control {other}"),
        }
    }
    for wanted in ["editor-back", "template-field", "reset"] {
        assert!(
            seen.contains(&wanted.to_owned()),
            "{wanted} was not reached: {seen:?}"
        );
    }
    assert!(
        seen.iter()
            .any(|label| return label.starts_with("insert-field-")),
        "{seen:?}"
    );
    let (licenses_app, _licenses_host) = fresh_window_at(443.0, 900.0);
    load_library(&licenses_app);
    crate::ui_settings::open_settings(&licenses_app);
    advance(32);
    licenses_app.invoke_settings_open_licenses();
    advance(32);
    assert_eq!(licenses_app.get_route(), 4, "the Licenses page opened");
    assert_every_control_named(&licenses_app);
    assert_focused_name(
        &licenses_app,
        "licenses-text",
        AccessibleRole::Groupbox,
        "License notices",
    );
    tab_controls_until(&licenses_app, "licenses-back");
    assert_focused_name(
        &licenses_app,
        "licenses-back",
        AccessibleRole::Button,
        "Back",
    );
}

/// What:
/// `the_first_run_button_is_named_when_focused` checks the first-run pane's primary action.
/// Why:
/// the button's name is its visible label on the pane.
#[test]
fn the_first_run_button_is_named_when_focused() {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    app.set_first_run_state(1);
    app.set_first_run_title("Choose your music".into());
    app.set_first_run_body("Pick the folder that holds it.".into());
    app.set_first_run_primary_label("Choose folder".into());
    settle();
    assert_every_control_named(&app);
    for _ in 0..16 {
        tap(&app, "Tab");
        let _ = focused_control(&app);
        if focus_label(&app) == "first-run-primary" {
            break;
        }
    }
    assert_focused_name(
        &app,
        "first-run-primary",
        AccessibleRole::Button,
        "Choose folder",
    );
}
