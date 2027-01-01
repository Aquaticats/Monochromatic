//! The width of each folder name as the window will draw it.
//!
//! What:
//! `NameWidths` shapes a name with a copy of the window's own font context,
//! at the weight both states draw.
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
    /// Stands in for the fonts in the picker cost test,
    /// which counts allocations and does not measure glyph shapes.
    #[cfg(test)]
    lengths_only: bool,
}

#[cfg(test)]
std::thread_local! {
    /// Whether the next measurer made on this thread uses name lengths instead of the fonts.
    static LENGTHS_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Tells the next measurer made on this thread to estimate widths from name length instead of shaping the fonts.
/// What:
/// the picker cost test builds lists of ten thousand names and counts the allocations of the window's thread;
/// shaping every name took 44 seconds for 100,000 names in a debug test.
/// Why:
/// width measurement runs on the picker's own thread and is not part of what the cost test counts.
#[cfg(test)]
pub(crate) fn stand_in_widths_by_length() {
    LENGTHS_ONLY.with(|flag| flag.set(true));
}

/// The picker's names are measured with the window's fonts.
impl Measure for NameWidths {
    /// The width of `name`,
    /// rounded up to whole pixels as the window's layout does.
    fn width(
        &mut self,
        name: &str,
    ) -> f32 {
        #[cfg(test)]
        if self.lengths_only {
            // What: about half an em per character, the average of the window's proportional font.
            // Why:  the lines wrap as they do with the fonts, so a screen holds the same number of names at any size.
            return name.chars().count() as f32 * (self.size / 2.0);
        }
        let Some(fonts) = self.fonts.as_mut() else {
            return 0.0;
        };
        return layout_text(
            fonts,
            &mut self.layouts,
            name,
            self.size,
            parley::style::FontWeight::NORMAL,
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
        let fonts: Option<parley::FontContext> = match with_existing_context(SlintContext::clone) {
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
            #[cfg(test)]
            lengths_only: LENGTHS_ONLY.with(std::cell::Cell::get),
        };
    }
}
