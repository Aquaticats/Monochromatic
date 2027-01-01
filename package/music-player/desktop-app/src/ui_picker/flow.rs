//! Where every row of the folder picker sits:
//! the names run in lines that wrap at the pane's width,
//! and each heading has a line of its own.
//!
//! What:
//! `Flow::new` breaks the rows into lines in one pass over the measured widths,
//! and answers which rows cross a stretch of the list and where one row sits.
//! Why:
//! the window builds only the lines in view,
//! so it needs the place of any row without building the ones before it.
//! The rules are those of the wrapped flow the pane had before:
//! 8 px between names on a line,
//! a name no narrower than 48 px and no wider than the line,
//! and 16 px above every heading but the first.

/// The rows between two ends.
use std::ops::Range;

/// Gap between two names on a line.
const SPACING: f32 = 8.0;
/// Padding of a name row around its text,
/// 4 px on each side.
const PADDING: f32 = 8.0;
/// The narrowest name row,
/// which is the touch target.
const MIN_WIDTH: f32 = 48.0;
/// Least height of a name row at 100 percent.
/// Mirrors the 48 px touch target in `ui/folders.slint`.
pub(crate) const NAME_HEIGHT: f32 = 48.0;

/// What:
/// `name_line_height_for_scaled_px` gives the height of one line of a folder name from the scaled name size.
/// Why:
/// `name-line-height` in `ui/folders.slint` is `TextSize.line-height(TextSize.folder-name)`,
/// and the flow must leave the same one-line and two-line row heights the pane draws.
pub(crate) fn name_line_height_for_scaled_px(scaled_px: f32) -> f32 {
    return 24.0_f32.max(scaled_px * 1.3);
}
/// The gap above every heading but the first.
pub(crate) const SECTION_GAP: f32 = 16.0;

/// What the lines are broken from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rows<'data> {
    /// The measured text width of each row;
    /// a heading's is unused.
    pub(crate) widths: &'data [f32],
    /// Whether each row is a heading.
    pub(crate) rows: &'data [crate::ui_screen_rows::PickerName],
}

/// Where one row sits,
/// from the left of the lines and the top of the list.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Place {
    /// Left edge.
    pub(crate) x: f32,
    /// Top edge.
    pub(crate) y: f32,
    /// Width of the row.
    pub(crate) width: f32,
    /// Height of the row.
    pub(crate) height: f32,
}

/// The lines of one list at one width.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Flow {
    /// The first row of each line.
    line_rows: Vec<u32>,
    /// The top of each line,
    /// and the end of the last one.
    line_tops: Vec<f32>,
    /// The width the lines were broken at.
    pub(crate) line_width: f32,
    /// The height of a heading line without its gap.
    pub(crate) heading_height: f32,
    /// The height of one line of a folder name.
    pub(crate) name_line_height: f32,
    /// The height of a one-line folder name row.
    pub(crate) one_line_height: f32,
    /// The height of a two-line folder name row.
    pub(crate) two_line_height: f32,
}

/// Width of a name row whose text is `text_width` wide,
/// on lines `line_width` wide.
fn row_width(
    text_width: f32,
    line_width: f32,
) -> f32 {
    return line_width.min(MIN_WIDTH.max(text_width + PADDING));
}

/// Height of a name row whose text is `text_width` wide:
/// a name wider than the text room of a line takes two lines and its taller row.
fn name_row_height(
    text_width: f32,
    line_width: f32,
    one_line_height: f32,
    two_line_height: f32,
) -> f32 {
    if text_width + PADDING > line_width {
        return two_line_height;
    }
    return one_line_height;
}

/// How many of the rising `values` are below `bound`,
/// or also equal to it with `or_equal`:
/// a binary search.
fn count_below(
    values: &[f32],
    bound: f32,
    or_equal: bool,
) -> usize {
    let mut low: usize = 0;
    let mut high: usize = values.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        if values[middle] < bound || (or_equal && values[middle] == bound) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return low;
}

