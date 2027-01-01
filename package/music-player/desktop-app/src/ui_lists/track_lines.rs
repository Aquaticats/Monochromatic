//! The one-line widths of track-list texts and the lines those widths give at a pane's text width.
//!
//! What:
//! `RowTextWidths` holds one text's width beside its row,
//! `LineStyle` identifies the sizes those widths belong to,
//! and `row_lines_from_widths` compares a width with the pane's text width.
//! Why:
//! a text takes two lines at most,
//! so its line count follows from one width taken once per text,
//! and a resize compares numbers and adds heights instead of shaping every name again.
//! `TrackLineMeasurer` in `src/ui_lists/track_line_measurer.rs` takes the widths and breaks the lines.

/// Imports the plain track-list row type whose widths and lines are compared.
use crate::ui_screen_rows::ListRow;
/// Imports the line count and text metrics of the current sizes.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
};

/// What:
/// `TEXT_INSET_PX` is the horizontal padding a row's Text sits inside,
/// on both sides.
/// Why:
/// the text box measured here is the pane width less this padding,
/// as Slint lays it out.
pub(crate) const TEXT_INSET_PX: f32 = 16.0;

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
/// `text_width_for_pane` gives the width a drawn row's text box gets inside the row's horizontal padding
/// and the clearance an upright fold adds at either side (E2).
/// Why:
/// line breaks depend on this width,
/// not the whole pane width,
/// and a fold crossing the pane narrows the room a name may take.
pub(crate) fn text_width_for_pane(
    pane_width: f32,
    start_inset: f32,
    end_inset: f32,
) -> f32 {
    return (pane_width - start_inset.max(TEXT_INSET_PX) - end_inset.max(TEXT_INSET_PX)).max(0.0);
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
/// `current_row_position` finds the shown row that is the playing row.
/// Why:
/// the bold title width belongs to that one row.
pub(crate) fn current_row_position(rows: &[ListRow]) -> Option<usize> {
    for (index, row) in rows.iter().enumerate() {
        if row.current {
            return Some(index);
        }
    }
    return None;
}

/// What:
/// `estimate_row_widths` gives a row's rough widths from the lengths of its texts.
/// Why:
/// a large list shows its first frame with these estimates before exact shaping fills them in.
pub(crate) fn estimate_row_widths(
    row: &ListRow,
    metrics: &TrackTextMetrics,
) -> RowTextWidths {
    let heading: bool = row.kind == 1;
    let title_size: f32 = if heading {
        metrics.label_size
    } else {
        metrics.title_size
    };
    let title: f32 = estimate_width(row.title.as_str(), title_size);
    let supporting: f32 = if row.supporting.is_empty() {
        0.0
    } else {
        estimate_width(row.supporting.as_str(), metrics.small_size)
    };
    return RowTextWidths {
        title,
        supporting,
    };
}

/// Unit tests of `track_lines`,
/// in the sidecar file `track_lines_tests.rs`.
#[cfg(test)]
#[path = "track_lines_tests.rs"]
mod tests;
