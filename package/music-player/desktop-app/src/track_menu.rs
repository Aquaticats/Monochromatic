//! Track context menu actions,
//!  ported from `TrackMenuAction.kt` and the pure helpers in `TrackMenuPopup.kt` (`trackMenuDividerFlags`,
//!  `trackMenuDetailsSuffix`).
//!
//! The action list is pure data shared by the menu,
//!  its tests,
//!  and later wiring.
//! The order and the visible wording are accepted decision D7 text.

/// What:
///      `pub enum TrackMenuAction` declares the six actions of the track context menu.
/// Why:
///      A closed enum keeps an extra action out of the menu,
///  and the variant order is the display order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackMenuAction = "play" | "shuffleFromHere" | "details"
///   | "showInFileManager" | "copyFilename" | "moveToTrash";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackMenuAction {
    /// Starts playback of the track from its beginning.
    Play,
    /// Starts shuffled playback beginning at the track.
    ShuffleFromHere,
    /// Shows the file information for the track.
    Details,
    /// Reveals the track file in the system file manager.
    ShowInFileManager,
    /// Copies the file name of the track to the clipboard.
    CopyFilename,
    /// Moves the track file to the trash,
    ///  which the menu marks as destructive.
    MoveToTrash,
}

/// What:
///      `TRACK_MENU_ACTIONS` lists the six actions in display order.
/// Why:
///      Decision D7 shows the same six actions for every track,
///  so one static list serves all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allActions: readonly TrackMenuAction[] = ["play", "shuffleFromHere", ...];
/// ```
const TRACK_MENU_ACTIONS: [TrackMenuAction; 6] = [
    TrackMenuAction::Play,
    TrackMenuAction::ShuffleFromHere,
    TrackMenuAction::Details,
    TrackMenuAction::ShowInFileManager,
    TrackMenuAction::CopyFilename,
    TrackMenuAction::MoveToTrash,
];

/// What:
///      `TRACK_MENU_ACTIONS_FOR_LENT_SONG` lists the four actions offered for a song the document portal lent.
/// Why:
///      Nothing is written beside a lent song and its host folder cannot be shown,
///      so Move to trash and
///      Show in file manager are not offered;
///      Play,
///      Start shuffle from here,
///      File details and Copy filename stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actionsForLentSong = ["play", "shuffleFromHere", "details", "copyFilename"];
/// ```
const TRACK_MENU_ACTIONS_FOR_LENT_SONG: [TrackMenuAction; 4] = [
    TrackMenuAction::Play,
    TrackMenuAction::ShuffleFromHere,
    TrackMenuAction::Details,
    TrackMenuAction::CopyFilename,
];

/// Methods of `TrackMenuAction`.
impl TrackMenuAction {
    /// What:
    ///      `group` returns the divider section an action belongs to.
    /// Why:
    ///      Neighbours with equal groups share a section,
    ///  and a change between neighbours starts a new one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// group: number;
    /// ```
    pub fn group(self) -> u8 {
        return match self {
            Self::Play | Self::ShuffleFromHere => 0,
            Self::Details => 1,
            Self::ShowInFileManager | Self::CopyFilename | Self::MoveToTrash => 2,
        };
    }

    /// What:
    ///      `destructive` is true only for the action that removes the file from storage.
    /// Why:
    ///      The menu shows destruction with a label and icon as well as the error role,
    ///  never color alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// destructive: boolean;
    /// ```
    pub fn destructive(self) -> bool {
        return matches!(self, Self::MoveToTrash);
    }
}

/// What:
///      `pub fn track_menu_actions_for` returns the ordered menu for any track.
/// Why:
///      The menu is the same for every track,
///  so no track state is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackMenuActionsFor(): readonly TrackMenuAction[] { return allActions; }
/// ```
pub fn track_menu_actions_for() -> &'static [TrackMenuAction] {
    return &TRACK_MENU_ACTIONS;
}

/// What:
///      `pub fn track_menu_actions_for_lent_song` returns the ordered menu for a song the document portal lent.
/// Why:
///      A lent song has no host folder the file manager could show and nothing may be written beside it (D171).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackMenuActionsForLentSong(): readonly TrackMenuAction[] { return actionsForLentSong; }
/// ```
pub fn track_menu_actions_for_lent_song() -> &'static [TrackMenuAction] {
    return &TRACK_MENU_ACTIONS_FOR_LENT_SONG;
}

/// What:
///      `track_menu_actions_offering` returns the menu for a track,
///      leaving the destructive trash entry out where Undo could not restore the song.
/// Why:
///      D171 offers the trash only where the song's folder may be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trackMenuActionsOffering = (offerTrash: boolean): readonly TrackMenuAction[] =>
///   offerTrash ? allActions : allActions.filter((a) => a !== "moveToTrash");
/// ```
pub fn track_menu_actions_offering(offer_trash: bool) -> &'static [TrackMenuAction] {
    if offer_trash {
        return &TRACK_MENU_ACTIONS;
    }
    return &TRACK_MENU_ACTIONS[..TRACK_MENU_ACTIONS.len() - 1];
}

