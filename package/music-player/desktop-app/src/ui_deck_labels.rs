//! Measuring and splitting the Shuffle label with the font context Slint draws it in.
//!
//! What:
//! `wire_deck_labels` installs the pure `DeckLabels.split-shuffle-label` callback;
//! `split_shuffle_label` measures the label's parts through the window's Slint font context;
//! `fit_shuffle_label_with` chooses the balanced head and tail of a folder name around D1's middle ellipsis.
//! Why:
//! D1 cuts the folder name only when the whole `Shuffle <name>` label does not fit its segment,
//! keeps the `Shuffle` prefix complete, and ends the name with as much text as the room allows;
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
///      `use std::cell::RefCell;` brings the single-threaded mutable cell that holds the parley layout context.
/// Why:
///      Slint runs every callback on the UI thread,
///  so a thread-local `RefCell` reuses parley scratch space without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A module-level variable stands in for the thread-local cell.
/// ```
use std::cell::RefCell;

/// What:
///      `use i_slint_core::context::with_existing_context;` reaches the current Slint context without creating a platform.
/// Why:
///      The label width must come from the same font context Slint uses to draw the Shuffle label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withExistingContext } from "i_slint_core/context";
/// ```
use i_slint_core::context::with_existing_context;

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
///      `use music_player::non_spacing_mark::cluster_starts;` brings the cluster boundary list of a folder name.
/// Why:
///      A middle cut may fall only between clusters,
///  so a letter stays with its accent and an emoji stays with its joiner sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clusterStarts } from "music_player/non_spacing_mark";
/// ```
use music_player::non_spacing_mark::cluster_starts;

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

thread_local! {
    /// What:
    /// this thread's reusable parley layout context for measuring label fragments.
    /// Why:
    /// the callback runs many measurements per split,
    /// and reusing the scratch space avoids allocating it for every fragment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const layoutContext = new ParleyLayoutContext();
    /// ```
    static SHUFFLE_LAYOUT_CONTEXT: RefCell<parley::LayoutContext<()>> = RefCell::new(parley::LayoutContext::new());
}

