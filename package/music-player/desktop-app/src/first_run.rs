//! First-run screen copy,
//!  ported from `FirstRunState.kt`.
//!
//! The first-run screens explain an opened folder with no audio,
//!  a start with no folder open,
//! a folder that is still being read and one that is waited for.
//!  Every string and the one button live in `first_run_copy`,
//!  so the pane
//! and the tests read the same source.
//!  The states of Android's device music library are not ported:
//!  the desktop has no such library.
//!  No Slint or I/O is used.

/// What:
///      `pub const OPEN_FOLDER_LABEL` names the action that chooses another folder.
/// Why:
///      It is the one button of the message (D150),
///  and the tests compare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPEN_FOLDER_LABEL = "Open a folder";
/// ```
pub const OPEN_FOLDER_LABEL: &str = "Open a folder";

/// What:
///      `pub enum FirstRunState` declares the first-run screens.
/// Why:
///      Each screen explains the state of the open source,
///  and the set is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstRunState = "FOLDER_NO_AUDIO" | "NO_FOLDER_OPEN" | "READING" | "FOLDER_AWAY" | "FOLDER_NOT_ANSWERING" | "FOLDER_DENIED";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstRunState {
    /// The chosen folder was read completely and holds no supported audio file.
    FolderNoAudio,
    /// No folder is open,
    /// so the desktop asks the user to choose one.
    NoFolderOpen,
    /// The opened folder is still being read,
    /// so its tracks are not known yet.
    Reading,
    /// The folder to open is not there now;
    /// it opens by itself when it is back.
    FolderAway,
    /// The drive of the folder to open has not answered yet.
    FolderNotAnswering,
    /// The system does not let the player read the folder to open.
    FolderDenied,
    /// A folder is at the saved path and nothing tells whether it is the saved one.
    FolderNotRecognized,
    /// Two mounted folders fit the saved one equally.
    FolderTwoFit,
}

/// Methods of `FirstRunState`.
impl FirstRunState {
    /// What:
    ///      `pub const ALL` lists the screens in declaration order.
    /// Why:
    ///      Tests walk every state,
    ///  and this list keeps that walk exhaustive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ALL: readonly FirstRunState[] = ["FOLDER_NO_AUDIO", "NO_FOLDER_OPEN", "READING", "FOLDER_AWAY", "FOLDER_NOT_ANSWERING", "FOLDER_DENIED", "FOLDER_NOT_RECOGNIZED", "FOLDER_TWO_FIT"];
    /// ```
    pub const ALL: [FirstRunState; 8] = [
        FirstRunState::FolderNoAudio,
        FirstRunState::NoFolderOpen,
        FirstRunState::Reading,
        FirstRunState::FolderAway,
        FirstRunState::FolderNotAnswering,
        FirstRunState::FolderDenied,
        FirstRunState::FolderNotRecognized,
        FirstRunState::FolderTwoFit,
    ];
}

/// What:
///      `pub struct FirstRunCopy` is the immutable copy for one first-run state.
/// Why:
///      The pane draws exactly these strings and this button,
///  and tests compare them directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstRunCopy = { title: string; body: string; primaryAction: string | null };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstRunCopy {
    /// Headline that names the source the state is about.
    pub title: String,
    /// Explanation of the open source and what the button does.
    pub body: String,
    /// Label of the one button,
    ///  or `None` when the folder opens by itself.
    pub primary_action: Option<&'static str>,
}

/// What:
///      `pub enum FirstRunError` is the failure of `first_run_copy`.
/// Why:
///      A headline without a folder name would be wrong,
///  so the folder state refuses to build one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FirstRunError extends Error { /* "The folder no-audio state needs a non-blank folder name." */ }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstRunError {
    /// The folder no-audio state received no folder name,
    ///  or one that is blank.
    BlankFolderName,
}

/// Display text for `FirstRunError`.
impl std::fmt::Display for FirstRunError {
    /// What:
    ///      `fmt` writes the message for a missing or blank folder name.
    /// Why:
    ///      Callers and the tests compare this exact text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string { return "The folder no-audio state needs a non-blank folder name."; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            Self::BlankFolderName => {
                formatter.write_str("The folder no-audio state needs a non-blank folder name.")
            }
        };
    }
}

/// Marks `FirstRunError` as a standard error.
impl std::error::Error for FirstRunError {}

