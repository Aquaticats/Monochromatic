//! The width of each track-list text on one line and the lines it takes at a pane's text width,
//! measured with Slint's own fonts.
//!
//! What:
//! `TrackLineMeasurer` measures a text's right edge once at its font size and weight,
//! and breaks a text into lines only when told whether more than two lines were cut off.
//! `row_lines_from_widths` turns widths kept beside the rows into the one or two lines each row takes.
//! Why:
//! a text takes two lines at most,
//! so its line count follows from comparing its one-line width with the pane's text width,
//! and a resize compares numbers and adds heights instead of shaping every name again.
//! Only a row in view asks Parley whether its second line was cut for the tooltip.

/// Imports the borrowed family list that the shaping builder takes.
use std::borrow::Cow;

/// Reaches the window's Slint font context without creating a platform.
use i_slint_core::context::with_existing_context;
/// Imports the font request Slint passes to text shaping.
use i_slint_core::graphics::FontRequest;
/// Imports the logical length type a font size is carried in.
use i_slint_core::lengths::LogicalLength;
/// Imports the Slint context type through which the window fonts are reached.
use i_slint_core::context::SlintContext;
/// Imports the shared Parley font context and text layout types Slint draws with.
use i_slint_core::textlayout::sharedparley::{
    self,
    parley,
};
/// Imports the shared string type that names the bundled font family.
use slint::SharedString;

/// Imports the plain track-list row type.
use crate::ui_screen_rows::ListRow;
/// Imports the line count a row takes and the text metrics of the current sizes.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
};

/// The family the window draws with (`default-font-family` in `app_window.slint`).
const FONT_FAMILY: &str = "Inter Variable";
/// What:
/// `TEXT_INSET_PX` is the horizontal padding a row's Text sits inside,
/// on both sides.
/// Why:
/// the text box measured here is the pane width less this padding,
/// as Slint lays it out.
pub(crate) const TEXT_INSET_PX: f32 = 16.0;
/// The weight of plain track titles and supporting lines.
const WEIGHT_REGULAR: i32 = 400;
/// The weight of subfolder heading names.
const WEIGHT_HEADING: i32 = 500;
/// The weight of the playing track's title until Roboto Flex's grade keeps one width for both weights (D218).
const WEIGHT_PLAYING: i32 = 700;

/// What:
/// `RowLineFactors` holds the `line-height-factor` of the three text kinds,
/// relative to the font's natural line height.
/// Why:
/// Slint multiplies a font's natural line height by this factor,
/// and the row rule gives each line its own height (D205),
/// so Rust writes the factors the drawn rows use and measures the same heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowLineFactors {
    /// Factor for the track titles.
    pub(crate) title: f32,
    /// Factor for the caption line and the subfolder headings' count line.
    pub(crate) small: f32,
    /// Factor for the subfolder heading names.
    pub(crate) label: f32,
}

/// What:
/// `DEFAULT_ROW_LINE_FACTORS` are the factors used without a font context.
/// Why:
/// a preview or a test without fonts still needs a finite factor for every row.
pub(crate) const DEFAULT_ROW_LINE_FACTORS: RowLineFactors = RowLineFactors {
    title: 1.0,
    small: 1.0,
    label: 1.0,
};

/// What:
/// `RowTextWidths` holds the one-line widths of one row's title and supporting line in logical pixels.
/// Why:
/// the two widths are stored beside the row they belong to,
/// without keeping a copy of either text,
/// so a width change compares numbers for the whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RowTextWidths = { title: number; supporting: number };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RowTextWidths {
    /// One-line width of the title or heading name.
    pub(crate) title: f32,
    /// One-line width of the supporting line or heading count.
    pub(crate) supporting: f32,
}

/// What:
/// `LineStyle` identifies the font sizes whose measured widths are kept.
/// Why:
/// a width belongs to the text size it was measured at,
/// so a change of size measures the widths again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LineStyle = { titleSize: number; smallSize: number; labelSize: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineStyle {
    /// Title font size in bits,
    /// so the key compares exactly.
    title_size: u32,
    /// Supporting-line font size in bits.
    small_size: u32,
    /// Subfolder heading font size in bits.
    label_size: u32,
}