/// Line breaking and its questions.
impl Flow {
    /// Breaks `rows` into lines `line_width` wide.
    pub(crate) fn new(
        rows: Rows<'_>,
        line_width: f32,
        heading_height: f32,
        name_line_height: f32,
    ) -> Self {
        let one_line_height: f32 = NAME_HEIGHT.max(name_line_height);
        let two_line_height: f32 = NAME_HEIGHT.max(name_line_height * 2.0);
        let mut line_rows: Vec<u32> = Vec::new();
        let mut line_tops: Vec<f32> = Vec::new();
        let mut top: f32 = 0.0;
        // How much of the open line is taken,
        // and how tall it is;
        // `None` while no line is open.
        let mut open: Option<(f32, f32)> = None;
        for (at, row) in rows.rows.iter().enumerate() {
            let position: u32 = u32::try_from(at).unwrap_or(u32::MAX);
            if !row.section_start {
                let width: f32 = row_width(rows.widths[at], line_width);
                let height: f32 = name_row_height(
                    rows.widths[at],
                    line_width,
                    one_line_height,
                    two_line_height,
                );
                if let Some((used, line_height)) = open
                    && used + SPACING + width <= line_width
                {
                    open = Some((used + SPACING + width, line_height.max(height)));
                    continue;
                }
                if let Some((_used, line_height)) = open {
                    top += line_height;
                }
                line_rows.push(position);
                line_tops.push(top);
                open = Some((width, height));
                continue;
            }
            if let Some((_used, line_height)) = open {
                top += line_height;
            }
            line_rows.push(position);
            line_tops.push(top);
            let gap: f32 = if at > 0 { SECTION_GAP } else { 0.0 };
            // A heading fills its line, so the name after it starts another.
            top += gap + heading_height;
            open = None;
        }
        if let Some((_used, line_height)) = open {
            top += line_height;
        }
        line_tops.push(top);
        return Self {
            line_rows,
            line_tops,
            line_width,
            heading_height,
            name_line_height,
            one_line_height,
            two_line_height,
        };
    }

    /// Height of all the lines together.
    pub(crate) fn height(&self) -> f32 {
        return self.line_tops.last().copied().unwrap_or(0.0).round();
    }

    /// The line that holds a row.
    fn line_of(
        &self,
        row: usize,
    ) -> usize {
        let wanted: u32 = u32::try_from(row).unwrap_or(u32::MAX);
        let after: usize = match self.line_rows.binary_search(&wanted) {
            Ok(line) => line + 1,
            Err(line) => line,
        };
        return after.saturating_sub(1);
    }

    /// Top edge of the line that holds `row`,
    /// rounded as the window rounds it.
    /// What:
    /// `row_top` answers the drawn top of the line of this row within the whole content.
    /// Why:
    /// the rail follow needs where a cell's heading and its last name are drawn without building the rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rowTop(row: number): number { return Math.round(lineTops[lineOf(row)]); }
    /// ```
    pub(crate) fn row_top(
        &self,
        row: usize,
    ) -> f32 {
        return self.line_tops[self.line_of(row)].round();
    }

    /// The rows of every line that crosses the stretch from `top` to `bottom`,
    /// out of `row_count` rows.
    pub(crate) fn rows_between(
        &self,
        top: f32,
        bottom: f32,
        row_count: usize,
    ) -> Range<usize> {
        let lines: usize = self.line_rows.len();
        // The first line that ends below `top`, and the first that starts at or below `bottom`.
        let from: usize = count_below(&self.line_tops[1..], top, true);
        let to: usize = count_below(&self.line_tops[..lines], bottom, false);
        if from >= to {
            return 0..0;
        }
        let end: usize = match self.line_rows.get(to) {
            Some(row) => *row as usize,
            None => row_count,
        };
        return self.line_rows[from] as usize..end;
    }

