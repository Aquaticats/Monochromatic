//! Answers the picker pane's questions about the list it draws.
//!
//! What:
//! holds the list on this thread,
//! breaks it into lines at the width the pane asks for,
//! and installs the callbacks of `PickerLayout`.
//! Why:
//! the pane builds only the rows in view and asks for them while it draws,
//! so every answer comes from memory and costs a few comparisons,
//! except the one line breaking after the list or the width changed.

/// The held list.
use std::cell::RefCell;
/// The list and its lines,
/// shared with the screen state and between calls.
use std::sync::Arc;

/// Gives the window handle its `global` accessor.
use slint::{
    ComponentHandle,
    SharedString,
};

/// The row type the pane draws.
use crate::{
    AppWindow,
    FolderName,
    PickerLayout,
};

/// The list and the line breaking.
use super::data::PickerData;
/// The lines of the list.
use super::flow::{
    Flow,
    Rows,
    SECTION_GAP,
};
/// The rule that picks where the rail scrolls to show the letters in view.
use folder_rail::{
    RailLetterPlace,
    rail_offset_showing_letters,
};

/// The empty space under the last line of names.
const BOTTOM_INSET: f32 = 16.0;

/// The lying fold band as a pair,
/// or None when no band crosses the list.
fn band_of(
    top: f32,
    bottom: f32,
) -> Option<(f32, f32)> {
    if bottom > top {
        return Some((top, bottom));
    }
    return None;
}

/// Distance a row moves below a lying fold's band,
/// zero when its line misses the band.
fn row_shift(
    flow: &Flow,
    rows: Rows<'_>,
    row: usize,
    band: Option<(f32, f32)>,
) -> f32 {
    let Some((insert_before, height)) = flow.fold_hop(rows, band) else {
        return 0.0;
    };
    if row >= insert_before {
        return height;
    }
    return 0.0;
}

/// The list the pane draws and its lines at the last width asked for.
#[derive(Default)]
struct Drawn {
    /// The list.
    data: Arc<PickerData>,
    /// Its lines,
    /// once a width has asked.
    flow: Option<Arc<Flow>>,
}

thread_local! {
    /// The list this thread's window draws.
        static DRAWN: &'static RefCell<Drawn> = Box::leak(Box::new(RefCell::new(Drawn::default())));
}

/// This thread's cell of the list it draws.
fn drawn_cell() -> &'static RefCell<Drawn> {
    return DRAWN.with(Clone::clone);
}

/// What the lines are broken from.
fn rows_of(data: &PickerData) -> Rows<'_> {
    return Rows {
        widths: &data.widths,
        rows: &data.rows,
    };
}

/// The list and its lines at this width,
/// broken again only when the width or the heading height changed.
fn lines(
    line_width: f32,
    heading_height: f32,
    name_line_height: f32,
) -> (Arc<PickerData>, Arc<Flow>) {
    let mut drawn = drawn_cell().borrow_mut();
    if let Some(held) = &drawn.flow
        && held.line_width == line_width
        && held.heading_height == heading_height
        && held.name_line_height == name_line_height
    {
        return (Arc::clone(&drawn.data), Arc::clone(held));
    }
    let made: Arc<Flow> = Arc::new(Flow::new(
        rows_of(&drawn.data),
        line_width,
        heading_height,
        name_line_height,
    ));
    drawn.flow = Some(Arc::clone(&made));
    return (Arc::clone(&drawn.data), made);
}

/// Replaces the list,
/// with its lines when they were broken ahead,
/// and hands back the old ones so the caller decides where they are freed.
pub(crate) fn hold(
    data: Arc<PickerData>,
    flow: Option<Arc<Flow>>,
) -> (Arc<PickerData>, Option<Arc<Flow>>) {
    let mut drawn = drawn_cell().borrow_mut();
    let old_data = std::mem::replace(&mut drawn.data, data);
    let old_flow = std::mem::replace(&mut drawn.flow, flow);
    return (old_data, old_flow);
}

/// The width and heading height the pane last asked at,
/// with the name line height a build ahead is measured at,
/// for breaking the next list's lines ahead.
pub(crate) fn last_asked(name_line_height: f32) -> Option<(f32, f32, f32)> {
    let drawn = drawn_cell().borrow();
    let flow: &Arc<Flow> = drawn.flow.as_ref()?;
    return Some((flow.line_width, flow.heading_height, name_line_height));
}

