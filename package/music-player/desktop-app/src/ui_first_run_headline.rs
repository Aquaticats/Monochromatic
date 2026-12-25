//! Measure the headline of a player without tracks with the font context Slint draws it in,
//! and break it evenly.
//! Room and size cross the Slint boundary in physical pixels,
//! as for the deck's heading (`ui_deck_heading.rs`).

/// Slint's existing Parley context,
/// so the widths come from the font that is drawn.
use i_slint_core::context::with_existing_context;
/// Slint's shared Parley types.
use i_slint_core::textlayout::sharedparley::{
    FontContext,
    parley,
};
/// The pure break rule,
/// given widths.
use paired_text::{
    LineMeasure,
    break_evenly_or_leave_unchanged,
};
/// Slint's reference-counted string.
use slint::SharedString;

/// The context clone and the shaping helper shared with the deck labels.
use super::{
    existing_context_clone,
    layout_text,
};

/// What:
///      `struct HeadlineWidth<'a>` holds what shaping one headline needs;
///      `'a` says the borrows end with the call.
/// Why:
///      The break rule asks for many widths in one font,
///      size and weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeadlineWidth implements LineMeasure { constructor(fonts, size, weight, family) {} }
/// ```
struct HeadlineWidth<'a> {
    /// Slint's font context.
    fonts: &'a mut FontContext,
    /// Shaping cache reused between pieces.
    layouts: parley::LayoutContext<()>,
    /// Font size in physical pixels.
    size: f32,
    /// Weight the headline is drawn with.
    weight: parley::style::FontWeight,
    /// Family the headline is drawn with.
    family: &'a str,
}

/// Shapes each piece as Slint will draw it.
impl LineMeasure for HeadlineWidth<'_> {
    /// Width of the line Slint would draw,
    /// trailing space included,
    /// so a space has a width of its own.
    fn width_with_trailing_spaces(
        &mut self,
        text: &str,
    ) -> f32 {
        return layout_text(
            &mut self.fonts.inner,
            &mut self.layouts,
            text,
            self.size,
            self.family,
            self.weight,
            0.0,
        )
        .full_width();
    }
}

/// What:
///      `pub(super) fn even_headline` returns `text` with its lines broken evenly in `width`.
///      `SharedString` is Slint's cheaply cloned string.
/// Why:
///      Each written line (the folder name stands on its own) is broken by itself.
///      Slint calls this from a pure binding,
///      so it runs again only when the text,
///      the room or the size changes,
///      never per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evenHeadline(text: string, width: number, size: number, weight: number, family: string): string;
/// ```
pub(super) fn even_headline(
    text: SharedString,
    width: f32,
    size: f32,
    weight: i32,
    family: SharedString,
) -> SharedString {
    let Ok(context) = with_existing_context(existing_context_clone) else {
        return text;
    };
    let mut measure = HeadlineWidth {
        fonts: &mut context.font_context().borrow_mut(),
        layouts: parley::LayoutContext::new(),
        size,
        weight: parley::style::FontWeight::new(weight as f32),
        family: family.as_str(),
    };
    let mut lines: Vec<String> = Vec::new();
    for paragraph in text.split('\n') {
        lines.push(break_evenly_or_leave_unchanged(
            paragraph,
            width.floor(),
            &mut measure,
        ));
    }
    return lines.join("\n").into();
}
