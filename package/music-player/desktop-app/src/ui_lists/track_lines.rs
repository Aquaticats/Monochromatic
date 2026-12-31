//! The number of lines each track-list name takes at the pane's text width,
//! measured with Slint's own fonts.
//!
//! What:
//! `measure_row_lines` wraps every row's title and second line with the same font family,
//! sizes and line-breaking rules that Slint's `Text` uses,
//! and returns how many lines each takes,
//! capped at the two lines the rows show,
//! whether each name needs more than two lines,
//! and the line-height factors that make each drawn line the height the row rule asks for.
//! Why:
//! the pane builds only the rows in view,
//! so it must know where every row starts before a row is drawn,
//! and a row's height now follows the lines its texts wrap onto.
//! A name that fits keeps its one line,
//! and one that needs more ends in an ellipsis on its second.

/// Imports the borrowed family list and font family names that the shaping builder takes.
use std::borrow::Cow;
/// Imports the cell and map that remember line counts between projections.
use std::cell::RefCell;
/// Imports the map keyed by text role and words.
use std::collections::HashMap;

/// Reaches the window's Slint font context without creating a platform.
use i_slint_core::context::with_existing_context;
/// Imports the font request and logical length types Slint passes to text shaping.
use i_slint_core::graphics::FontRequest;
use i_slint_core::lengths::LogicalLength;
/// Imports the shared Parley font context and text layout types Slint draws with.
use i_slint_core::textlayout::sharedparley::{
    self,
    parley,
};
/// Imports the shared string type that names the bundled font family.
use slint::SharedString;

/// Imports the plain track-list row type.
use crate::ui_screen_rows::ListRow;
/// Imports the line count a row takes and the line heights of the current text sizes.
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
const TEXT_INSET_PX: f32 = 16.0;
/// The text roles the line cache tells apart,
/// because each has its own size and weight.
const ROLE_TITLE: u8 = 0;
const ROLE_SMALL: u8 = 1;
const ROLE_LABEL: u8 = 2;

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
/// `LineStyleKey` identifies the width and text sizes a cached line count was measured at.
/// Why:
/// a line count is only valid for one width and font size,
/// so a change in either empties the cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LineStyleKey {
    /// Text box width in logical pixels,
    /// as bits so the key can be compared.
    width: u32,
    /// Title font size in logical pixels.
    title_size: u32,
    /// Small-text font size in logical pixels.
    small_size: u32,
    /// Label-text font size in logical pixels.
    label_size: u32,
}

/// What:
/// `LineCache` remembers the line count and cut flag of each measured text for the current style.
/// Why:
/// a projection rebuilds the rows,
/// and measuring every unchanged name again would make a playing-row change cost the whole page.
struct LineCache {
    /// The width and sizes the counts under `lines` belong to,
    /// or None before any measurement.
    style: Option<LineStyleKey>,
    /// The capped line count and whether it was cut,
    /// keyed by the text's role,
    /// weight and words.
    lines: HashMap<(u8, i32, String), (u8, bool)>,
}

thread_local! {
    /// What:
    /// `LINE_CACHE` is this window thread's last set of measured line counts.
    /// Why:
    /// the projection runs on the window thread,
    /// and one cache per thread keeps the counts across projections without a lock.
    static LINE_CACHE: &'static RefCell<LineCache> = Box::leak(Box::new(RefCell::new(LineCache {
        style: None,
        lines: HashMap::new(),
    })));
}

/// What:
/// `natural_line_px` gives the natural line height of a font family at `size`,
/// as Slint's text layout computes it.
/// Why:
/// Slint's `line-height-factor` multiplies this number,
/// so a factor that gives the row rule's line height is the wanted height divided by it.
fn natural_line_px(
    font_context: &mut sharedparley::FontContext,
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
        variations: None,
    };
    // Slint reports the line height of a one-line text with the natural factor as a logical length.
    return sharedparley::text_line_height(font_context, &request, None)
        .map(|line| return line.get());
}

