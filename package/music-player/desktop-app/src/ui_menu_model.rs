//! Pure track menu model:
//! the rows,
//! icons and dividers for one track.
//!
//! What:
//! `menu_items` builds the menu rows from the shared action list in `track_menu`.
//! Why:
//! the action order,
//! the grouping and the destructive row come from the Rust model;
//! the window only draws them.

/// Imports the keyboard platform and the shortcut action that a menu row can name.
use music_player::keymap::{
    KeyboardPlatform,
    ShortcutAction,
};
/// Imports the shortcut text that a row shows.
use music_player::keymap_bindings::shortcut_text;
/// Imports the cut in the middle of a long file name that a message shows.
use music_player::shortened_in_the_middle::{
    SHOWN_NAME_MOST_CLUSTERS,
    shortened_in_the_middle,
};
/// Imports each system's word for the trash.
use music_player::system_trash_name::{
    System,
    THIS_SYSTEM,
    trash_name,
};
/// Imports the track menu actions,
/// their labels and the list and dividers of a menu.
use music_player::track_menu::{
    TrackMenuAction,
    access_label,
    label,
    track_menu_divider_flags,
};

/// What:
/// `MenuItemView` is one menu row as plain values.
/// Why:
/// the window's `TrackMenuItem` struct holds Slint strings,
/// which the pure model does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MenuItemView = { label: string; icon: number; destructive: boolean; dividerBefore: boolean; value: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItemView {
    /// Visible label of the action.
    pub label: String,
    /// The part of the label before its access letter.
    pub label_before: String,
    /// The access letter as written in the label;
    /// the window draws it underlined.
    pub access: String,
    /// The part of the label after its access letter.
    pub label_after: String,
    /// Glyph index in the menu's icon order.
    pub icon: i32,
    /// True for the destructive action.
    pub destructive: bool,
    /// True when a divider sits above this row.
    pub divider_before: bool,
    /// Inline value after the label;
    /// only the details row carries one.
    pub value: String,
    /// Shortcut of the action on the running platform,
    /// drawn right-aligned;
    /// empty for an action with none.
    pub shortcut: String,
}

/// What:
/// `icon_index` gives the glyph index the menu component draws for an action.
/// Why:
/// the menu's icon order is fixed:
/// play,
/// shuffle,
/// details,
/// show,
/// copy,
/// trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const iconIndex = (action: TrackMenuAction): number => ICON_ORDER.indexOf(action);
/// ```
pub fn icon_index(action: TrackMenuAction) -> i32 {
    return match action {
        TrackMenuAction::Play => 0,
        TrackMenuAction::ShuffleFromHere => 1,
        TrackMenuAction::Details => 2,
        TrackMenuAction::ShowInFileManager => 3,
        TrackMenuAction::CopyFilename => 4,
        TrackMenuAction::MoveToTrash => 5,
    };
}

/// What:
/// `shortcut_action_of` gives the shortcut action whose chord a menu row shows.
/// Why:
/// D106 shows each action's shortcut in its menu row;
/// Play is Enter on the focused row,
/// and Start shuffle from here and File details have no shortcut (D114).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortcutActionOf = (action: TrackMenuAction): ShortcutAction | null => ...;
/// ```
pub fn shortcut_action_of(action: TrackMenuAction) -> Option<ShortcutAction> {
    return match action {
        TrackMenuAction::Play => Some(ShortcutAction::ListActivate),
        TrackMenuAction::ShuffleFromHere | TrackMenuAction::Details => None,
        TrackMenuAction::ShowInFileManager => Some(ShortcutAction::RowShow),
        TrackMenuAction::CopyFilename => Some(ShortcutAction::RowCopy),
        TrackMenuAction::MoveToTrash => Some(ShortcutAction::RowTrash),
    };
}

/// What:
/// `menu_items` builds every menu row,
/// with the file size as the details value and each action's shortcut.
/// Why:
/// the details row shows its value inline (D7),
/// the value is read when the menu opens,
/// and every row shows its shortcut (D106).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const menuItems = (size: string | null, platform: KeyboardPlatform): MenuItemView[] => { ... };
/// ```
#[cfg(test)]
pub fn menu_items(
    size_text: Option<&str>,
    platform: KeyboardPlatform,
) -> Vec<MenuItemView> {
    return menu_items_for_actions(
        size_text,
        platform,
        music_player::track_menu::track_menu_actions_for(),
    );
}

