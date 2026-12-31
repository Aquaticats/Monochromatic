//! Measures File details text with the font context Slint draws it in.

/// Imports the Slint context reachable without creating a platform.
use i_slint_core::context::with_existing_context;
/// Imports Slint's shared Parley context and style types.
use i_slint_core::textlayout::sharedparley::parley;
/// Imports the component handle that reaches the window size.
use slint::ComponentHandle;

/// Imports the dialog row builder.
use super::cells::{
    dialog_rows,
    FactMeasure,
};
/// Imports the window and Slint row type.
use crate::{
    AppWindow,
    FileFact,
};

/// The body text size of the dialog,
/// matching `Theme.body-medium` in `ui/theme.slint`.
const BODY_PX: f32 = 14.0;
/// The dialog's font family,
/// matching `default-font-family` of the window.
const FONT_FAMILY: &str = "Inter Variable";

/// Clones the current Slint context so `with_existing_context` can return it.
fn clone_context(
    context: &i_slint_core::context::SlintContext
) -> i_slint_core::context::SlintContext {
    return context.clone();
}

/// Width measured through Slint's Parley context.
struct SlintFactMeasure<'a> {
    /// Borrowed Slint font context.
    font_context: &'a mut parley::FontContext,
    /// Scratch space reused for every text.
    layout_context: &'a mut parley::LayoutContext<()>,
}

/// Implements the dialog's measure with Slint's own shaping.
impl FactMeasure for SlintFactMeasure<'_> {
    /// Shapes one line and rounds its width up to a whole pixel.
    fn width(
        &mut self,
        text: &str,
        bold: bool,
    ) -> f32 {
        let weight = parley::style::FontWeight::new(if bold { 600.0 } else { 400.0 });
        // Measure in the size Slint draws at the current system text scale, so columns follow the text.
        let body_px: f32 = crate::ui_text_scale::scaled_px_at_factor(BODY_PX);
        return crate::ui_deck_labels::layout_text(
            self.font_context,
            self.layout_context,
            text,
            body_px,
            FONT_FAMILY,
            weight,
            0.0,
        )
        .full_width()
        .ceil();
    }
}

/// A measurer used only when no Slint platform exists.
struct FallbackMeasure;

/// Gives a bounded estimate without a font context.
impl FactMeasure for FallbackMeasure {
    /// Estimates width from characters at a fixed body-size share.
    fn width(
        &mut self,
        text: &str,
        _bold: bool,
    ) -> f32 {
        return text.chars().count() as f32 * 8.0;
    }
}

/// Builds the dialog rows at the window's current logical width,
/// measuring with Slint's shared font context.
pub(super) fn rows_for_window(
    window: &AppWindow,
    name: &str,
    folder: &str,
    reading: bool,
    groups: Vec<monochromatic_audio_file_facts::FactGroup>,
) -> (usize, f32, Vec<FileFact>) {
    let logical_width = window.window().size().width as f32 / window.window().scale_factor();
    let card_width = (logical_width - 32.0).min(840.0).max(0.0);
    let list_width = (card_width - 48.0).max(0.0);
    let context_result = with_existing_context(clone_context);
    let Ok(context) = context_result else {
        return dialog_rows(
            name,
            folder,
            reading,
            groups,
            list_width,
            &mut FallbackMeasure,
        );
    };
    let mut font_guard = context.font_context().borrow_mut();
    let mut layout_context = parley::LayoutContext::new();
    let mut measure = SlintFactMeasure {
        font_context: &mut font_guard.inner,
        layout_context: &mut layout_context,
    };
    return dialog_rows(name, folder, reading, groups, list_width, &mut measure);
}