/// What:
/// `wrapped_lines` breaks `text` into lines at `width` the way a track list `Text` does,
/// and returns the count capped at two lines and whether a third line was cut off.
/// Why:
/// a row's height follows whether its text takes one or two lines,
/// and whether the tooltip is needed follows whether a third line was cut off.
fn wrapped_lines(
    font_context: &mut parley::FontContext,
    layouts: &mut parley::LayoutContext<()>,
    text: &str,
    size: f32,
    weight: i32,
    width: f32,
) -> (u8, bool) {
    if text.is_empty() {
        return (0, false);
    }
    // What:
    // `families` is the bundled family followed by Slint's two fallback families.
    // Why:
    // Slint shapes a Text with the same family list,
    // so Japanese, Arabic and Hebrew names break where the drawn text breaks.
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
    // only the words' advances matter for the line count,
    // and the style must be the one the drawn Text has.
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
    // What:
    // `layout` is the shaped and broken text.
    // Why:
    // `break_all_lines` fills the line vector whose length is the line count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout = builder.build(text);
    // layout.breakAllLines(width);
    // return [Math.min(2, layout.lines.length), layout.lines.length > 2];
    // ```
    let mut layout = builder.build(text);
    layout.break_all_lines(Some(width.max(0.0)));
    let count: usize = layout.len();
    let lines: u8 = u8::try_from(count.clamp(1, 2)).unwrap_or(2);
    return (lines, count > 2);
}

/// What:
/// `TrackLineMeasurer` shapes names with a copy of the window's Slint fonts.
/// Why:
/// measuring happens in a loop over the rows,
/// so one font context and one layout scratch space serve the whole pass.
struct TrackLineMeasurer {
    /// A clone of the window's font context;
    /// None without a platform or fonts.
    fonts: Option<parley::FontContext>,
    /// Reusable scratch space for the shaped texts.
    layouts: parley::LayoutContext<()>,
}

/// Methods of `TrackLineMeasurer`.
impl TrackLineMeasurer {
    /// What:
    /// `lines` returns the capped line count and cut flag of one text,
    /// or zero lines for an empty text.
    /// Why:
    /// a missing font context falls back to one line
    /// rather than making the window draw rows of no height.
    fn lines(
        &mut self,
        text: &str,
        size: f32,
        weight: i32,
        width: f32,
    ) -> (u8, bool) {
        if text.is_empty() {
            return (0, false);
        }
        // What:
        // `per_character` is a width bound per character at this font size.
        // Why:
        // a worst-case glyph per character would still fit on one line,
        // so most short names in a long list need no shaping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const perCharacter = text.isAscii() ? 1.5 : 2.5;
        // ```
        let per_character: f32 = if text.is_ascii() { 1.5 } else { 2.5 };
        if text.chars().count() as f32 * size * per_character <= width {
            return (1, false);
        }
        let Some(fonts) = self.fonts.as_mut() else {
            return (1, false);
        };
        return wrapped_lines(fonts, &mut self.layouts, text, size, weight, width);
    }
}

/// What:
/// `prepare_cache` empties the line cache when the width or sizes changed.
/// Why:
/// a cached count belongs to the style it was measured at,
/// and the pane width changes when the window is resized.
fn prepare_cache(style: LineStyleKey) {
    LINE_CACHE.with(|cache| {
        let mut entry = cache.borrow_mut();
        if entry.style != Some(style) {
            entry.style = Some(style);
            entry.lines.clear();
        }
    });
}

/// What:
/// `cached_lines` gives the line count and cut flag of one name,
/// measuring and storing them when they are not cached yet.
/// Why:
/// a projection repeats the same names at the same style,
/// and only a changed name pays for shaping.
fn cached_lines(
    measurer: &mut TrackLineMeasurer,
    role: u8,
    text: &str,
    size: f32,
    weight: i32,
    width: f32,
) -> (u8, bool) {
    // What:
    // `key` pairs the text's role and weight with its words to look up or store one count.
    // Why:
    // the same words wrap differently at another size or when the playing row draws them bold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = [role, weight, text] as const;
    // ```
    let key: (u8, i32, String) = (role, weight, text.to_owned());
    let cached: Option<(u8, bool)> =
        LINE_CACHE.with(|cache| return cache.borrow().lines.get(&key).copied());
    if let Some(lines) = cached {
        return lines;
    }
    let lines: (u8, bool) = measurer.lines(text, size, weight, width);
    LINE_CACHE.with(|cache| {
        cache.borrow_mut().lines.insert(key, lines);
    });
    return lines;
}

