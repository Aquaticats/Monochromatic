//! Tests for the pure track menu model in `ui_menu_model`.

use super::*;
use music_player::system_trash_name::{
    System,
    THIS_SYSTEM,
    move_to_trash_label,
};

#[test]
fn menu_has_the_six_actions_in_order_with_their_icons() {
    let items = menu_items(None, KeyboardPlatform::WindowsLinux);
    let icons: Vec<i32> = items.iter().map(|item| return item.icon).collect();
    assert_eq!(icons, vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(items[0].label, "Play");
    assert_eq!(items[5].label, move_to_trash_label(THIS_SYSTEM));
}

#[test]
fn only_move_to_trash_is_destructive() {
    let items = menu_items(None, KeyboardPlatform::WindowsLinux);
    let destructive: Vec<&str> = items
        .iter()
        .filter(|item| return item.destructive)
        .map(|item| return item.label.as_str())
        .collect();
    assert_eq!(destructive, vec![move_to_trash_label(THIS_SYSTEM)]);
}

#[test]
fn a_lent_song_menu_offers_no_trash_and_no_show_in_file_manager() {
    let actions = music_player::track_menu::track_menu_actions_for_lent_song();
    let items = menu_items_for_actions(None, KeyboardPlatform::WindowsLinux, actions);
    let labels: Vec<&str> = items
        .iter()
        .map(|item| return item.label.as_str())
        .collect();
    assert_eq!(
        labels,
        vec![
            "Play",
            "Start shuffle from here",
            "File details",
            "Copy filename"
        ]
    );
    assert!(!items.iter().any(|item| return item.destructive));
    assert_eq!(items[2].shortcut, "");
    assert_eq!(items[3].shortcut, "Ctrl+Shift+C");
}

#[test]
fn details_row_carries_the_size_value_and_no_other_row_does() {
    let items = menu_items(Some("4.2 MB"), KeyboardPlatform::WindowsLinux);
    assert_eq!(items[2].value, "4.2 MB");
    let others: Vec<&str> = items
        .iter()
        .enumerate()
        .filter(|(index, _)| return *index != 2)
        .map(|(_, item)| return item.value.as_str())
        .collect();
    assert!(others.iter().all(|value| return value.is_empty()));
}

#[test]
fn human_size_uses_kb_mb_and_gb_steps() {
    assert_eq!(human_size(512), "0.5 KB");
    assert_eq!(human_size(3 * 1024 * 1024 + 512 * 1024), "3.5 MB");
    assert_eq!(human_size(2 * 1024 * 1024 * 1024), "2.0 GB");
}

#[test]
fn every_row_but_the_shuffle_row_shows_its_shortcut_on_windows_and_linux() {
    let items = menu_items(None, KeyboardPlatform::WindowsLinux);
    let shortcuts: Vec<&str> = items
        .iter()
        .map(|item| return item.shortcut.as_str())
        .collect();
    assert_eq!(
        shortcuts,
        vec!["Enter", "", "", "Ctrl+Shift+E", "Ctrl+Shift+C", "Delete"]
    );
}

#[test]
fn the_shortcuts_use_the_mac_glyphs_on_the_mac_map() {
    let items = menu_items(None, KeyboardPlatform::Mac);
    assert_eq!(items[4].shortcut, "\u{2318}\u{21E7}C");
    assert_eq!(items[5].shortcut, "Delete");
}

#[test]
fn the_menu_actions_that_change_nothing_visible_confirm_in_plain_words() {
    assert_eq!(
        copied_text("04 Quo Vadis.wav"),
        "Copied 04 Quo Vadis.wav to the clipboard"
    );
    assert_eq!(
        shown_in_file_manager_text("04 Quo Vadis.wav"),
        "Shown 04 Quo Vadis.wav in your file manager"
    );
    assert_eq!(
        opened_folder_in_file_manager_text("04 Quo Vadis.wav"),
        "Opened the folder of 04 Quo Vadis.wav in your file manager"
    );
}

#[test]
fn a_long_file_name_is_cut_in_the_middle_and_the_sentence_keeps_its_end() {
    let name = format!("start{}end.flac", "a".repeat(200));
    for (message, end) in [
        (copied_text(&name), "end.flac to the clipboard"),
        (
            shown_in_file_manager_text(&name),
            "end.flac in your file manager",
        ),
        (
            opened_folder_in_file_manager_text(&name),
            "end.flac in your file manager",
        ),
        (
            moved_to_trash_text_on(System::Linux, &name),
            "end.flac to the trash",
        ),
    ] {
        assert!(message.ends_with(end), "got {message:?}");
        assert!(
            message.contains("start") && message.contains('\u{2026}'),
            "got {message:?}"
        );
        assert!(!message.contains(&name), "got {message:?}");
    }
}

#[test]
fn the_message_after_a_move_uses_each_systems_word() {
    assert_eq!(
        moved_to_trash_text_on(System::Linux, "a.flac"),
        "Moved a.flac to the trash"
    );
    assert_eq!(
        moved_to_trash_text_on(System::Mac, "a.flac"),
        "Moved a.flac to the Trash"
    );
    assert_eq!(
        moved_to_trash_text_on(System::Windows, "a.flac"),
        "Moved a.flac to the Recycle Bin"
    );
}
