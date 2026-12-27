//! What:
//!     The controls of `window_place.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('WindowPlace', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './window_place.ts';
/// ```
use super::*;

/// A window of this size that fills no screen.
fn window(
    width: f32,
    height: f32,
) -> Note {
    return Note {
        width,
        height,
        x: Some(-40),
        y: Some(12),
        ..Note::default()
    };
}

/// A window that fills the screen goes back to the size it had before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a maximized window keeps its own size in mind', () => ...);
/// ```
#[test]
fn a_maximized_window_keeps_its_own_size_in_mind() {
    let before: Note = window(900.0, 700.0);
    let maximized: Note = note_after(
        &before,
        Note {
            maximized: true,
            ..window(2_560.0, 1_440.0)
        },
    );
    assert_eq!(
        maximized,
        Note {
            maximized: true,
            ..before.clone()
        }
    );
    assert_eq!(note_after(&maximized, before.clone()), before);
}

/// While it opens or closes a window has no size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a window without a size changes nothing', () => ...);
/// ```
#[test]
fn a_window_without_a_size_changes_nothing() {
    let before: Note = window(900.0, 700.0);
    assert_eq!(note_after(&before, Note::default()), before);
}

/// What is written can be read again,
/// and a file that makes no sense counts as none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a note can be read again', () => ...);
/// ```
#[test]
fn a_note_can_be_read_again() {
    let folder: tempfile::TempDir =
        tempfile::TempDir::new_in(concat!(env!("CARGO_MANIFEST_DIR"), "/target"))
            .expect("a folder");
    let file: PathBuf = folder.path().join("not/there/yet/window.toml");
    let mut place: WindowPlace = WindowPlace::in_file(file.clone());
    assert_eq!(place.note, Note::default());
    place.note = window(900.0, 700.0);
    place.write();
    assert_eq!(WindowPlace::in_file(file.clone()).note, place.note);
    // Version 0.2.0 noted a window without a title bar too, and the next one opened like that.
    std::fs::write(&file, "maximized = true\nfullscreen = true\n").expect("a file");
    let old: Note = WindowPlace::in_file(file.clone()).note;
    assert_eq!(
        old,
        Note {
            maximized: true,
            ..Note::default()
        }
    );
    std::fs::write(&file, "width = \"wide\"").expect("a file");
    assert_eq!(WindowPlace::in_file(file).note, Note::default());
}