/// What:
///      `pub fn first_run_copy` returns the copy for one first-run state.
/// Why:
///      One pure function owns every string,
///  so the pane and the tests read the same source.
///      `folder_name` is required only by the folder no-audio state,
///  and is ignored by the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstRunCopy(state: FirstRunState, folderName: string | null): FirstRunCopy { ... }
/// ```
///
/// # Errors
///
/// Returns `FirstRunError::BlankFolderName` when `state` is the folder no-audio state and
/// `folder_name` is absent or blank.
pub fn first_run_copy(
    state: FirstRunState,
    folder_name: Option<&str>,
) -> Result<FirstRunCopy, FirstRunError> {
    return match state {
        FirstRunState::FolderNoAudio => folder_no_audio_copy(folder_name),
        FirstRunState::NoFolderOpen => Ok(no_folder_open_copy()),
        FirstRunState::Reading => Ok(reading_copy()),
        FirstRunState::FolderAway => waited_for_copy(folder_name, true),
        FirstRunState::FolderNotAnswering => waited_for_copy(folder_name, false),
        FirstRunState::FolderDenied => denied_folder_copy(folder_name),
        FirstRunState::FolderNotRecognized => not_recognized_copy(folder_name),
        FirstRunState::FolderTwoFit => two_fit_copy(folder_name),
    };
}

/// What:
///      `fn reading_copy() -> FirstRunCopy`.
///  The copy for a folder that is still being read:
/// says the library is being looked through and that nothing is wrong.
/// Why:
///       While the folder walk runs the window used to say "No folder is open" (the polish review finding EM1).
/// The words follow Search's "Still looking through your library" (D69) and promise nothing the list does not yet do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readingCopy = (): FirstRunCopy => ({ title: "Reading your library", primaryAction: null });
/// ```
fn reading_copy() -> FirstRunCopy {
    return FirstRunCopy {
        title: "Reading your library".to_owned(),
        body: concat!(
            "Looking through your music for audio files. ",
            "A large library takes a little while, and the list appears here when it is done.",
        )
        .to_owned(),
        primary_action: None,
    };
}

/// What:
///      `fn no_folder_open_copy() -> FirstRunCopy`.
///  The desktop copy for a start with no folder open:
/// says so and offers `Open a folder`.
/// Why:
///       The desktop has no device library to open,
/// so the only way to start is to choose a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noFolderOpenCopy = (): FirstRunCopy => ({ title: "No folder is open", primaryAction: "Open a folder" });
/// ```
fn no_folder_open_copy() -> FirstRunCopy {
    return FirstRunCopy {
        title: "No folder is open".to_owned(),
        body: concat!(
            "Open a folder to start. The player lists the audio files in it and in its subfolders.",
        )
        .to_owned(),
        primary_action: Some(OPEN_FOLDER_LABEL),
    };
}

/// What:
/// `fn folder_no_audio_copy(folder_name: Option<&str>) -> Result<FirstRunCopy, FirstRunError>` is the copy for an open folder that holds no playable audio:
/// it names the folder and offers `Open a folder`.
/// Why:
/// The folder is open but the queue is empty,
/// so the pane must say why and how to leave;
/// a missing or blank name is refused,
/// because the headline would otherwise be empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderNoAudioCopy = (folderName: string | null): FirstRunCopy =>
///  ({ title: `No audio found in\n${nonBlank(folderName)}`, primaryAction: "Open a folder" });
/// ```
fn folder_no_audio_copy(folder_name: Option<&str>) -> Result<FirstRunCopy, FirstRunError> {
    let name = non_blank_folder_name(folder_name)?;
    return Ok(FirstRunCopy {
        // The name sits on its own line, so the headline wraps between "found in" and the name, never inside a name that
        // contains a hyphen (the polish review finding EM4).
        title: format!("No audio found in\n{name}"),
        body: concat!(
            "This folder and its subfolders have no audio files the player can play. ",
            "Open a different folder to try again.",
        )
        .to_owned(),
        primary_action: Some(OPEN_FOLDER_LABEL),
    });
}