    /// Gives one row's text top and bottom in the list's own pixels before any fold strip.
    /// What:
    /// the heading's letter starts below its gap and top padding,
    /// and a name's lines are centered in their target.
    /// Why:
    /// E3 measures glyphs,
    /// not row boxes,
    /// so the first row whose text touches a lying fold's band is the one that hops.
    pub(crate) fn row_text_bounds(
        &self,
        rows: Rows<'_>,
        row: usize,
    ) -> (f32, f32) {
        let place: Place = self.place(rows, row);
        if rows.rows[row].section_start {
            let gap: f32 = if row > 0 { SECTION_GAP } else { 0.0 };
            let top: f32 = place.y + gap + 8.0;
            return (top, place.y + place.height);
        }
        let two_lines: bool = rows.widths[row] + PADDING > self.line_width;
        let text_height: f32 = self.name_line_height * if two_lines { 2.0 } else { 1.0 };
        let top: f32 = place.y + (place.height - text_height).max(0.0) / 2.0;
        return (top, top + text_height);
    }

    /// Gives the first row a lying fold's strip starts before and how tall the strip is,
    /// or None when no row touches
    /// the band.
    /// What:
    /// the rows are grouped by the wrapped line they stand on,
    /// because names side by side on one line move together,
    /// and the shared tabletop rule finds the first line whose text touches the band.
    /// Why:
    /// the pane builds only the rows near the viewport,
    /// and the band has moved with the scroll into content pixels,
    /// so
    /// only the lines near the band need to be measured.
    pub(crate) fn fold_hop(
        &self,
        rows: Rows<'_>,
        band: Option<(f32, f32)>,
    ) -> Option<(usize, f32)> {
        let (band_top, band_bottom) = band?;
        if band_bottom <= band_top || rows.rows.is_empty() {
            return None;
        }
        let margin: f32 = self.heading_height.max(self.two_line_height) + SECTION_GAP + 8.0;
        let range: Range<usize> =
            self.rows_between(band_top - margin, band_bottom + margin, rows.rows.len());
        let mut blocks: Vec<(f32, f32)> = Vec::new();
        let mut starts: Vec<usize> = Vec::new();
        let mut current_line: Option<usize> = None;
        for row in range {
            let line: usize = self.line_of(row);
            let (top, bottom) = self.row_text_bounds(rows, row);
            if current_line != Some(line) {
                current_line = Some(line);
                starts.push(self.line_rows[line] as usize);
                blocks.push((top, bottom));
                continue;
            }
            let Some(last) = blocks.last_mut() else {
                continue;
            };
            last.0 = last.0.min(top);
            last.1 = last.1.max(bottom);
        }
        let (line_index, height) =
            music_player::fold::tabletop_row_hop(&blocks, (band_top, band_bottom))?;
        return Some((starts[line_index], height));
    }

    /// Where a row sits.
    /// The cost is the rows before it on its own line.
    pub(crate) fn place(
        &self,
        rows: Rows<'_>,
        row: usize,
    ) -> Place {
        let line: usize = self.line_of(row);
        // The window's layout puts every edge on a whole pixel, rounding the running total, so this does too.
        let y: f32 = self.line_tops[line].round();
        if rows.rows[row].section_start {
            return Place {
                x: 0.0,
                y,
                width: self.line_width,
                height: self.line_tops[line + 1].round() - y,
            };
        }
        let mut x: f32 = 0.0;
        for before in &rows.widths[self.line_rows[line] as usize..row] {
            x += row_width(*before, self.line_width) + SPACING;
        }
        return Place {
            x,
            y,
            width: row_width(rows.widths[row], self.line_width),
            height: name_row_height(
                rows.widths[row],
                self.line_width,
                self.one_line_height,
                self.two_line_height,
            ),
        };
    }
}

/// Unit tests in `flow_tests.rs`.
#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
