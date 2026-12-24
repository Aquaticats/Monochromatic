//! The width of each folder name as the window will draw it.
//!
//! What:
//! `NameWidths` shapes a name with a copy of the window's own font context,
//! at the heavier weight of the selected name.
//! Why:
//! lines are broken before any name is built,
//! so the widths come from here and not from the built texts,
//! and a copy of the context can go to another thread.

/// Reaches the font context Slint draws with.
use i_slint_core::context::{
    SlintContext,
    with_existing_context,
};
/// The text layout library Slint draws with.
use i_slint_core::textlayout::sharedparley::parley;

/// What the list is measured through.
use super::data::Measure;
/// Shapes one unwrapped line as Slint does.
use crate::ui_deck_labels::layout_text;

/// The family the window draws with (`default-font-family` in `app_window.slint`).
const FONT_FAMILY: &str = "Inter Variable";

/// What measuring needs,
/// owned so it can move to another thread.
pub(crate) struct NameWidths {
    /// A copy of the window's fonts;
    /// `None` without a platform.
    fonts: Option<parley::FontContext>,
    /// Scratch space of the shaping.
    layouts: parley::LayoutContext<()>,
    /// Size of a folder name in logical pixels.
    size: f32,
}

/// The context handle,
/// cloned so it outlives the callback that lends it.
fn context_clone(context: &SlintContext) -> SlintContext {
    return context.clone();
}

/// The picker's names are measured with the window's fonts.
impl Measure for NameWidths {
    /// The width of `name`,
    /// rounded up to whole pixels as the window's layout does.
    fn width(
        &mut self,
        name: &str,
    ) -> f32 {
        let Some(fonts) = self.fonts.as_mut() else {
            return 0.0;
        };
        return layout_text(
            fonts,
            &mut self.layouts,
            name,
            self.size,
            FONT_FAMILY,
            parley::style::FontWeight::MEDIUM,
            0.0,
        )
        .full_width()
        .ceil();
    }
}

/// Making the measurer.
impl NameWidths {
    /// Copies the window's fonts for names of `size` pixels;
    /// must run on the window's thread.
    pub(crate) fn new(size: f32) -> Self {
        let fonts: Option<parley::FontContext> = match with_existing_context(context_clone) {
            Ok(context) => Some(context.font_context().borrow().inner.clone()),
            Err(error) => {
                tracing::warn!(%error, "no font context, so folder names are measured as the narrowest row");
                None
            }
        };
        return Self {
            fonts,
            layouts: parley::LayoutContext::new(),
            size,
        };
    }
}