/// What:
/// `menu_items_for_actions` builds the rows for the menu actions `actions`.
/// Why:
/// a lent song has its own shorter action list,
/// and the window draws whichever list is offered for the track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const menuItemsForActions = (size: string | null, platform: KeyboardPlatform,
///   actions: TrackMenuAction[]) => { ... };
/// ```
pub fn menu_items_for_actions(
    size_text: Option<&str>,
    platform: KeyboardPlatform,
    actions: &[TrackMenuAction],
) -> Vec<MenuItemView> {
    let dividers = track_menu_divider_flags(actions);
    let mut items: Vec<MenuItemView> = Vec::with_capacity(actions.len());
    for (action, divider) in actions.iter().zip(dividers) {
        let shortcut: String = match shortcut_action_of(*action) {
            Some(chord) => shortcut_text(chord, platform),
            None => String::new(),
        };
        let (label_before, access, label_after) = access_label(*action);
        items.push(MenuItemView {
            label: label(*action).to_string(),
            label_before,
            access,
            label_after,
            icon: icon_index(*action),
            destructive: action.destructive(),
            divider_before: divider,
            value: match action {
                TrackMenuAction::Details => size_text.unwrap_or("").to_string(),
                _ => String::new(),
            },
            shortcut,
        });
    }
    return items;
}

/// What:
/// `copied_text` writes the message shown after Copy filename worked.
/// Why:
/// the clipboard changes where the user cannot see it,
/// so the action says what it put there.
pub fn copied_text(file_name: &str) -> String {
    let name = shortened_in_the_middle(file_name, SHOWN_NAME_MOST_CLUSTERS);
    return format!("Copied {name} to the clipboard");
}

/// What:
/// `shown_in_file_manager_text` writes the message shown after Show in file manager where the file was selected.
/// Why:
/// the file manager opens as its own window,
/// so the action confirms that the song was shown.
pub fn shown_in_file_manager_text(file_name: &str) -> String {
    let name = shortened_in_the_middle(file_name, SHOWN_NAME_MOST_CLUSTERS);
    return format!("Shown {name} in your file manager");
}

/// What:
/// `opened_folder_in_file_manager_text` writes the message shown when only the folder opened.
/// Why:
/// where no file manager could be told which file is meant,
/// the message must say the folder opened and not that the song was shown.
pub fn opened_folder_in_file_manager_text(file_name: &str) -> String {
    let name = shortened_in_the_middle(file_name, SHOWN_NAME_MOST_CLUSTERS);
    return format!("Opened the folder of {name} in your file manager");
}

/// What:
/// `moved_to_trash_text` writes the message shown after Move to trash worked.
/// Why:
/// the row is gone from the list,
/// so the message says which file left.
pub fn moved_to_trash_text(file_name: &str) -> String {
    return moved_to_trash_text_on(THIS_SYSTEM, file_name);
}

/// What:
/// `moved_to_trash_text_on` is the same message in the words of `system`.
/// Why:
/// a test asks for each system's sentence.
pub(crate) fn moved_to_trash_text_on(
    system: System,
    file_name: &str,
) -> String {
    let name = shortened_in_the_middle(file_name, SHOWN_NAME_MOST_CLUSTERS);
    return format!("Moved {name} to the {}", trash_name(system));
}

/// What:
/// `human_size` formats a byte count with one decimal in KB,
/// MB or GB.
/// Why:
/// the details row shows a size a person can read at a glance.
pub fn human_size(bytes: u64) -> String {
    /// Bytes in a kibibyte,
    /// from which larger sizes are scaled.
    const KB: f64 = 1024.0;
    let value = bytes as f64;
    if value >= KB * KB * KB {
        return format!("{:.1} GB", value / (KB * KB * KB));
    }
    if value >= KB * KB {
        return format!("{:.1} MB", value / (KB * KB));
    }
    return format!("{:.1} KB", value / KB);
}

/// Unit tests of `ui_menu_model`,
/// in the sidecar file `ui_menu_model_tests.rs`.
/// Role of the module:
/// pure track menu model:
/// the rows,
/// icons and dividers for one track.
#[cfg(test)]
#[path = "ui_menu_model_tests.rs"]
mod tests;
