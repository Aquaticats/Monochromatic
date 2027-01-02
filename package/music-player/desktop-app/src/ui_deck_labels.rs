//! Measuring the deck title and Shuffle label with the font context Slint draws them in.
//!
//! What:
//! `wire_deck_labels` installs the pure `DeckLabels.split-shuffle-label` callback;
//! `split_shuffle_label` measures the label's parts through the window's Slint font context;
//! `fit_shuffle_label_with` chooses the balanced head and tail of a folder name around D1's middle ellipsis;
//! `fit_middle_with` answers the same cut for a name with no prefix,
//! as the header titles draw it (D226).
//! Why:
//! D1 cuts the folder name only when the whole `Shuffle <name>` label does not fit its segment,
//! keeps the `Shuffle` prefix complete,
//! and ends the name with as much text as the room allows;
//! issue 6942 showed a fixed three-cluster tail leaving a long head and a short tail,
//! so the cut must measure the same glyphs Slint draws and balance the two ends as drawn.

/// What:
///      `use std::borrow::Cow;` brings the copy-on-write string slice that a parley font-family list takes.
/// Why:
///      The list borrows the label's family for the shaping call,
///  so no heap copy of the family names is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS strings are passed by reference; no Cow wrapper is needed.
/// ```
use std::borrow::Cow;

/// What:
///      `use i_slint_core::context::{SlintContext, with_existing_context};` reaches the current Slint context without creating a platform.
/// Why:
///      The label width must come from the same font context Slint uses to draw the Shuffle label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SlintContext, withExistingContext } from "i_slint_core/context";
/// ```
use i_slint_core::context::{
    SlintContext,
    with_existing_context,
};

/// What:
///      `use i_slint_core::textlayout::sharedparley::{FontContext, fontique, parley};` brings Slint's shared parley font context and types.
/// Why:
///      Slint's drawn widths are computed by parley with the registered fonts,
///  so measuring the same way makes `ceil` widths match the drawn Text boxes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FontContext, fontique, parley } from "i_slint_core/textlayout/sharedparley";
/// ```
use i_slint_core::textlayout::sharedparley::{
    FontContext,
    fontique,
    parley,
};

/// What:
///      `use search_core::non_spacing_mark::cluster_starts;` brings the cluster boundary list of a folder name.
/// Why:
///      A middle cut may fall only between clusters,
///  so a letter stays with its accent and an emoji stays with its joiner sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clusterStarts } from "search_core/non_spacing_mark";
/// ```
use search_core::non_spacing_mark::cluster_starts;

/// What:
///      `use slint::SharedString;` brings the generated callback's reference-counted string type.
/// Why:
///      `ShuffleSplit` carries strings across the Slint callback boundary in `SharedString` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Slint strings cross the boundary as shared string handles.
/// ```
use slint::SharedString;

/// What:
///      `use crate::DeckLabels;` brings the exported global whose callback splits the label.
/// Why:
///      `wire_deck_labels` installs the callback on that global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeckLabels } from "./main";
/// ```
use crate::DeckLabels;

/// What:
///      `use crate::ShuffleSplit;` brings the generated struct the pure callback returns.
/// Why:
///      The split function answers the window with the head,
///  the tail and whether the label was cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShuffleSplit } from "./main";
/// ```
use crate::ShuffleSplit;

/// The family the window draws with (`default-font-family` in `app_window.slint`).
const FONT_FAMILY: &str = "Roboto Flex";

/// What:
/// `FragmentMeasure` reports the drawn width of one label fragment in whole logical pixels.
/// Why:
/// the balance search only asks for widths,
/// so a trait lets the app measure with Slint's font context while unit tests pass fixed per-character widths.
trait FragmentMeasure {
    /// What:
    /// `measure` returns the rounded-up drawn width of `fragment`.
    /// Why:
    /// every fragment width the split compares must match the whole-pixel width Slint gives a no-wrap Text.
    fn measure(
        &mut self,
        fragment: &str,
    ) -> f32;
}