/// What:
/// `wire_deck_labels` installs the Shuffle-label split callback on `labels`.
/// Why:
/// the app window, the window tests and the deck geometry window all ask the same global callback,
/// so each window gets the measuring implementation once in its Rust setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wireDeckLabels(labels: DeckLabels): void {
///   labels.onSplitShuffleLabel((folder, prefix, width, size, family) =>
///     splitShuffleLabel(folder, prefix, width, size, family));
/// }
/// ```
pub(crate) fn wire_deck_labels(labels: DeckLabels<'_>) {
    labels.on_split_shuffle_label(|folder_name, prefix, label_width, font_size, font_family| {
        return split_shuffle_label(
            folder_name.as_str(),
            prefix.as_str(),
            label_width,
            font_size,
            font_family.as_str(),
        );
    });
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
///   fontSize: number, fontFamily: string): ShuffleSplit { ... }
/// ```
fn split_shuffle_label(
    folder_name: &str,
    prefix: &str,
    label_width: f32,
    font_size: f32,
    font_family: &str,
) -> ShuffleSplit {
    // What:
    // `with_existing_context` runs the closure with this thread's Slint context and returns `Err` only when no platform exists.
    // Why:
    // most windows in the app and the window tests have a platform already, while a preview without one falls back to the whole name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = withExistingContext((context) => fitThroughFontContext(context));
    // ```
    let measured = with_existing_context(|context| {
        // What:
        // `font_context` is a mutable borrow of the shared parley font context for the duration of the measurements.
        // Why:
        // parley needs `&mut FontContext` to resolve fonts and shape text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fontContext = context.fontContext.borrowMut();
        // ```
        let mut font_context = context.font_context().borrow_mut();
        // What:
        // the closure measures one candidate fragment with the label's font size and family in that font context.
        // Why:
        // every prefix, head and tail candidate is drawn with the same typeface Slint uses for the label.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measure = (fragment: string): number => measureText(fontContext, fragment, fontSize, fontFamily);
        // ```
        let mut measure = |fragment: &str| {
            return measure_text(&mut font_context, fragment, font_size, font_family);
        };
        return fit_shuffle_label_with(folder_name, prefix, label_width, &mut measure);
    });
    // What:
    // the successful measurement is unpacked into `(head, tail, cut)`; a missing context keeps the whole name and draws no middle ellipsis.
    // Why:
    // an unwired preview cannot measure,
    // and showing the folder name whole is safer than hiding its characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [head, tail, cut] = result.ok ? result.value : [folderName, "", false];
    // ```
    let (head, tail, cut) = match measured {
        Ok(parts) => parts,
        Err(_) => (folder_name.to_owned(), String::new(), false),
    };
    return ShuffleSplit {
        head: SharedString::from(head),
        tail: SharedString::from(tail),
        cut,
    };
}

/// What:
/// `measure_text` shapes one fragment as a single unwrapped line and returns its drawn width rounded up to a whole logical pixel.
/// Why:
/// Slint's `Text.preferred-width` returns `ceil(full_width)` for a no-wrap label,
/// and the mode segment places its boxes on whole pixels,
/// so rounded-up widths make the callback's fit check agree with the boxes Slint lays out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureText(fontContext: FontContext, text: string, fontSize: number,
///   fontFamily: string): number {
///   const layout = buildParleyLayout(fontContext, text, fontSize, fontFamily);
///   layout.breakAllLines(null);
///   return Math.ceil(layout.fullWidth());
/// }
/// ```
fn measure_text(
    font_context: &mut FontContext,
    text: &str,
    font_size: f32,
    font_family: &str,
) -> f32 {
    // What:
    // `SHUFFLE_LAYOUT_CONTEXT.with` borrows the thread-local parley layout context and runs the closure with it.
    // Why:
    // the layout context owns reusable parley scratch buffers and is not shared across threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = layoutContext.with((layoutContext) => { ... });
    // ```
    let width = SHUFFLE_LAYOUT_CONTEXT.with(|layout_context| {
        // What:
        // `layout_context_guard` is the mutable borrow of this thread's parley layout context.
        // Why:
        // `ranged_builder` needs mutable scratch space to build the layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const layoutContext = threadLocalLayoutContext.borrowMut();
        // ```
        let mut layout_context_guard = layout_context.borrow_mut();
        // What:
        // `builder` is parley's ranged builder for one line of `text` at scale 1 and without coordinate quantization.
        // Why:
        // Slint shapes at the renderer scale with quantization off; scale 1 gives logical pixels,
        // and the no-wrap modes below make the result the single label line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const builder = layoutContext.rangedBuilder(fontContext.inner, text, 1, false);
        // ```
        let mut builder = layout_context_guard.ranged_builder(&mut font_context.inner, text, 1.0, false);
        // What:
        // `families` holds the requested label family followed by Slint's two fallback generic families.
        // Why:
        // Slint's shaping builder uses the same family list (`SystemUi` then `SansSerif` after the named family),
        // so CJK and other missing glyphs measure through the same fallback faces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const families: FontFamilyName[] = [];
        // if (fontFamily !== "") families.push(FontFamilyName.named(fontFamily));
        // families.push(FontFamilyName.generic("system-ui"), FontFamilyName.generic("sans-serif"));
        // ```
        let mut families: Vec<parley::style::FontFamilyName> = Vec::new();
        if !font_family.is_empty() {
            families.push(parley::style::FontFamilyName::named(font_family));
        }
        families.push(parley::style::FontFamilyName::Generic(
            fontique::GenericFamily::SystemUi,
        ));
        families.push(parley::style::FontFamilyName::Generic(
            fontique::GenericFamily::SansSerif,
        ));
        // What:
        // the next style pushes match the mode segment's Text properties: family list, weight 500, normal style and the label size.
        // Why:
        // any difference in family, weight or size would shape different advances than the drawn label.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // builder.pushDefault(StyleProperty.fontFamily(families));
        // builder.pushDefault(StyleProperty.fontWeight(500));
        // builder.pushDefault(StyleProperty.fontStyle("normal"));
        // builder.pushDefault(StyleProperty.fontSize(fontSize));
        // ```
        builder.push_default(parley::style::FontFamily::List(Cow::Borrowed(
            families.as_slice(),
        )));
        builder.push_default(parley::StyleProperty::FontWeight(
            parley::style::FontWeight::new(500.0),
        ));
        builder.push_default(parley::StyleProperty::FontStyle(
            parley::style::FontStyle::Normal,
        ));
        builder.push_default(parley::StyleProperty::FontSize(font_size));
        // What:
        // the wrap properties keep every fragment on one line without breaking at spaces.
        // Why:
        // Slint's label Text uses `wrap: no-wrap`, which sets parley's `WordBreak::KeepAll`,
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
        return layout.full_width();
    });
    // What:
    // rounding the shaped width up matches the whole-pixel `preferred-width` Slint reports for a no-wrap Text.
    // Why:
    // the split's fit check compares against `shuffle-label-w`,
    // which is built from similarly rounded-up text widths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.ceil(width);
    // ```
    return width.ceil();
}

/// What:
/// `fit_shuffle_label_with` decides whether `folder_name` fits in `label_width` after `prefix`, or splits it into a balanced drawn head and tail around an ellipsis.
/// Why:
/// taking measurement as a closure keeps the cluster and balance rules pure and testable with fixed widths,
/// while the app passes the glyph measurement from Slint's font context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fitShuffleLabelWith(folder: string, prefix: string, labelWidth: number,
///   measure: (fragment: string) => number): [string, string, boolean] { ... }
/// ```
fn fit_shuffle_label_with(
    folder_name: &str,
    prefix: &str,
    label_width: f32,
    measure: &mut dyn FnMut(&str) -> f32,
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
    let full_width = measure(&full_label);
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
    let ellipsis_width = measure("…");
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
    let prefix_width = measure(prefix);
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
        let combined_width = measure(&combined);
        head_combined_widths[head_index] = combined_width;
        let name_width = combined_width - prefix_width;
        head_name_widths[head_index] = if name_width > 0.0 {
            name_width
        } else {
            0.0
        };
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
        let tail_width = measure(&folder_name[tail_start..]);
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
                best = Some((
                    head_index,
                    tail_count,
                    smaller_side,
                    difference,
                    total,
                ));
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
