//! The folder rail's answers about the letters in view and the lying fold's strip.
//!
//! What:
//! `visible_letters` finds the first and last rail cell whose heading or names overlap the visible part of the list,
//! `rail_offset` hands their drawn bounds to the shared follow rule,
//! and `rail_fold_insert` says above which rail cell a lying fold's strip goes.
//! Why:
//! the pane stays free of the rail rule itself,
//! and the rule sees the same positions and sizes on every screen that calls it.

/// The rule that picks where the rail scrolls to show the letters in view.
use folder_rail::{
    RailLetterPlace,
    rail_offset_showing_letters,
};

/// The list and the line breaking.
use super::data::PickerData;
/// The held list,
/// its line breaking and the fold band's row shift.
use super::drawn_list::{
    band_of,
    drawn_cell,
    lines,
    row_shift,
    rows_of,
};
/// The lines of the list.
use super::flow::{
    Flow,
    Rows,
    SECTION_GAP,
};

/// The letters whose heading or names overlap the visible part of the names list.
/// What:
/// `visible_letters` returns the first and last rail cell indices in view,
/// or `None` when no cell touches the stretch from `scroll` to `scroll + view`.
/// Why:
/// the rail rule needs the ends of the letters a person can see,
/// and the cell rows are already ordered so one walk over the cells answers them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visibleLetters(data, flow, scroll, view): [number, number] | null
/// ```
fn visible_letters(
    data: &PickerData,
    flow: &Flow,
    scroll: f32,
    view: f32,
    band: Option<(f32, f32)>,
) -> Option<(usize, usize)> {
    let view_top: f32 = scroll;
    let view_bottom: f32 = scroll + view;
    let rows: Rows<'_> = rows_of(data);
    let mut first: Option<usize> = None;
    let mut last: Option<usize> = None;
    for (index, cell) in data.cells.iter().enumerate() {
        let Some(heading_row) = data.heading_row(&cell.key) else {
            continue;
        };
        // What:
        // `next_heading` is the row of the next cell's heading, or the row count after the last cell.
        // Why:
        // the row before it is this cell's last name row, whose bottom is the cell's drawn bottom.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nextHeading = data.cells[index + 1] ? data.headingRow(data.cells[index + 1].key) : data.rows.length;
        // ```
        let next_heading: usize = match data.cells.get(index + 1) {
            Some(next) => data.heading_row(&next.key).unwrap_or(data.rows.len()),
            None => data.rows.len(),
        };
        // What:
        // `last_row` is the last row of this cell, or its heading when it has no name row after it.
        // Why:
        // its bottom is the bottom of the last thing the names list draws for this letter.
        let last_row: usize = next_heading.saturating_sub(1).max(heading_row);
        // What:
        // `top` is the heading label's top, below the gap above a later cell and its 8 px top padding.
        // Why:
        // the 16 px section gap and 8 px heading padding are not part of the letter's heading that a person sees.
        let gap: f32 = if heading_row > 0 { SECTION_GAP } else { 0.0 };
        let top: f32 =
            flow.row_top(heading_row) + gap + 8.0 + row_shift(flow, rows, heading_row, band);
        // What:
        // `bottom` is the bottom of the cell's last name target.
        // Why:
        // a name is in view while any part of its 48 px target overlaps the names viewport.
        let bottom: f32 =
            flow.row_top(last_row) + flow.two_line_height + row_shift(flow, rows, last_row, band);
        if bottom > view_top && top < view_bottom {
            if first.is_none() {
                first = Some(index);
            }
            last = Some(index);
        }
    }
    return first.zip(last);
}

/// New offset of the rail that shows the letters in view whole,
/// from the rail's drawn positions.
/// What:
/// `rail_offset` asks the list for the letter ends in view,
/// builds each rail cell's drawn bounds from the cell height the pane draws,
/// and hands them to the shared follow rule.
/// Why:
/// the pane stays free of the rule itself,
/// and the rule sees the same positions and sizes on every screen that calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function railOffset(scroll, view, lineWidth, headingHeight, nameHeight, railOffset, railHeight, cellHeight): number
/// ```
pub(super) fn rail_offset(
    scroll: f32,
    view: f32,
    line_width: f32,
    heading_height: f32,
    name_line_height: f32,
    band_top: f32,
    band_bottom: f32,
    _generation: i32,
    rail_offset: f32,
    rail_height: f32,
    cell_height: f32,
) -> f32 {
    let (data, flow) = lines(line_width, heading_height, name_line_height);
    let visible: Option<(usize, usize)> =
        visible_letters(&data, &flow, scroll, view, band_of(band_top, band_bottom));
    let (first, last): (i32, i32) = match visible {
        Some((first_at, last_at)) => (
            i32::try_from(first_at).unwrap_or(i32::MAX),
            i32::try_from(last_at).unwrap_or(i32::MAX),
        ),
        None => (-1, -1),
    };
    // What:
    // `places` holds the drawn top and bottom of every rail cell, in rail order and whole pixels.
    // Why:
    // the rule takes each cell's drawn place, so it never assumes an even pitch.
    let cell_px: i32 = cell_height.round() as i32;
    let mut places: Vec<RailLetterPlace> = Vec::with_capacity(data.cells.len());
    for at in 0..data.cells.len() {
        let top_px: i32 = i32::try_from(at)
            .unwrap_or(i32::MAX)
            .saturating_mul(cell_px);
        places.push(RailLetterPlace {
            top_px,
            bottom_px: top_px.saturating_add(cell_px),
        });
    }
    let offset_px: i32 = rail_offset.round() as i32;
    let height_px: i32 = rail_height.round() as i32;
    return rail_offset_showing_letters(first, last, &places, offset_px, height_px) as f32;
}

/// Index of the rail cell above whose text a lying fold's strip goes,
/// or -1 when none touches the band.
pub(super) fn rail_fold_insert(
    rail_top: f32,
    band_top: f32,
    band_bottom: f32,
    cell_height: f32,
    text_inset: f32,
    text_height: f32,
    _generation: i32,
) -> i32 {
    let Some(band) = band_of(band_top, band_bottom) else {
        return -1;
    };
    let count: usize = drawn_cell().borrow().data.cells.len();
    if count == 0 || cell_height <= 0.0 {
        return -1;
    }
    let mut bounds: Vec<(f32, f32)> = Vec::with_capacity(count);
    for at in 0..count {
        let top: f32 = rail_top + at as f32 * cell_height + text_inset;
        bounds.push((top, top + text_height));
    }
    return match music_player::fold::tabletop_row_hop(&bounds, band) {
        Some((insert, _height)) => i32::try_from(insert).unwrap_or(i32::MAX),
        None => -1,
    };
}