/// What:
/// `SlintFragmentMeasure` shapes fragments with the window's Slint parley font context and the label's font settings.
/// Why:
/// the split must measure the exact family,
/// weight and size Slint draws,
/// so its chosen cut fits the drawn Text boxes.
struct SlintFragmentMeasure<'a> {
    /// Shared parley font context borrowed from the Slint window context.
    font_context: &'a mut FontContext,
    /// Reusable parley layout scratch space for all fragment shapes of one split.
    layout_context: &'a mut parley::LayoutContext<()>,
    /// Label font size in logical pixels,
    /// already multiplied by the deck text scale.
    font_size: f32,
    /// Weight the fragments are drawn in.
    /// Why:
    /// the Shuffle label is medium,
    /// while a header title may be regular,
    /// and each text must measure in its own drawn weight.
    font_weight: parley::style::FontWeight,
}

/// What:
/// `FragmentMeasure` for the real Slint font context.
/// Why:
/// the split callback passes this measurer to `fit_shuffle_label_with` without any closure.
impl FragmentMeasure for SlintFragmentMeasure<'_> {
    /// What:
    /// `measure` rounds the shaped width up to a whole pixel like Slint’s preferred width.
    /// Why:
    /// every width the split uses comes from the same context that draws the label.
    fn measure(
        &mut self,
        fragment: &str,
    ) -> f32 {
        return layout_text(
            &mut self.font_context.inner,
            self.layout_context,
            fragment,
            self.font_size,
            self.font_weight,
            0.0,
        )
        .full_width()
        .ceil();
    }
}

/// What:
///     `fn first_character_callback(name: SharedString) -> SharedString` takes Slint's own string type (`SharedString`,
///     not Rust's `String`) and returns one:
///     `.as_str()` borrows the text and `SharedString::from` copies the result.
/// Why:
///     The round button asks for the first character of the album and of the track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// labels.firstCharacter = (name) => firstCharacter(name);
/// ```
fn first_character_callback(name: SharedString) -> SharedString {
    return SharedString::from(first_character::first_character(name.as_str()));
}

/// What:
/// `wire_deck_labels` installs the Shuffle-label split callback on `labels`.
/// Why:
/// the app window,
/// the window tests and the deck geometry window all ask the same global callback,
/// so each window gets the measuring implementation once in its Rust setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wireDeckLabels(labels: DeckLabels): void {
///   labels.onSplitShuffleLabel(splitShuffleLabelCallback);
/// }
/// ```
pub(crate) fn wire_deck_labels(labels: DeckLabels<'_>) {
    labels.on_split_shuffle_label(split_shuffle_label_callback);
    labels.on_fit_middle(fit_middle_callback);
    labels.on_heading(heading::heading);
    labels.on_even_headline(headline::even_headline);
    labels.on_first_character(first_character_callback);
}

/// The heading adapter lays out the title and folder names through Slint's shared Parley context.
#[path = "ui_deck_heading.rs"]
mod heading;

/// The even break of the headline a player without tracks shows,
/// measured the same way.
#[path = "ui_first_run_headline.rs"]
mod headline;

/// The first character of a name,
/// which the round button that stands for the deck shows (D162).
#[path = "first_character.rs"]
mod first_character;

/// What:
/// `split_shuffle_label_callback` adapts the generated Slint callback types to `split_shuffle_label`.
/// Why:
/// a named function satisfies the callback type without a closure,
/// and the generated global keeps the function pointer past the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitShuffleLabelCallback(folder: string, prefix: string, labelWidth: number,
///   fontSize: number, fontFamily: string): ShuffleSplit {
///   return splitShuffleLabel(folder, prefix, labelWidth, fontSize, fontFamily);
/// }
/// ```
fn split_shuffle_label_callback(
    folder_name: SharedString,
    prefix: SharedString,
    label_width: f32,
    font_size: f32,
) -> ShuffleSplit {
    return split_shuffle_label(
        folder_name.as_str(),
        prefix.as_str(),
        label_width,
        font_size,
    );
}

