//! Shared test fixtures for the desktop template tests.
//!
//! What:
//! the editor typing helpers live here,
//! and the sample tracks come from the shared `row_templates` crate so both
//! apps' tests use one source of track values.
//! Why:
//! the template language and its sample tracks moved to the shared crate;
//! the desktop keeps only the helpers built on its editor state.

/// What:
///  imports the edit record the typing helper builds.
/// Why:
///  The fixtures type text through the real state API.
use crate::template_editor::TemplateEditorEdit;
/// What:
///  imports the editor state the fixtures build.
/// Why:
///  The editor tests start from it.
use crate::template_editor_state::TemplateEditorState;
/// What:
///  imports the UTF-16 length helper.
/// Why:
///  `typed` places the caret at the end of the text.
use row_templates::template_format::utf16_length;

/// What:
///  re-exports the shared sample tracks and their library from the row-templates crate.
/// Why:
///  each expected editor line keeps one source of track values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { analysed, bare, barePlaying, burningAquamarine, anotherXronixle, library, playing, waiting } from "row-templates";
/// ```
pub use row_templates::template_fixtures::{
    analysed,
    another_xronixle,
    bare,
    bare_playing,
    burning_aquamarine,
    library,
    waiting,
};

/// What:
///  `pub fn typed(state: &TemplateEditorState, text: &str) -> TemplateEditorState` types a whole text with the caret at its end.
/// Why:
///  Most editor cases only need the text replaced,
///  so one call keeps them short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const typed = (state, text) => state.withEdit({ text, selectionStart: text.length, selectionEnd: text.length });
/// ```
pub fn typed(
    state: &TemplateEditorState,
    text: &str,
) -> TemplateEditorState {
    let length = utf16_length(text);
    return edit_at(state, text, length, length);
}

/// What:
///  `pub fn edit_at(state: &TemplateEditorState, text: &str, start: usize, end: usize) -> TemplateEditorState` sets a text and a selection.
/// Why:
///  Insertion and help cases start from a specific caret or selection,
///  and this builds that start point in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// state.withEdit({ text, selectionStart: start, selectionEnd: end });
/// ```
pub fn edit_at(
    state: &TemplateEditorState,
    text: &str,
    start: usize,
    end: usize,
) -> TemplateEditorState {
    return state.with_edit(TemplateEditorEdit {
        text: text.to_string(),
        selection_start: start,
        selection_end: end,
    });
}