/// Methods of `LineStyle`.
impl LineStyle {
    /// What:
    /// `of` builds the style key from the track list's text metrics.
    /// Why:
    /// the cached widths stay valid exactly while the three font sizes stay equal.
    pub(crate) fn of(metrics: &TrackTextMetrics) -> LineStyle {
        return LineStyle {
            title_size: metrics.title_size.to_bits(),
            small_size: metrics.small_size.to_bits(),
            label_size: metrics.label_size.to_bits(),
        };
    }
}

/// What:
/// `natural_line_px` gives the natural line height of a font family at `size`,
/// as Slint's text layout computes it.
/// Why:
/// Slint's `line-height-factor` multiplies this number,
/// so a factor that gives the row rule's line height is the wanted height divided by it.
fn natural_line_px(
    font_context: &mut parley::FontContext,
    size: f32,
    weight: i32,
) -> Option<f32> {
    // What:
    // the font request names the bundled family, the weight and the logical pixel size.
    // Why:
    // the lines are measured and drawn with the window's default family and the size of the text kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { family: "Inter Variable", weight, pixelSize: size, italic: false };
    // ```
    let request: FontRequest = FontRequest {
        family: Some(SharedString::from(FONT_FAMILY)),
        weight: Some(weight),
        pixel_size: Some(LogicalLength::new(size)),
        letter_spacing: None,
        italic: false,
    };
    // Slint reports the line height of a one-line text with the natural factor as a logical length.
    let mut wrapper: sharedparley::FontContext =
        sharedparley::FontContext::new(font_context.clone());
    let line = sharedparley::text_line_height(&mut wrapper, &request, None)?;
    return Some(line.get());
}

/// What:
/// `clone_font_context` copies the window's Parley font context from Slint's context.
/// Why:
/// the measuring context outlives the callback that lends it.
fn clone_font_context(context: &SlintContext) -> parley::FontContext {
    return context.font_context().borrow().inner.clone();
}

/// What:
/// `shape_wrapped` shapes `text` with the properties a track-list `Text` wraps with,
/// without breaking it into lines yet.
/// Why:
/// measuring the one-line width and breaking lines for the tooltip must use one shaping style,
/// and the text's font family list,
/// weight and sizes must match Slint's drawn text.
fn shape_wrapped(
    font_context: &mut parley::FontContext,
    layouts: &mut parley::LayoutContext<()>,
    text: &str,
    size: f32,
    weight: i32,
) -> parley::Layout<()> {
    // What:
    // `families` is the bundled family followed by Slint's two fallback families.
    // Why:
    // Slint shapes a Text with the same family list,
    // so Japanese, Arabic and Hebrew names measure and break as they are drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const families = ["Inter Variable", "system-ui", "sans-serif"];
    // ```
    let families: Vec<parley::style::FontFamilyName> = vec![
        parley::style::FontFamilyName::Named(Cow::Borrowed(FONT_FAMILY)),
        parley::style::FontFamilyName::Generic(parley::fontique::GenericFamily::SystemUi),
        parley::style::FontFamilyName::Generic(parley::fontique::GenericFamily::SansSerif),
    ];
    // What:
    // the builder holds the text's style: family list, weight, size and word wrapping.
    // Why:
    // the style must be the one the drawn Text has,
    // so widths and line breaks agree with the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = layouts.rangedBuilder(fonts, text, 1.0, false);
    // builder.pushDefault(family(families));
    // builder.pushDefault(weight(weight));
    // builder.pushDefault(fontSize(size));
    // builder.pushDefault(wordBreak("normal"));
    // builder.pushDefault(overflowWrap("anywhere"));
    // ```
    let mut builder = layouts.ranged_builder(font_context, text, 1.0, false);
    builder.push_default(parley::style::FontFamily::List(Cow::Borrowed(
        families.as_slice(),
    )));
    builder.push_default(parley::StyleProperty::FontWeight(
        parley::style::FontWeight::new(weight as f32),
    ));
    builder.push_default(parley::StyleProperty::FontStyle(
        parley::style::FontStyle::Normal,
    ));
    builder.push_default(parley::StyleProperty::FontSize(size));
    builder.push_default(parley::StyleProperty::WordBreak(
        parley::style::WordBreak::Normal,
    ));
    builder.push_default(parley::StyleProperty::OverflowWrap(
        parley::style::OverflowWrap::Anywhere,
    ));
    builder.push_default(parley::StyleProperty::Brush(()));
    return builder.build(text);
}