/// What:
/// `split_shuffle_label` measures `folder_name` in the current Slint font context and returns the part to draw around D1's middle ellipsis.
/// Why:
/// the window's callbacks run on the Slint UI thread inside the window's context,
/// so borrowing that context's font collection makes the measured widths match the drawn Text boxes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitShuffleLabel(folder: string, prefix: string, labelWidth: number,
///   fontSize: number): ShuffleSplit { ... }
/// ```
fn split_shuffle_label(
    folder_name: &str,
    prefix: &str,
    label_width: f32,
    font_size: f32,
) -> ShuffleSplit {
    // What:
    // `context` is a clone of this thread's Slint context;
    // `with_existing_context` returns `Err` only when no platform exists.
    // Why:
    // most windows in the app and the window tests have a platform already,
    // while a preview without one falls back to the whole name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = withExistingContext((context) => context.clone());
    // ```
    let context = match with_existing_context(SlintContext::clone) {
        Ok(context) => context,
        Err(_) => {
            return ShuffleSplit {
                head: SharedString::from(folder_name),
                tail: SharedString::from(""),
                cut: false,
            };
        }
    };
    // What:
    // `font_context_guard` is a mutable borrow of the shared parley font context for the duration of the measurements.
    // Why:
    // parley needs `&mut FontContext` to resolve fonts and shape text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fontContext = context.fontContext.borrowMut();
    // ```
    let mut font_context_guard = context.font_context().borrow_mut();
    // What:
    // `layout_context` is parley scratch space shared by every fragment shaped for this split.
    // Why:
    // reusing one layout context across the prefix,
    // head and tail candidates avoids reallocating parley state for each fragment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layoutContext = new ParleyLayoutContext();
    // ```
    let mut layout_context = parley::LayoutContext::new();
    // What:
    // `measure` is the fragment measurer that carries the borrowed font context,
    // layout context and label font settings into the pure fit search.
    // Why:
    // a struct satisfies the trait without a closure,
    // and every candidate is shaped with the label's font size and family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measure = {
    //   fontContext,
    //   layoutContext,
    //   fontSize,
    //   fontFamily,
    //   measure(fragment: string): number { return measureText(...); },
    // };
    // ```
    let mut measure = SlintFragmentMeasure {
        font_context: &mut font_context_guard,
        layout_context: &mut layout_context,
        font_size,
        font_weight: parley::style::FontWeight::MEDIUM,
    };
    // What:
    // `(head, tail, cut)` is the pure search's decision for the label's room.
    // Why:
    // the search owns the fit,
    // balance and cluster-boundary rules,
    // while this function only supplies the drawn font measurements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [head, tail, cut] = fitShuffleLabelWith(folderName, prefix, labelWidth, measure);
    // ```
    let (head, tail, cut) = fit_shuffle_label_with(folder_name, prefix, label_width, &mut measure);
    // What:
    // `ShuffleSplit` carries the chosen strings and cut flag back across the Slint callback boundary.
    // Why:
    // the markup draws the head,
    // explicit ellipsis and tail from these values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { head: sharedString(head), tail: sharedString(tail), cut };
    // ```
    return ShuffleSplit {
        head: SharedString::from(head),
        tail: SharedString::from(tail),
        cut,
    };
}

/// What:
/// `fit_middle_callback` adapts the generated Slint callback types to `fit_middle_with`.
/// Why:
/// the header titles ask for the name as drawn,
/// with the middle ellipsis already in it,
/// so one pure callback answers whole or cut without the markup assembling parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fitMiddleCallback(name: string, width: number, fontSize: number, weight: number): string {
///   return fitMiddleWith(name, width, measureIn(weight, fontSize));
/// }
/// ```
fn fit_middle_callback(
    name: SharedString,
    width: f32,
    font_size: f32,
    weight: i32,
) -> SharedString {
    // What:
    // `context` is this thread's Slint context;
    // `with_existing_context` returns `Err` only when no platform exists.
    // Why:
    // without a context no font can measure,
    // so the whole name is returned and the title elides its end instead (the even-headline pattern).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = tryWithExistingContext(() => cloneContext());
    // if (!context) return name;
    // ```
    let Ok(context) = with_existing_context(SlintContext::clone) else {
        return name;
    };
    // What:
    // `font_context_guard` is a mutable borrow of the shared parley font context for the measurements.
    // Why:
    // parley needs `&mut FontContext` to resolve fonts and shape text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fontContext = context.fontContext.borrowMut();
    // ```
    let mut font_context_guard = context.font_context().borrow_mut();
    // What:
    // `layout_context` is parley scratch space shared by every fragment shaped for this cut.
    // Why:
    // reusing one layout context across the candidates avoids reallocating parley state for each fragment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layoutContext = new ParleyLayoutContext();
    // ```
    let mut layout_context = parley::LayoutContext::new();
    // What:
    // `measure` carries the borrowed font context and the drawn size and weight into the pure search.
    // Why:
    // the title may be regular or medium,
    // and only its own drawn weight measures the name it will show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measure = { fontContext, layoutContext, fontSize, fontWeight };
    // ```
    let mut measure = SlintFragmentMeasure {
        font_context: &mut font_context_guard,
        layout_context: &mut layout_context,
        font_size,
        // What:
        // `FontWeight::new(weight as f32)` turns Slint's whole-number weight into parley's float weight.
        // Why:
        // parley's weight type is a float,
        // and the markup passes the same numbers it sets on the drawn text (400 or 500).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fontWeight = weight;
        // ```
        font_weight: parley::style::FontWeight::new(weight as f32),
    };
    // What:
    // `drawn` is the name as the header draws it:
    // whole when it fits,
    // else head, ellipsis and tail.
    // Why:
    // the pure search owns the fit and balance,
    // while this function only supplies the drawn font measurements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const drawn = fitMiddleWith(name, width, measure);
    // return sharedString(drawn);
    // ```
    let drawn = fit_middle_with(name.as_str(), width, &mut measure);
    return SharedString::from(drawn);
}

