//! What:
//!     Remembers the size of the window and where it was,
//!     from one start to the next.
//! Why:
//!     A person who gave the window its place on a screen should not have to do that every day.
//!     It is no setting:
//!     nobody writes it by hand,
//!     so it has a file of its own in the folder for such notes
//!     (`$XDG_STATE_HOME`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class WindowPlace { apply(window: Window): void; look(window: Window): void }
//! ```

/// The folders of a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderOfThisPerson } from './settings_file.ts';
/// ```
use crate::settings_file::folder_of_this_person;
/// What:
///     `Deserialize` and `Serialize` turn text into a value and back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `JSON.parse` and `JSON.stringify`.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `Window` is the window of any program made with Slint.
///     A logical size counts in dots of the page and a physical one in dots of the screen.
///     `WinitWindowAccessor` hands out the window of the library below Slint.
/// Why:
///     Only that library says whether a place can be known at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `window.outerWidth`, `window.screenX`, `window.moveTo`.
/// ```
use slint::{
    LogicalSize,
    PhysicalPosition,
    PhysicalSize,
    Window,
    winit_030::{
        WinitWindowAccessor,
        winit,
    },
};
/// What:
///     `PathBuf` is a path that this program owns and `Path` one that it only looks at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The note in the person's folder for such notes.
const PLACE: &str = "monochromatic-dev/system-monitor/window.toml";

/// What:
///     What is remembered.
///     `default` lets every part be missing in the file.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
struct Note {
    /// The width in dots of the page,
    /// when the window is neither maximized nor full screen.
    width: f32,
    /// The height,
    /// likewise.
    height: f32,
    /// Whether it fills the screen beside the panels.
    maximized: bool,
    /// Whether it fills the whole screen.
    fullscreen: bool,
    /// Where its left edge is,
    /// in dots of the screen,
    /// or nothing when the desktop does not tell.
    x: Option<i32>,
    /// Where its upper edge is.
    y: Option<i32>,
}

/// The note and where it is kept.
#[derive(Debug, Default)]
pub struct WindowPlace {
    /// The file,
    /// or `None` for a person without a home folder.
    file: Option<PathBuf>,
    /// What is in it.
    note: Note,
}

/// What:
///     What the note says after a look at a window.
///     `now` is the window's present state.
/// Why:
///     A maximized window has the size of the screen.
///     The size from before stays in the note,
///     so the window has it again once it is made smaller.
fn note_after(
    before: &Note,
    now: Note,
) -> Note {
    if now.maximized || now.fullscreen {
        return Note {
            maximized: now.maximized,
            fullscreen: now.fullscreen,
            ..before.clone()
        };
    }
    // A window that is just opening or closing has no size.
    if now.width <= 0.0 || now.height <= 0.0 {
        return before.clone();
    }
    return now;
}

/// How large a window is,
/// and where it stands if the desktop says so.
fn size_and_place(shown: &winit::window::Window) -> (PhysicalSize, Option<PhysicalPosition>) {
    let size = shown.inner_size();
    let mut place: Option<PhysicalPosition> = None;
    // It is an error where the desktop keeps the place to itself.
    if let Ok(known) = shown.outer_position() {
        place = Some(PhysicalPosition::new(known.x, known.y));
    }
    return (PhysicalSize::new(size.width, size.height), place);
}

/// Writes a file and makes its folder when there is none.
fn write_with_its_folder(
    file: &Path,
    text: &str,
) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        // `?` ends the function with the error.
        std::fs::create_dir_all(folder)?;
    }
    return std::fs::write(file, text);
}

/// The methods of the place.
impl WindowPlace {
    /// The note of the person who started the program.
    /// One that cannot be read counts as none.
    pub fn of_this_person() -> Self {
        let Some(folder) = folder_of_this_person("XDG_STATE_HOME", ".local/state") else {
            return Self::default();
        };
        return Self::in_file(folder.join(PLACE));
    }

    /// The note in this file.
    fn in_file(file: PathBuf) -> Self {
        let mut note: Note = Note::default();
        if let Ok(text) = std::fs::read_to_string(&file) {
            match toml_edit::de::from_str(&text) {
                Ok(read) => note = read,
                Err(error) => {
                    tracing::debug!(%error, "the note about the window could not be read");
                }
            }
        }
        return Self {
            file: Some(file),
            note,
        };
    }

    /// What:
    ///     Gives a window that is not shown yet the size and the place of the note.
    ///     On Wayland a program cannot say where its window goes,
    ///     and the desktop ignores that part.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// apply(window: Window): void
    /// ```
    pub fn apply(
        &self,
        window: &Window,
    ) {
        if self.note.width > 0.0 && self.note.height > 0.0 {
            window.set_size(LogicalSize::new(self.note.width, self.note.height));
        }
        if let (Some(x), Some(y)) = (self.note.x, self.note.y) {
            window.set_position(PhysicalPosition::new(x, y));
        }
        if self.note.maximized {
            window.set_maximized(true);
        }
        if self.note.fullscreen {
            window.set_fullscreen(true);
        }
    }

    /// What:
    ///     Looks where a window is,
    ///     and writes it down when that changed.
    ///     It is called every second and once more before the window closes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// look(window: Window): void
    /// ```
    pub fn look(
        &mut self,
        window: &Window,
    ) {
        // Before it is on the screen a window has only the least size it can have.
        let Some((dots, place)) = window.with_winit_window(size_and_place) else {
            return;
        };
        let size: LogicalSize = dots.to_logical(window.scale_factor());
        let (mut x, mut y): (Option<i32>, Option<i32>) = (None, None);
        if let Some(known) = place {
            x = Some(known.x);
            y = Some(known.y);
        }
        let note: Note = note_after(
            &self.note,
            Note {
                width: size.width,
                height: size.height,
                maximized: window.is_maximized(),
                fullscreen: window.is_fullscreen(),
                x,
                y,
            },
        );
        if note == self.note {
            return;
        }
        self.note = note;
        self.write();
    }

    /// What:
    ///     Writes the note.
    /// Why:
    ///     It is written without the care the settings get:
    ///     a note that is lost in a power cut costs one move of the window.
    fn write(&self) {
        let Some(file) = &self.file else {
            return;
        };
        let text: String = match toml_edit::ser::to_string(&self.note) {
            Ok(text) => text,
            Err(error) => {
                tracing::debug!(%error, "the note about the window has no text");
                return;
            }
        };
        if let Err(error) = write_with_its_folder(file, &text) {
            tracing::debug!(%error, "the note about the window could not be written");
        }
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "window_place_tests.rs"]
mod tests;
