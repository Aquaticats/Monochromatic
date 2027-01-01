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
/// `folder_not_watched_message` says that the player cannot notice changes in the folder by itself.
/// Why:
/// the person is told what happened and what it means in plain words,
/// without a technical term:
/// a song added now appears when they switch back to the window.
pub(crate) fn folder_not_watched_message(name: &str) -> String {
    let shown: String = shortened_in_the_middle(name, SHOWN_NAME_MOST_CLUSTERS);
    return format!(
        "The player can't see changes to the folder “{shown}” on its own, so a song you add now appears when you switch back to the window."
    );
}

/// What:
/// `folder_not_answering_message` says that the open folder has not been answered by its drive.
/// Why:
/// the words are the folder's own message at a start (D150),
/// with a long name cut in the middle so the message can be read whole.
pub(crate) fn folder_not_answering_message(name: &str) -> String {
    let shown: String = shortened_in_the_middle(name, SHOWN_NAME_MOST_CLUSTERS);
    return format!(
        "The folder “{shown}” is not answering yet. It opens by itself when its drive answers."
    );
}

/// The systems the player runs on,
/// as far as the words to a person differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SoundSystem {
    /// PipeWire,
    /// or ALSA without it.
    Linux,
    /// The system's own sound on a Mac.
    MacOs,
    /// The system's own sound on Windows.
    Windows,
}

/// What a person is told when there is no sound output,
/// on each system.
/// All three sentences are proposed:
/// the owner has not decided them.
/// The system is a value,
/// so each sentence is tested on any system.
pub(crate) fn audio_unavailable_message_on(system: SoundSystem) -> &'static str {
    return match system {
        SoundSystem::Linux => {
            "No sound output. Start PipeWire or set up an ALSA sound card; the player goes on by itself."
        }
        SoundSystem::MacOs => {
            "No sound output. Connect or turn on speakers or headphones; the player goes on by itself."
        }
        SoundSystem::Windows => {
            "No sound output. Plug in or turn on speakers or headphones; the player goes on by itself."
        }
    };
}

/// The sentence of the system this build runs on:
/// the cause,
/// and what a person there can do.
pub(crate) fn audio_unavailable_message() -> &'static str {
    let system = if cfg!(target_os = "macos") {
        SoundSystem::MacOs
    } else if cfg!(windows) {
        SoundSystem::Windows
    } else {
        SoundSystem::Linux
    };
    return audio_unavailable_message_on(system);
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