/// What:
/// `fit_middle_with` decides whether `name` fits in `width`,
/// or cuts it in the middle around an ellipsis with both ends balanced.
/// Why:
/// a header title has no prefix to keep whole,
/// so the Shuffle search runs with an empty prefix
/// and the ellipsis is joined here for the one drawn text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fitMiddleWith(name: string, width: number, measure): string {
///   const [head, tail, cut] = fitShuffleLabelWith(name, "", width, measure);
///   return cut ? head + "…" + tail : name;
/// }
/// ```
fn fit_middle_with(
    name: &str,
    width: f32,
    measure: &mut dyn FragmentMeasure,
) -> String {
    // What:
    // an empty name needs no cut and no ellipsis.
    // Why:
    // a header with no folder named draws nothing there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (name === "") return "";
    // ```
    if name.is_empty() {
        return String::new();
    }
    // What:
    // `(head, tail, cut)` is the Shuffle search's decision with no prefix to keep whole.
    // Why:
    // the fit, balance and cluster-boundary rules are the same cut D1 already proves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [head, tail, cut] = fitShuffleLabelWith(name, "", width, measure);
    // ```
    let (head, tail, cut) = fit_shuffle_label_with(name, "", width, measure);
    // What:
    // a name that fits is returned whole.
    // Why:
    // a title must never lose letters or gain an ellipsis when its room already holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!cut) return name;
    // ```
    if !cut {
        return name.to_owned();
    }
    // What:
    // `drawn` joins the head, the middle ellipsis and the tail into the one text the header draws.
    // Why:
    // the reader sees the name's end,
    // which distinguishes folders that share a long start (D226).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return head + "…" + tail;
    // ```
    let mut drawn = head;
    drawn.push('…');
    drawn.push_str(&tail);
    return drawn;
}

