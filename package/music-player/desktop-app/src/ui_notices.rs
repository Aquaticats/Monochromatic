//! Plain-language message for an event the user did not ask about:
//! a file that left the folder.
//!
//! What:
//! a pure function that turns an engine report into the one or two lines a message shows.
//! Why:
//! D83 says a failure is explained in a floating message that names the file and fits two lines;
//! keeping the words apart from the window code lets tests read them without a window.
//! The report of files that cannot be played is no longer a message in the window (D122):
//! its words are in `unplayable_notification_logic` and it goes to the desktop as a system notification.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fileGoneMessage = (path: string, wasPlaying: boolean) => `${basename(path)} was removed from the folder.`;
//! ```

/// Imports the path type that names the file a notice is about.
use std::path::Path;

/// Imports the cut in the middle of a long file name that a message shows.
use music_player::shortened_in_the_middle::{
    SHOWN_NAME_MOST_CLUSTERS,
    shortened_in_the_middle,
};
/// Imports the file name text and the report that notices share with the system notification.
use music_player::unplayable_notification_logic::{
    file_name_text,
    unplayable_message,
};

/// What:
/// `file_gone_message` words the report that the selected track's file left the folder.
/// Why:
/// the row disappears and playback stops,
/// so the message says which file and,
/// when it was playing,
/// that playback stopped because of it (PB2).
pub(crate) fn file_gone_message(
    path: &Path,
    was_playing: bool,
) -> String {
    let name: String = file_name_text(path);
    if was_playing {
        return format!("{name} was removed from the folder, so playback stopped.");
    }
    return format!("{name} was removed from the folder.");
}

/// What:
/// `chosen_file_unplayable_message` words the window's answer to a chosen file that cannot be opened.
/// Why:
/// the words are the system notification's (D122),
/// with a long name cut in the middle so the window's message can be read whole.
pub(crate) fn chosen_file_unplayable_message(path: &Path) -> String {
    let name: String = shortened_in_the_middle(&file_name_text(path), SHOWN_NAME_MOST_CLUSTERS);
    // The shortened name holds no path separator, so the report names it as it is.
    return unplayable_message(&[std::path::PathBuf::from(name)]);
}

/// What:
/// `folder_away_message` says that the open folder is not there.
/// Why:
/// the sentence is the one the pane shows at a start with the folder away (D150),
/// with a long name cut in the middle so the message can be read whole.
pub(crate) fn folder_away_message(name: &str) -> String {
    let shown: String = shortened_in_the_middle(name, SHOWN_NAME_MOST_CLUSTERS);
    return format!("The folder “{shown}” is not there right now.");
}

/// What:
/// `audio_unavailable_message` words the report that no audio output could be opened.
/// Why:
/// the player keeps working without sound,
/// so the person needs the cause and what to start;
/// the wording names both Linux sound systems the player can use and avoids developer words.
pub(crate) fn audio_unavailable_message() -> &'static str {
    return "No sound output is available, so nothing will be heard. Start a sound server such as PipeWire, or set up an ALSA sound card. The player goes on by itself when an output is there.";
}

/// What:
/// `denied_file_message` words the answer to choosing a file the system does not let the player read.
/// The words are proposed:
/// the owner has not decided them.
/// Why:
/// the person did something and waits for an answer (D148),
/// which names the file and who refuses.
pub(crate) fn denied_file_message(path: &Path) -> String {
    let name: String = shortened_in_the_middle(&file_name_text(path), SHOWN_NAME_MOST_CLUSTERS);
    return format!("Your system does not let the player read {name}.");
}

/// Unit tests of `ui_notices`,
/// in the sidecar file `ui_notices_tests.rs`.
/// Role of the module:
/// plain-language message for an event the user did not ask about:
/// a file that left the folder.
#[cfg(test)]
#[path = "ui_notices_tests.rs"]
mod tests;