/// What:
///      `non_blank_folder_name` returns the folder name when it is present and not blank.
/// Why:
///      A missing or blank name would print an empty headline,
///  so the function refuses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nonBlankFolderName(folderName: string | null): string {
///   if (folderName === null || folderName.trim() === "") throw new Error("Folder name is required");
///   return folderName;
/// }
/// ```
fn non_blank_folder_name(folder_name: Option<&str>) -> Result<&str, FirstRunError> {
    return match folder_name {
        Some(name) if !name.trim().is_empty() => Ok(name),
        _ => Err(FirstRunError::BlankFolderName),
    };
}

/// What:
///     `waited_for_copy` builds the words for a folder that is not open yet.
///     `Result` is either the copy or the error for a missing name,
///  and `?` passes that error on.
/// Why:
///     The person has to know which folder is missing and that nothing needs doing when it returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitedForCopy(folderName: string, answering: boolean): FirstRunCopy
/// ```
fn waited_for_copy(
    folder_name: Option<&str>,
    answering: bool,
) -> Result<FirstRunCopy, FirstRunError> {
    let name = non_blank_folder_name(folder_name)?;
    // What:     `format!` builds an owned `String` with the name put into it.
    // Why:      The first pair of sentences was approved by the owner as it stands.
    // In TS you'd write (pseudocode):
    // ```ts
    // const title = answering ? `The folder “${name}” is not there right now.` : ...;
    // ```
    let (title, body) = if answering {
        (
            format!("The folder “{name}” is not there right now."),
            "It opens by itself when its drive is back.",
        )
    } else {
        (
            format!("The folder “{name}” is not answering yet."),
            "It opens by itself when its drive answers.",
        )
    };
    // The folder opens by itself, so there is nothing to press (D150); the header still offers another folder.
    return Ok(FirstRunCopy {
        title,
        body: body.to_owned(),
        primary_action: None,
    });
}

/// What:
///     `denied_folder_copy` builds the words for a folder the system does not let the player read.
///     The words are proposed:
///     the owner has not decided them.
/// Why:
///     The person has to know which folder it is and that taking the denial back is enough.
///     The button stays,
///     because choosing a folder again is how macOS gives access to one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deniedFolderCopy(folderName: string): FirstRunCopy
/// ```
fn denied_folder_copy(folder_name: Option<&str>) -> Result<FirstRunCopy, FirstRunError> {
    let name = non_blank_folder_name(folder_name)?;
    return Ok(FirstRunCopy {
        title: format!("Your system does not let the player read “{name}”."),
        body: "It opens by itself once the player may read it.".to_owned(),
        primary_action: Some(OPEN_FOLDER_LABEL),
    });
}

/// What:
///     `not_recognized_copy` builds the words for a folder that cannot be told from another one.
///     The words are proposed:
///     the owner has not decided them.
/// Why:
///     Nothing opens it by itself,
///     so the person is asked to choose it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notRecognizedCopy(folderName: string): FirstRunCopy
/// ```
fn not_recognized_copy(folder_name: Option<&str>) -> Result<FirstRunCopy, FirstRunError> {
    let name = non_blank_folder_name(folder_name)?;
    return Ok(FirstRunCopy {
        title: format!("The player cannot tell whether this is your folder “{name}”."),
        body: "Open the folder again to use it.".to_owned(),
        primary_action: Some(OPEN_FOLDER_LABEL),
    });
}

/// What:
///     `two_fit_copy` builds the words for two mounted folders that fit the saved one.
///     The words are proposed:
///     the owner has not decided them.
/// Why:
///     The player guesses neither;
///     taking one drive away lets the other open by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function twoFitCopy(folderName: string): FirstRunCopy
/// ```
fn two_fit_copy(folder_name: Option<&str>) -> Result<FirstRunCopy, FirstRunError> {
    let name = non_blank_folder_name(folder_name)?;
    return Ok(FirstRunCopy {
        title: format!("Two drives hold a folder that looks like your “{name}”."),
        body: "Unplug one of them, and the other opens by itself.".to_owned(),
        primary_action: Some(OPEN_FOLDER_LABEL),
    });
}

/// Which state says why a folder is not opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const doubtOf = (twoFit: boolean) => twoFit ? 'FOLDER_TWO_FIT' : 'FOLDER_NOT_RECOGNIZED';
/// ```
#[must_use]
pub fn doubt_of(two_fit: bool) -> FirstRunState {
    if two_fit {
        return FirstRunState::FolderTwoFit;
    }
    return FirstRunState::FolderNotRecognized
}

/// Unit tests in `first_run_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "first_run_tests.rs"]
mod tests;