/// What:
/// `TrackLineMeasurer` shapes names with a copy of the window's Slint fonts.
/// Why:
/// measuring happens in a loop over the rows,
/// so one font context and one layout scratch space serve the whole pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TrackLineMeasurer {
///   private fonts: FontContext | null;
///   private layouts: LayoutContext;
///   widthOf(text: string, size: number, weight: number): number { ... }
///   wrappedLines(text: string, size: number, weight: number, width: number): [number, boolean] { ... }
/// }
/// ```
pub(crate) struct TrackLineMeasurer {
    /// A clone of the window's font context;
    /// None without a platform or fonts.
    fonts: Option<parley::FontContext>,
    /// Reusable scratch space for the shaped texts.
    layouts: parley::LayoutContext<()>,
}

/// Methods of `TrackLineMeasurer`.
impl TrackLineMeasurer {
    /// What:
    /// `new` copies the window's Slint font context.
    /// Why:
    /// the measured widths and line breaks must come from the same fonts Slint draws with.
    pub(crate) fn new() -> TrackLineMeasurer {
        let fonts: Option<parley::FontContext> = match with_existing_context(clone_font_context) {
            Ok(context) => Some(context),
            Err(error) => {
                tracing::warn!(%error, "no font context, so track names are measured as one line");
                None
            }
        };
        return TrackLineMeasurer {
            fonts,
            layouts: parley::LayoutContext::new(),
        };
    }

    /// What:
    /// `width_of` gives the width of `text` on one line in logical pixels,
    /// or infinity when the text holds a forced line break.
    /// Why:
    /// a text wider than the pane takes two lines,
    /// and a text with an explicit line break takes two lines at any pane width.
    /// A text without fonts measures zero so a preview keeps one-line rows.
    pub(crate) fn width_of(
        &mut self,
        text: &str,
        size: f32,
        weight: i32,
    ) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let Some(fonts) = self.fonts.as_mut() else {
            return 0.0;
        };
        let mut layout: parley::Layout<()> =
            shape_wrapped(fonts, &mut self.layouts, text, size, weight);
        layout.break_all_lines(None);
        if layout.len() > 1 {
            return f32::INFINITY;
        }
        // `width` leaves out hanging trailing whitespace, which stays on one line as Slint draws it.
        return layout.width();
    }

    /// What:
    /// `wrapped_lines` breaks `text` into lines at `width` the way a track list `Text` does,
    /// and returns the count capped at two lines and whether a third line was cut off.
    /// Why:
    /// the tooltip follows whether a third line was cut off,
    /// which the one-line width alone does not tell.
    pub(crate) fn wrapped_lines(
        &mut self,
        text: &str,
        size: f32,
        weight: i32,
        width: f32,
    ) -> (u8, bool) {
        if text.is_empty() {
            return (0, false);
        }
        let Some(fonts) = self.fonts.as_mut() else {
            return (1, false);
        };
        let mut layout: parley::Layout<()> =
            shape_wrapped(fonts, &mut self.layouts, text, size, weight);
        layout.break_all_lines(Some(width.max(0.0)));
        let count: usize = layout.len();
        let lines: u8 = u8::try_from(count.clamp(1, 2)).unwrap_or(2);
        return (lines, count > 2);
    }

    /// What:
    /// `line_factors` gives the line-height factors the drawn rows need for `metrics`.
    /// Why:
    /// Slint multiplies a font's natural line height by each factor,
    /// so the drawn line heights and the Rust row heights agree (D205).
    pub(crate) fn line_factors(
        &mut self,
        metrics: &TrackTextMetrics,
    ) -> RowLineFactors {
        let Some(fonts) = self.fonts.as_mut() else {
            return DEFAULT_ROW_LINE_FACTORS;
        };
        let title_natural: f32 = natural_line_px(fonts, metrics.title_size, WEIGHT_REGULAR)
            .unwrap_or(metrics.title_size * 1.2);
        let small_natural: f32 = natural_line_px(fonts, metrics.small_size, WEIGHT_REGULAR)
            .unwrap_or(metrics.small_size * 1.2);
        let label_natural: f32 = natural_line_px(fonts, metrics.label_size, WEIGHT_HEADING)
            .unwrap_or(metrics.label_size * 1.2);
        return RowLineFactors {
            title: metrics.title_line / title_natural,
            small: metrics.small_line / small_natural,
            label: metrics.label_line / label_natural,
        };
    }
}

