//! Shaping and breaking track-list texts with Slint's own fonts.
//!
//! What:
//! `TrackLineMeasurer` shapes a text once at its font size and weight,
//! breaks it into lines only when told whether more than two lines were cut off,
//! and measures the line-height factors of the drawn texts.
//! Why:
//! Slint draws the rows with these fonts,
//! the one-line widths and line breaks must agree with the drawn text,
//! and only a row in view asks Parley whether its second line was cut for the tooltip.

/// Imports the Slint context type through which the window fonts are reached.
use i_slint_core::context::SlintContext;
/// Reaches the window's Slint font context without creating a platform.
use i_slint_core::context::with_existing_context;
/// Imports the font request Slint passes to text shaping.
use i_slint_core::graphics::FontRequest;
/// Imports the logical length type a font size is carried in.
use i_slint_core::lengths::LogicalLength;
/// Imports the shared Parley font context and text layout types Slint draws with.
use i_slint_core::textlayout::sharedparley::{
    self,
    parley,
};
/// Imports the shared string type that names the bundled font family.
use slint::SharedString;
/// Imports the shared vector type that carries the variation settings of a font request.
use i_slint_core::SharedVector;
/// Imports the borrowed family list that the shaping builder takes.
use std::borrow::Cow;

/// Imports the width pair kept beside each row.
use super::track_lines::RowTextWidths;
/// Imports the plain track-list row type whose widths are measured.
use crate::ui_screen_rows::ListRow;
/// Imports the line count and text metrics of the current sizes.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
};

/// The family the window draws with (`default-font-family` in `app_window.slint`).
const FONT_FAMILY: &str = "Roboto Flex";
/// The weight of plain track titles and supporting lines.
const WEIGHT_REGULAR: i32 = 400;
/// The weight of subfolder heading names.
const WEIGHT_HEADING: i32 = 500;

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
    // the font request names the bundled family, the weight, the logical pixel size and the optical size at that size.
    // Why:
    // the lines are measured and drawn with the window's default family, the size of the text kind and the same
    // optical size axis.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = {
    //   family: "Roboto Flex",
    //   weight,
    //   pixelSize: size,
    //   italic: false,
    //   variations: [`'opsz' ${size}`],
    // };
    // ```
    let variations: SharedVector<SharedString> =
        [SharedString::from(format!("'opsz' {size}"))].into();
    let request: FontRequest = FontRequest {
        family: Some(SharedString::from(FONT_FAMILY)),
        weight: Some(weight),
        pixel_size: Some(LogicalLength::new(size)),
        letter_spacing: None,
        italic: false,
        variations: Some(variations),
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
    // const families = ["Roboto Flex", "system-ui", "sans-serif"];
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
    // What:
    // `variations` holds the optical size axis setting at the drawn size.
    // Why:
    // Roboto Flex's glyph shapes follow its optical size, so the measured widths and line breaks need the same axis.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variations = [{ tag: "opsz", value: size }];
    // builder.pushDefault(StyleProperty.fontVariations(variations));
    // ```
    let variations: [parley::style::FontVariation; 1] = [optical_size_variation(size)];
    builder.push_default(parley::StyleProperty::FontVariations(
        parley::style::FontVariations::from(&variations[..]),
    ));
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
        if text.contains('\n') || text.contains('\r') {
            return f32::INFINITY;
        }
        // Trailing whitespace hangs at the end of a line, so the width that can wrap is the text without it.
        let content: &str = text.trim_end_matches([' ', '\t', '\u{3000}']);
        if content.is_empty() {
            return 0.0;
        }
        let Some(fonts) = self.fonts.as_mut() else {
            return 0.0;
        };
        let mut layout: parley::Layout<()> =
            shape_wrapped(fonts, &mut self.layouts, content, size, weight);
        layout.break_all_lines(None);
        if layout.len() > 1 {
            return f32::INFINITY;
        }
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
    // while a track's title uses the title size at regular weight.
    // Why:
    // each drawn text has its own font size and weight,
    // and the playing row's grade keeps that same width, so one width serves both states.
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
        measurer.width_of(row.supporting.as_str(), metrics.small_size, WEIGHT_REGULAR)
    };
    return RowTextWidths {
        title: title_width,
        supporting: supporting_width,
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
        } else {
            WEIGHT_REGULAR
        };
        let (_count, cut): (u8, bool) =
            measurer.wrapped_lines(row.title.as_str(), title_size, title_weight, text_width);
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
fn optical_size_variation(size: f32) -> parley::style::FontVariation {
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
    // `variation.value = size` sets the axis value to the drawn size in logical pixels.
    // Why:
    // the optical size axis takes the same size the text is drawn at.
    variation.value = size;
    return variation;
}
