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
use music_player::even_line_break::even_break;
/// Slint's reference-counted string.
use slint::SharedString;
/// Rust's interior-mutability cell,
/// for measuring through one borrowed context.
use std::cell::RefCell;

/// The context clone and the shaping helper shared with the deck labels.
use super::{
    existing_context_clone,
    layout_text,
};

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
    let mut borrowed = context.font_context().borrow_mut();
    // What:     `RefCell` lets the closure below change these through a shared borrow.
    // Why:      `even_break` takes a measuring function that is called again and again but cannot be handed `&mut`.
    // In TS you'd write (pseudocode):
    // ```ts
    // const fonts = borrowedContext;
    // ```
    let fonts: RefCell<&mut FontContext> = RefCell::new(&mut borrowed);
    let layouts = RefCell::new(parley::LayoutContext::new());
    // Width of one piece with its trailing space counted, so a space has a width of its own.
    let measure = |piece: &str| {
        return layout_text(
            &mut fonts.borrow_mut(),
            &mut layouts.borrow_mut(),
            piece,
            size,
            family.as_str(),
            parley::style::FontWeight::new(weight as f32),
            0.0,
        )
        .full_width();
    };
    let mut lines: Vec<String> = Vec::new();
    for paragraph in text.split('\n') {
        lines.push(even_break(paragraph, width.floor(), measure));
    }
    return lines.join("\n").into();
}