/// What:
/// `text_width_for_pane` gives the width a drawn row's text box gets inside the row's horizontal padding.
/// Why:
/// line breaks depend on this width,
/// not the whole pane width.
pub(crate) fn text_width_for_pane(pane_width: f32) -> f32 {
    return (pane_width - 2.0 * TEXT_INSET_PX).max(0.0);
}

/// What:
/// `estimate_width` gives a rough one-line width from a text's number of characters,
/// for rows far from the pane while the exact widths are measured.
/// Why:
/// showing a hundred thousand rows with a character count costs no shaping,
/// and the pane builds only the few rows that are in view at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const estimateWidth = (text: string, size: number): number => { ... };
/// ```
pub(crate) fn estimate_width(
    text: &str,
    size: f32,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    if text.contains('\n') || text.contains('\r') {
        return f32::INFINITY;
    }
    let count: f32 = text.chars().count() as f32;
    // An average Latin glyph is a little over half the font size; other scripts are about one size wide.
    let factor: f32 = if text.is_ascii() { 0.58 } else { 0.95 };
    return count * size * factor;
}

/// What:
/// `lines_for_width` gives one or two lines for a text whose one-line width is `width` in a box of `available` pixels.
/// Why:
/// a text wider than the row takes a second line,
/// and every row shows at most two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesForWidth = (width: number, available: number): number =>
///   width <= available ? 1 : 2;
/// ```
pub(crate) fn lines_for_width(
    width: f32,
    available: f32,
) -> u8 {
    if width <= available {
        return 1;
    }
    return 2;
}

/// What:
/// `measure_row_widths` measures one row's title and supporting line on one line.
/// Why:
/// the widths are kept beside every row and reused until the text or the text size changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureRowWidths(measurer: TrackLineMeasurer, row: ListRow, metrics: TrackTextMetrics): RowTextWidths
/// ```
pub(crate) fn measure_row_widths(
    measurer: &mut TrackLineMeasurer,
    row: &ListRow,
    metrics: &TrackTextMetrics,
) -> RowTextWidths {
    // What:
    // a subfolder heading's name uses the label size and medium weight,
    // while a track's title uses the title size at regular weight;
    // the playing track's bold width is measured separately for its one row.
    // Why:
    // each drawn text has its own font size and weight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heading = row.kind === 1;
    // const titleSize = heading ? metrics.labelSize : metrics.titleSize;
    // const titleWeight = heading ? 500 : 400;
    // ```
    let heading: bool = row.kind == 1;
    let title_size: f32 = if heading {
        metrics.label_size
    } else {
        metrics.title_size
    };
    let title_weight: i32 = if heading {
        WEIGHT_HEADING
    } else {
        WEIGHT_REGULAR
    };
    let title_width: f32 = measurer.width_of(row.title.as_str(), title_size, title_weight);
    let supporting_width: f32 = if row.supporting.is_empty() {
        0.0
    } else {
        measurer.width_of(
            row.supporting.as_str(),
            metrics.small_size,
            WEIGHT_REGULAR,
        )
    };
    return RowTextWidths {
        title: title_width,
        supporting: supporting_width,
    };
}