/// What:
/// `layout_text` shapes `text` as one unwrapped line in the window's family,
/// size,
/// weight and letter spacing,
/// with the optical size of that drawn size.
/// Why:
/// label measurement needs the same single-line shaping Slint draws,
/// so the width it reads matches what appears on screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutText(fontContext: FontContext, layoutContext: LayoutContext, text: string, fontSize: number,
///   weight: FontWeight, spacing: number): Layout { ... }
/// ```
pub(crate) fn layout_text(
    font_context: &mut parley::FontContext,
    layout_context: &mut parley::LayoutContext<()>,
    text: &str,
    font_size: f32,
    weight: parley::style::FontWeight,
    spacing: f32,
) -> parley::Layout<()> {
    // What:
    // `builder` is parley's ranged builder for one line of `text` at scale 1 and without coordinate quantization.
    // Why:
    // Slint shapes at the renderer scale with quantization off;
    // scale 1 gives logical pixels,
    // and the no-wrap modes below make the result the single label line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = layoutContext.rangedBuilder(fontContext.inner, text, 1, false);
    // ```
    let mut builder = layout_context.ranged_builder(font_context, text, 1.0, false);
    // What:
    // `families` holds the window's family followed by Slint's two fallback generic families.
    // Why:
    // Slint's shaping builder uses the same family list (`SystemUi` then `SansSerif` after the named family),
    // so CJK and other missing glyphs measure through the same fallback faces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const families: FontFamilyName[] = [
    //   FontFamilyName.named("Roboto Flex"),
    //   FontFamilyName.generic("system-ui"),
    //   FontFamilyName.generic("sans-serif"),
    // ];
    // ```
    let families: [parley::style::FontFamilyName; 3] = [
        parley::style::FontFamilyName::Named(Cow::Borrowed(FONT_FAMILY)),
        parley::style::FontFamilyName::Generic(fontique::GenericFamily::SystemUi),
        parley::style::FontFamilyName::Generic(fontique::GenericFamily::SansSerif),
    ];
    // What:
    // the next style pushes match the mode segment's Text properties: family list, weight 500, normal style and the label size.
    // Why:
    // any difference in family,
    // weight or size would shape different advances than the drawn label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // builder.pushDefault(StyleProperty.fontFamily(families));
    // builder.pushDefault(StyleProperty.fontWeight(weight));
    // builder.pushDefault(StyleProperty.fontStyle("normal"));
    // builder.pushDefault(StyleProperty.fontSize(fontSize));
    // ```
    builder.push_default(parley::style::FontFamily::List(Cow::Borrowed(
        families.as_slice(),
    )));
    builder.push_default(parley::StyleProperty::FontWeight(weight));
    builder.push_default(parley::StyleProperty::LetterSpacing(spacing));
    builder.push_default(parley::StyleProperty::FontStyle(
        parley::style::FontStyle::Normal,
    ));
    builder.push_default(parley::StyleProperty::FontSize(font_size));
    // What:
    // `variations` holds the optical size setting at the drawn size, as the window's font-variations sets it.
    // Why:
    // Roboto Flex changes its glyph shapes with the optical size, so measuring at another axis value would not match
    // the drawn widths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variations = [opticalSizeVariation(fontSize)];
    // builder.pushDefault(StyleProperty.fontVariations(variations));
    // ```
    let variations: [parley::style::FontVariation; 1] = [optical_size_variation(font_size)];
    builder.push_default(parley::StyleProperty::FontVariations(
        parley::style::FontVariations::from(&variations[..]),
    ));
    // What:
    // the wrap properties keep every fragment on one line without breaking at spaces.
    // Why:
    // Slint's label Text uses `wrap: no-wrap`,
    // which sets parley's `WordBreak::KeepAll`,
    // `OverflowWrap::Normal` and `TextWrapMode::NoWrap`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // builder.pushDefault(StyleProperty.wordBreak("keep-all"));
    // builder.pushDefault(StyleProperty.overflowWrap("normal"));
    // builder.pushDefault(StyleProperty.textWrapMode("no-wrap"));
    // ```
    builder.push_default(parley::StyleProperty::WordBreak(
        parley::style::WordBreak::KeepAll,
    ));
    builder.push_default(parley::StyleProperty::OverflowWrap(
        parley::style::OverflowWrap::Normal,
    ));
    builder.push_default(parley::StyleProperty::TextWrapMode(
        parley::style::TextWrapMode::NoWrap,
    ));
    // What:
    // the brush value is the unit type because only glyph advances matter here.
    // Why:
    // parley requires a brush type for the layout but the color never changes text width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // builder.pushDefault(StyleProperty.brush(undefined));
    // ```
    builder.push_default(parley::StyleProperty::Brush(()));
    // What:
    // `layout` is the shaped paragraph for `text`.
    // Why:
    // `break_all_lines(None)` lays out the whole fragment on one line before its width is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout = builder.build(text);
    // layout.breakAllLines(null);
    // return layout.fullWidth();
    // ```
    let mut layout = builder.build(text);
    layout.break_all_lines(None);
    return layout;
}