/// What:
/// `measure_row_lines` measures the lines of every row at `width` logical pixels
/// and returns the line-height factors the drawn rows need.
/// Why:
/// the track list hands Slint one factor per text kind,
/// so every line is exactly the height the row rule gives it (D205),
/// and the Rust row tops agree with the drawn row heights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureRowLines(rows: ListRow[], metrics: TrackTextMetrics, width: number):
///   { lines: RowLines[]; factors: RowLineFactors } { ... }
/// ```
pub(crate) fn measure_row_lines(
    rows: &[ListRow],
    metrics: &TrackTextMetrics,
    width: f32,
) -> (Vec<RowLines>, RowLineFactors) {
    // What:
    // `text_width` is the width the drawn Text gets inside the row's horizontal padding.
    // Why:
    // line breaks depend on this width, not the whole pane width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const textWidth = Math.max(0, width - 2 * 16);
    // ```
    let text_width: f32 = (width - 2.0 * TEXT_INSET_PX).max(0.0);
    // What:
    // `prepared` holds the factors and the cloned font context, or an error without a platform.
    // Why:
    // the factors are read from Slint's own text layout,
    // and asking without a context keeps pure tests and previews working.
    let prepared: Result<(parley::FontContext, RowLineFactors), slint::PlatformError> =
        with_existing_context(|context| {
            let mut font_context = context.font_context().borrow_mut();
            let title_natural: f32 = natural_line_px(&mut font_context, metrics.title_size, 400)
                .unwrap_or(metrics.title_size * 1.2);
            let small_natural: f32 = natural_line_px(&mut font_context, metrics.small_size, 400)
                .unwrap_or(metrics.small_size * 1.2);
            let label_natural: f32 = natural_line_px(&mut font_context, metrics.label_size, 500)
                .unwrap_or(metrics.label_size * 1.2);
            let factors: RowLineFactors = RowLineFactors {
                title: metrics.title_line / title_natural,
                small: metrics.small_line / small_natural,
                label: metrics.label_line / label_natural,
            };
            return (font_context.inner.clone(), factors);
        });
    // What:
    // `measurer` shapes the names; without a context its font is None and every name counts one line.
    // Why:
    // the caller still gets a full geometry so nothing divides by zero or forgets a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measurer = new TrackLineMeasurer();
    // ```
    let (fonts, factors): (Option<parley::FontContext>, RowLineFactors) = match prepared {
        Ok((fonts, factors)) => (Some(fonts), factors),
        Err(error) => {
            tracing::warn!(%error, "no font context, so track names are measured as one line");
            (
                None,
                RowLineFactors {
                    title: 1.0,
                    small: 1.0,
                    label: 1.0,
                },
            )
        }
    };
    let mut measurer: TrackLineMeasurer = TrackLineMeasurer {
        fonts,
        layouts: parley::LayoutContext::new(),
    };
    prepare_cache(LineStyleKey {
        width: text_width.to_bits(),
        title_size: metrics.title_size.to_bits(),
        small_size: metrics.small_size.to_bits(),
        label_size: metrics.label_size.to_bits(),
    });
    let mut measured: Vec<RowLines> = Vec::with_capacity(rows.len());
    for row in rows {
        // What:
        // a subfolder heading's name uses the label size and medium weight,
        // while a track's title uses the title size and the weight it draws at.
        // Why:
        // each drawn text breaks at the width its own font gives it,
        // and the playing track's bold title breaks where it is drawn bold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const heading = row.kind === 1;
        // const titleWeight = heading ? 500 : row.current ? 700 : 400;
        // ```
        let heading: bool = row.kind == 1;
        let title_role: u8 = if heading { ROLE_LABEL } else { ROLE_TITLE };
        let title_size: f32 = if heading {
            metrics.label_size
        } else {
            metrics.title_size
        };
        let title_weight: i32 = if heading {
            500
        } else if row.current {
            700
        } else {
            400
        };
        let (title_lines, title_cut): (u8, bool) = cached_lines(
            &mut measurer,
            title_role,
            row.title.as_str(),
            title_size,
            title_weight,
            text_width,
        );
        let title_line_count: u8 = title_lines.max(1);
        let (supporting_lines, supporting_cut): (u8, bool) = if row.supporting.is_empty() {
            (0, false)
        } else {
            let (lines, cut): (u8, bool) = cached_lines(
                &mut measurer,
                ROLE_SMALL,
                row.supporting.as_str(),
                metrics.small_size,
                400,
                text_width,
            );
            (lines.max(1), cut)
        };
        measured.push(RowLines {
            title: title_line_count,
            supporting: supporting_lines,
            title_cut,
            supporting_cut,
        });
    }
    return (measured, factors);
}