/// What:
/// `measure_playing_title_width` measures one track title at the playing row's bold weight.
/// Why:
/// with Inter the bold title is wider than the regular one (D218),
/// so the playing row needs one extra width until the desktop draws with Roboto Flex's grade.
pub(crate) fn measure_playing_title_width(
    measurer: &mut TrackLineMeasurer,
    title: &str,
    metrics: &TrackTextMetrics,
) -> f32 {
    return measurer.width_of(title, metrics.title_size, WEIGHT_PLAYING);
}

/// What:
/// `row_lines_from_widths` turns one row's stored widths into the lines its title and supporting line take.
/// Why:
/// a resize and a projection both need the line counts,
/// and comparing stored numbers costs no shaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowLinesFromWidths(row: ListRow, widths: RowTextWidths, boldTitle: number | undefined, textWidth: number): RowLines {
///   const titleWidth = row.current ? (boldTitle ?? widths.title) : widths.title;
///   const title = row.title === "" ? 0 : titleWidth <= textWidth ? 1 : 2;
///   const supporting = row.supporting === "" ? 0 : widths.supporting <= textWidth ? 1 : 2;
///   return { title, supporting, titleCut: false, supportingCut: false };
/// }
/// ```
pub(crate) fn row_lines_from_widths(
    row: &ListRow,
    widths: RowTextWidths,
    bold_title: Option<f32>,
    text_width: f32,
) -> RowLines {
    let title_width: f32 = if row.current {
        bold_title.unwrap_or(widths.title)
    } else {
        widths.title
    };
    let title: u8 = if row.title.is_empty() {
        0
    } else {
        lines_for_width(title_width, text_width)
    };
    let supporting: u8 = if row.supporting.is_empty() {
        0
    } else {
        lines_for_width(widths.supporting, text_width)
    };
    return RowLines {
        title,
        supporting,
        title_cut: false,
        supporting_cut: false,
    };
}

/// What:
/// `add_cut_flags` fills the tooltip cut flags of a row whose title or supporting line takes two lines.
/// Why:
/// whether a third line was cut off needs Parley's line breaking,
/// which only a row in view asks for,
/// and a one-line text can never be cut after two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addCutFlags(measurer: TrackLineMeasurer, row: ListRow, metrics: TrackTextMetrics, textWidth: number, lines: RowLines): void
/// ```
pub(crate) fn add_cut_flags(
    measurer: &mut TrackLineMeasurer,
    row: &ListRow,
    metrics: &TrackTextMetrics,
    text_width: f32,
    lines: &mut RowLines,
) {
    if lines.title >= 2 {
        let heading: bool = row.kind == 1;
        let title_size: f32 = if heading {
            metrics.label_size
        } else {
            metrics.title_size
        };
        let title_weight: i32 = if heading {
            WEIGHT_HEADING
        } else if row.current {
            WEIGHT_PLAYING
        } else {
            WEIGHT_REGULAR
        };
        let (_count, cut): (u8, bool) = measurer.wrapped_lines(
            row.title.as_str(),
            title_size,
            title_weight,
            text_width,
        );
        lines.title_cut = cut;
    }
    if lines.supporting >= 2 {
        let (_count, cut): (u8, bool) = measurer.wrapped_lines(
            row.supporting.as_str(),
            metrics.small_size,
            WEIGHT_REGULAR,
            text_width,
        );
        lines.supporting_cut = cut;
    }
}

/// Unit tests of `track_lines`,
/// in the sidecar file `track_lines_tests.rs`.
#[cfg(test)]
#[path = "track_lines_tests.rs"]
mod tests;