/// What:
/// `fit_shuffle_label_with` decides whether `folder_name` fits in `label_width` after `prefix`,
/// or splits it into a balanced drawn head and tail around an ellipsis.
/// Why:
/// taking measurement through a trait keeps the cluster and balance rules pure and testable with fixed widths,
/// while the app passes the glyph measurement from Slint's font context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fitShuffleLabelWith(folder: string, prefix: string, labelWidth: number,
///   measure: FragmentMeasure): [string, string, boolean] { ... }
/// ```
fn fit_shuffle_label_with(
    folder_name: &str,
    prefix: &str,
    label_width: f32,
    measure: &mut dyn FragmentMeasure,
) -> (String, String, bool) {
    // What:
    // an empty folder name needs no cut and no ellipsis.
    // Why:
    // the Shuffle segment then shows only its complete prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folderName === "") return ["", "", false];
    // ```
    if folder_name.is_empty() {
        return (String::new(), String::new(), false);
    }
    // What:
    // `full_label` is the exact text the mode segment draws when the name is whole: prefix followed by the name.
    // Why:
    // measuring the concatenated label matches the single `label-text` element Slint draws,
    // including any shaping between the prefix and the first folder character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fullLabel = prefix + folderName;
    // ```
    let mut full_label = String::with_capacity(prefix.len() + folder_name.len());
    full_label.push_str(prefix);
    full_label.push_str(folder_name);
    // What:
    // `full_width` is the whole label's drawn width rounded up like Slint's preferred width.
    // Why:
    // D1 cuts only when this whole label is wider than the label room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fullWidth = measure(fullLabel);
    // ```
    let full_width = measure.measure(&full_label);
    // What:
    // a label that fits is returned whole, with no tail and no cut.
    // Why:
    // a label must never lose characters or gain an ellipsis when `Shuffle <name>` already fits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fullWidth <= labelWidth) return [folderName, "", false];
    // ```
    if full_width <= label_width {
        return (folder_name.to_owned(), String::new(), false);
    }
    // What:
    // `ellipsis_width` is the drawn width of the middle ellipsis that will sit between head and tail.
    // Why:
    // the ellipsis takes part of the label room,
    // so head and tail must fit in the room left after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ellipsisWidth = measure("…");
    // ```
    let ellipsis_width = measure.measure("…");
    // What:
    // `starts` lists the byte offsets where each Unicode cluster of the folder name starts.
    // Why:
    // candidate cuts are allowed only at these offsets so a combining mark, joined emoji or Hangul jamo never separates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const starts = clusterStarts(folderName);
    // ```
    let starts = cluster_starts(folder_name);
    // What:
    // `cluster_count` is how many clusters the folder name has.
    // Why:
    // the search bounds head and tail candidate sizes by that count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clusterCount = starts.length;
    // ```
    let cluster_count = starts.len();
    // What:
    // `prefix_width` is the drawn width of the fixed `Shuffle ` prefix alone.
    // Why:
    // the balance compares the name's start width (drawn label minus prefix) with its end width,
    // keeping the prefix out of the balance while still accounting for it in the fit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixWidth = measure(prefix);
    // ```
    let prefix_width = measure.measure(prefix);
    // What:
    // `head_combined_widths[k]` is the drawn width of `prefix + first k clusters`, and `head_name_widths[k]` is that width less the prefix.
    // Why:
    // the fit constraint uses the whole drawn label width including the prefix,
    // while the balance compares the folder name's drawn start against its drawn end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headCombinedWidths: number[] = [];
    // const headNameWidths: number[] = [];
    // ```
    let mut head_combined_widths: Vec<f32> = vec![0.0; cluster_count];
    let mut head_name_widths: Vec<f32> = vec![0.0; cluster_count];
    // What:
    // each `head_index` from zero up to one less than the cluster count picks a head that leaves at least one cluster for the cut.
    // Why:
    // the cut must omit at least one cluster; a candidate with every cluster kept would add an ellipsis without shortening the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let headIndex = 0; headIndex < clusterCount; headIndex += 1) { ... }
    // ```
    for head_index in 0..cluster_count {
        // What:
        // `head_end` is the byte offset just past the head's last complete cluster.
        // Why:
        // slicing the name there keeps the head cluster-aligned for every candidate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const headEnd = starts[headIndex];
        // ```
        let head_end = starts[head_index];
        // What:
        // `combined` is the exact label text with only the head kept after the prefix.
        // Why:
        // measuring this string gives the width Slint will draw for `label-text`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const combined = prefix + folderName.slice(0, headEnd);
        // ```
        let mut combined = String::with_capacity(prefix.len() + head_end);
        combined.push_str(prefix);
        combined.push_str(&folder_name[..head_end]);
        // What:
        // `combined_width` is the drawn width of `prefix + head` rounded up.
        // Why:
        // the fit search uses it directly, and subtracting `prefix_width` gives the drawn head width for balance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const combinedWidth = measure(combined);
        // ```
        let combined_width = measure.measure(&combined);
        head_combined_widths[head_index] = combined_width;
        let name_width = combined_width - prefix_width;
        head_name_widths[head_index] = if name_width > 0.0 { name_width } else { 0.0 };
    }
    // What:
    // `tail_widths[m]` is the drawn width of the last `m` clusters of the folder name.
    // Why:
    // the fit constraint and the balance both need the tail's drawn width for every cluster count from zero through the whole name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tailWidths: number[] = [];
    // ```
    let mut tail_widths: Vec<f32> = vec![0.0; cluster_count + 1];
    // What:
    // each `tail_count` from zero through the cluster count measures the suffix of that many clusters.
    // Why:
    // the search tries every cluster-aligned tail size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let tailCount = 0; tailCount <= clusterCount; tailCount += 1) { ... }
    // ```
    for tail_count in 0..=cluster_count {
        // What:
        // `tail_start` is the byte offset where the suffix of `tail_count` clusters begins; zero clusters begin at the end.
        // Why:
        // slicing there produces the exact tail text Slint will draw in `tail-text`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tailStart = tailCount === 0 ? folderName.length : starts[clusterCount - tailCount];
        // ```
        let tail_start = if tail_count == 0 {
            folder_name.len()
        } else {
            starts[cluster_count - tail_count]
        };
        // What:
        // `tail_width` is the drawn width of that suffix rounded up.
        // Why:
        // the search compares it with the head width and adds it to the fit total.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tailWidth = measure(folderName.slice(tailStart));
        // ```
        let tail_width = measure.measure(&folder_name[tail_start..]);
        tail_widths[tail_count] = tail_width;
    }
    // What:
    // `best` records the candidate pair `(head_clusters, tail_clusters, smaller_side, difference, total)` with the best balance so far.
    // Why:
    // maximizing the smaller side keeps as much start and end as the room allows,
    // then minimizing the difference balances the two drawn widths, then the larger total uses leftover room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let best: [number, number, number, number, number] | undefined;
    // ```
    let mut best: Option<(usize, usize, f32, f32, f32)> = None;
    // What:
    // each `head_index` from zero up to one less than the cluster count tries one cluster-aligned head size.
    // Why:
    // every possible head size participates in the balance search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let headIndex = 0; headIndex < clusterCount; headIndex += 1) { ... }
    // ```
    for head_index in 0..cluster_count {
        // What:
        // `combined_width` is the drawn width of `prefix + head` for this head size.
        // Why:
        // the fit constraint checks the full label width including the prefix, ellipsis and tail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const combinedWidth = headCombinedWidths[headIndex];
        // ```
        let combined_width = head_combined_widths[head_index];
        // What:
        // a head whose prefix, head and ellipsis already exceed the label room cannot pair with any tail, so it is skipped.
        // Why:
        // every feasible candidate must fit the full drawn label inside `label_width`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (combinedWidth + ellipsisWidth > labelWidth) continue;
        // ```
        if combined_width + ellipsis_width > label_width {
            continue;
        }
        // What:
        // `max_tail` is the exclusive upper bound of tail cluster counts when at least one cluster is omitted between head and tail.
        // Why:
        // the pair search iterates fewer than `cluster_count - head_index` tail clusters,
        // so head and tail never overlap and at least one cluster is cut.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxTail = clusterCount - headIndex;
        // ```
        let max_tail = cluster_count - head_index;
        // What:
        // each `(tail_count, tail_width)` pair up to `max_tail` tries one tail size against this head size.
        // Why:
        // every cluster-aligned pair is considered before the best balance is chosen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [tailCount, tailWidth] of tailWidths.entries()) {
        //   if (tailCount >= maxTail) break;
        //   ...
        // }
        // ```
        for (tail_count, &tail_width) in tail_widths.iter().enumerate().take(max_tail) {
            // What:
            // `tail_width` is the drawn width of this tail candidate.
            // Why:
            // it must fit with the head and ellipsis, and it is the right side of the balance.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // tailWidth comes from the loop entry of tailWidths.
            // ```
            // What:
            // a candidate whose drawn label exceeds the label width is skipped.
            // Why:
            // the cut fills the label room without overflowing the segment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (combinedWidth + ellipsisWidth + tailWidth > labelWidth) continue;
            // ```
            if combined_width + ellipsis_width + tail_width > label_width {
                continue;
            }
            // What:
            // `head_width` is the drawn width of the folder name's head after removing the prefix width.
            // Why:
            // the balance compares the folder name's own start width with its end width.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const headWidth = headNameWidths[headIndex];
            // ```
            let head_width = head_name_widths[head_index];
            // What:
            // `smaller_side` is the width of the shorter of the two drawn ends, and `difference` is their absolute width difference.
            // Why:
            // a middle ellipsis should keep as much of both ends as possible and keep the two ends as even as the glyph widths allow.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const smallerSide = Math.min(headWidth, tailWidth);
            // const difference = Math.abs(headWidth - tailWidth);
            // ```
            let smaller_side = if head_width < tail_width {
                head_width
            } else {
                tail_width
            };
            let difference = (head_width - tail_width).abs();
            // What:
            // `total` is the combined drawn width of both name ends.
            // Why:
            // when two candidates balance equally, the wider total uses more of the available label room.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const total = headWidth + tailWidth;
            // ```
            let total = head_width + tail_width;
            // What:
            // `better` decides whether this candidate beats the stored best candidate.
            // Why:
            // the ranking maximizes the smaller side, then minimizes the difference, then maximizes the total.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const better = best === undefined
            //   || smallerSide > best.smallerSide
            //   || (smallerSide === best.smallerSide && difference < best.difference)
            //   || (smallerSide === best.smallerSide && difference === best.difference && total > best.total);
            // ```
            let better = match best {
                None => true,
                Some((_, _, best_smaller, best_difference, best_total)) => {
                    if smaller_side != best_smaller {
                        smaller_side > best_smaller
                    } else if difference != best_difference {
                        difference < best_difference
                    } else {
                        total > best_total
                    }
                }
            };
            // What:
            // a better candidate replaces the stored best pair.
            // Why:
            // only the best balance needs to be sliced into the returned head and tail after the loops.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (better) best = [headIndex, tailCount, smallerSide, difference, total];
            // ```
            if better {
                best = Some((head_index, tail_count, smaller_side, difference, total));
            }
        }
    }
    // What:
    // a found candidate is sliced at its two cluster boundaries into the drawn head and tail; no candidate means only the ellipsis fits.
    // Why:
    // D1 keeps the prefix whole and shows the ends of the name around the ellipsis,
    // and with no feasible pair the ellipsis alone is the shortest honest cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (best === undefined) return ["", "", true];
    // const [headIndex, tailCount] = best;
    // const headEnd = starts[headIndex];
    // const tailStart = tailCount === 0 ? folderName.length : starts[clusterCount - tailCount];
    // return [folderName.slice(0, headEnd), folderName.slice(tailStart), true];
    // ```
    match best {
        Some((head_index, tail_count, _, _, _)) => {
            let head_end = starts[head_index];
            let tail_start = if tail_count == 0 {
                folder_name.len()
            } else {
                starts[cluster_count - tail_count]
            };
            return (
                folder_name[..head_end].to_owned(),
                folder_name[tail_start..].to_owned(),
                true,
            );
        }
        None => return (String::new(), String::new(), true),
    }
}

/// Unit tests in `ui_deck_labels_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "ui_deck_labels_tests.rs"]
mod tests;

/// What:
/// `optical_size_variation` builds the `opsz` axis setting at the drawn size.
/// Why:
/// the window gives every text its own optical size equal to its font size,
/// so the measurement needs the same axis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opticalSizeVariation(size: number): FontVariation {
///   return { tag: "opsz", value: size };
/// }
/// ```
pub(crate) fn optical_size_variation(font_size: f32) -> parley::style::FontVariation {
    // What:
    // `variation` starts as the `opsz` axis parsed from its CSS form, whose value is replaced with the drawn size.
    // Why:
    // Parley's variation value is a plain float, and reusing a parsed entry avoids formatting and parsing a string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variation = FontVariation.parseCssList("'opsz' 14")[0];
    // ```
    let mut variation: parley::style::FontVariation =
        parley::style::FontVariation::parse_css_list("'opsz' 14")
            .filter_map(Result::ok)
            .next()
            .expect("the opsz CSS setting parses");
    // What:
    // `variation.value = font_size` sets the axis value to the drawn size in logical pixels.
    // Why:
    // the optical size axis takes the same size the text is drawn at.
    variation.value = font_size;
    return variation;
}