/// What:
///      `pub fn label` returns the exact visible wording of one action.
/// Why:
///      The wording is accepted D7 text,
///  so it lives beside the action identities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function label(action: TrackMenuAction): string { /* exhaustive switch */ }
/// ```
pub fn label(action: TrackMenuAction) -> &'static str {
    return match action {
        TrackMenuAction::Play => "Play",
        TrackMenuAction::ShuffleFromHere => "Start shuffle from here",
        TrackMenuAction::Details => "File details",
        TrackMenuAction::ShowInFileManager => "Show in file manager",
        TrackMenuAction::CopyFilename => "Copy filename",
        TrackMenuAction::MoveToTrash => {
            crate::system_trash_name::move_to_trash_label(crate::system_trash_name::THIS_SYSTEM)
        }
    };
}

/// What:
///      `pub fn track_menu_divider_flags` marks,
///  for each action,
///  whether a divider is drawn just before it.
/// Why:
///      Dividers are drawn at group changes,
///  so the first action never gets one and an empty menu gets none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackMenuDividerFlags(actions: TrackMenuAction[]): boolean[] {
///   return actions.map((action, index) => index > 0 && action.group !== actions[index - 1].group);
/// }
/// ```
pub fn track_menu_divider_flags(actions: &[TrackMenuAction]) -> Vec<bool> {
    let mut flags: Vec<bool> = Vec::with_capacity(actions.len());
    for (index, action) in actions.iter().enumerate() {
        flags.push(index > 0 && action.group() != actions[index - 1].group());
    }
    return flags;
}

/// What:
///      `ACCESS_KEYS` is the one table of the menu's access keys:
/// the letter that runs each row while the menu is open.
/// Why:
///      D114 gives every row one unique letter taken from its own words and drawn underlined in the label,
/// so the row can be run with one key press;
/// keeping the letters in one table makes uniqueness testable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCESS_KEYS: ReadonlyArray<[TrackMenuAction, string]> = [["play", "p"], ["shuffleFromHere", "s"], ...];
/// ```
const ACCESS_KEYS: [(TrackMenuAction, char); 6] = [
    (TrackMenuAction::Play, 'p'),
    (TrackMenuAction::ShuffleFromHere, 's'),
    (TrackMenuAction::Details, 'd'),
    (TrackMenuAction::ShowInFileManager, 'f'),
    (TrackMenuAction::CopyFilename, 'c'),
    (TrackMenuAction::MoveToTrash, 'm'),
];

/// What:
///      `pub fn access_key(action: TrackMenuAction) -> char` returns the lowercase access letter of one row.
/// Why:
///      The window underlines it and the key classifier matches it,
/// both from the same table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accessKey = (action: TrackMenuAction): string => ACCESS_KEYS.find(([a]) => a === action)![1];
/// ```
pub fn access_key(action: TrackMenuAction) -> char {
    for (candidate, letter) in ACCESS_KEYS.iter() {
        if *candidate == action {
            return *letter;
        }
    }
    return '?';
}

/// What:
///      `pub fn access_action(letter: char) -> Option<TrackMenuAction>` finds the row an access letter runs,
/// ignoring case.
/// Why:
///      A key press while the menu is open names a row by its letter;
/// an unassigned letter runs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accessAction = (letter: string) => ACCESS_KEYS.find(([, l]) => l === letter.toLowerCase())?.[0] ?? null;
/// ```
pub fn access_action(letter: char) -> Option<TrackMenuAction> {
    let lowered: char = letter.to_lowercase().next()?;
    for (action, candidate) in ACCESS_KEYS.iter() {
        if *candidate == lowered {
            return Some(*action);
        }
    }
    return None;
}

/// What:
///      `pub fn access_label(action: TrackMenuAction) -> (String, String, String)` splits a row's label around its access
///  letter:
/// the text before it,
/// the letter as written in the label,
/// and the text after it.
/// Why:
///      The window draws the middle part underlined (the second channel besides the letter itself);
/// the split is taken at the first occurrence of the letter in the label,
/// ignoring case,
/// so the three parts always join back into the label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accessLabel(action: TrackMenuAction): [string, string, string] {
///   const text = label(action); const i = text.toLowerCase().indexOf(accessKey(action));
///   return [text.slice(0, i), text[i], text.slice(i + 1)];
/// }
/// ```
pub fn access_label(action: TrackMenuAction) -> (String, String, String) {
    let text: &str = label(action);
    let letter: char = access_key(action);
    let mut found: Option<(usize, char)> = None;
    for (offset, character) in text.char_indices() {
        if character.to_lowercase().next() == Some(letter) {
            found = Some((offset, character));
            break;
        }
    }
    return match found {
        Some((offset, character)) => {
            let end: usize = offset + character.len_utf8();
            (
                text[..offset].to_string(),
                text[offset..end].to_string(),
                text[end..].to_string(),
            )
        }
        None => (text.to_string(), String::new(), String::new()),
    };
}

/// What:
///      `pub fn track_menu_details_suffix` returns the text appended after File details.
/// Why:
///      The dB value joins the label with a middle dot,
///  and an absent or blank value adds no text at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackMenuDetailsSuffix(detailsValue: string | null): string {
///   return detailsValue === null || detailsValue.trim() === "" ? "" : ` · ${detailsValue}`;
/// }
/// ```
pub fn track_menu_details_suffix(details_value: Option<&str>) -> String {
    return match details_value {
        Some(value) if !value.trim().is_empty() => format!(" · {value}"),
        _ => String::new(),
    };
}

/// Unit tests in `track_menu_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "track_menu_tests.rs"]
mod tests;