/// Height of the whole content.
fn content_height(
    line_width: f32,
    heading_height: f32,
    name_line_height: f32,
    _generation: i32,
) -> f32 {
    let (_data, flow) = lines(line_width, heading_height, name_line_height);
    return flow.height() + BOTTOM_INSET;
}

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
fn rail_offset(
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

/// The rows the pane has to build:
/// those of the lines in view and one name's height around them.
fn built_rows(
    data: &PickerData,
    flow: &Flow,
    scroll: f32,
    view: f32,
) -> std::ops::Range<usize> {
    return flow.rows_between(
        scroll - flow.two_line_height,
        scroll + view + flow.two_line_height,
        data.rows.len(),
    );
}

/// How many rows the pane builds.
fn built_count(
    scroll: f32,
    view: f32,
    line_width: f32,
    heading_height: f32,
    name_line_height: f32,
    _generation: i32,
) -> i32 {
    let (data, flow) = lines(line_width, heading_height, name_line_height);
    return i32::try_from(built_rows(&data, &flow, scroll, view).len()).unwrap_or(i32::MAX);
}

/// The row the pane builds in slot `slot`.
fn built(
    slot: i32,
    scroll: f32,
    view: f32,
    line_width: f32,
    heading_height: f32,
    name_line_height: f32,
    band_top: f32,
    band_bottom: f32,
    _generation: i32,
) -> FolderName {
    let (data, flow) = lines(line_width, heading_height, name_line_height);
    let row: usize =
        built_rows(&data, &flow, scroll, view).start + usize::try_from(slot).unwrap_or(0);
    let Some(name) = data.rows.get(row) else {
        return FolderName::default();
    };
    let rows: Rows<'_> = rows_of(&data);
    let place = flow.place(rows, row);
    let shift: f32 = row_shift(&flow, rows, row, band_of(band_top, band_bottom));
    return FolderName {
        name: name.name.as_str().into(),
        section_start: name.section_start,
        heading: name.heading.as_str().into(),
        x: place.x,
        y: place.y,
        width: place.width,
        height: place.height,
        shift,
        place: place_of(&data, row),
    };
}

/// The ordinal the pane tells a screen reader for a row;
/// 0 for a heading,
/// which tells none.
fn place_of(
    data: &PickerData,
    row: usize,
) -> i32 {
    let Some(ordinal) = data.ordinal_of_row(row) else {
        return 0;
    };
    return i32::try_from(ordinal).unwrap_or(i32::MAX);
}

/// The row of a folder's name.
fn row_of_name(
    data: &PickerData,
    name: &str,
) -> Option<usize> {
    return data.row_of(data.ordinal_of(name)?);
}

/// Top of a folder's name,
/// or -1 when the list has no such folder.
fn name_top(
    name: SharedString,
    line_width: f32,
    heading_height: f32,
    name_line_height: f32,
    band_top: f32,
    band_bottom: f32,
    _generation: i32,
) -> f32 {
    let (data, flow) = lines(line_width, heading_height, name_line_height);
    let Some(row) = row_of_name(&data, &name) else {
        return -1.0;
    };
    let rows: Rows<'_> = rows_of(&data);
    return flow.place(rows, row).y + row_shift(&flow, rows, row, band_of(band_top, band_bottom));
}

/// Top of a cell's heading letter's line under its gap,
/// or -1 when the list has no such cell.
fn heading_top(
    key: SharedString,
    line_width: f32,
    heading_height: f32,
    name_line_height: f32,
    band_top: f32,
    band_bottom: f32,
    _generation: i32,
) -> f32 {
    let (data, flow) = lines(line_width, heading_height, name_line_height);
    let Some(row) = data.heading_row(&key) else {
        return -1.0;
    };
    let rows: Rows<'_> = rows_of(&data);
    let place = flow.place(rows, row);
    return place.y + place.height - heading_height
        + row_shift(&flow, rows, row, band_of(band_top, band_bottom));
}

/// Index of the rail cell above whose text a lying fold's strip goes,
/// or -1 when none touches the band.
fn rail_fold_insert(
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

/// How many folder names the list has,
/// which a screen reader is told beside each name's place.
fn name_count(_generation: i32) -> i32 {
    return i32::try_from(drawn_cell().borrow().data.name_count()).unwrap_or(i32::MAX);
}

/// Installs the callbacks on the window's `PickerLayout` once,
/// and tells its panes the list changed.
pub(crate) fn announce(app: &AppWindow) {
    let layout = app.global::<PickerLayout>();
    if !layout.get_wired() {
        layout.on_content_height(content_height);
        layout.on_built_count(built_count);
        layout.on_built(built);
        layout.on_name_top(name_top);
        layout.on_heading_top(heading_top);
        layout.on_name_count(name_count);
        layout.on_rail_offset(rail_offset);
        layout.on_rail_fold_insert(rail_fold_insert);
        layout.set_wired(true);
    }
    layout.set_generation(layout.get_generation().wrapping_add(1));
}
