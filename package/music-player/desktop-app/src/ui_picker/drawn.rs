//! Answers the picker pane's questions about the rows and names it draws,
//! and installs the callbacks of `PickerLayout`.
//!
//! What:
//! `built_rows`,
//! `built_count` and `built` answer which rows are in view and where,
//! `name_top`,
//! `heading_top` and `name_count` answer where a name or heading sits and how many names there are,
//! `content_height` gives the height of the whole content,
//! and `announce` installs these callbacks on the window once.
//! The sibling files hold the held list and its lines (`drawn_list`),
//! and the rail's answers (`rail_answers`),
//! in that order.
//! Why:
//! the pane builds only the rows in view and asks for them while it draws,
//! so the answers come from memory and the shared line breaking,
//! and the pane stays free of the rail rule itself.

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
/// The held list,
/// its line breaking and the fold band's row shift.
use super::drawn_list::{
    band_of,
    drawn_cell,
    lines,
    row_shift,
    rows_of,
};
/// The width and heading height the pane last asked at,
/// with the name line height a build ahead is measured at.
pub(crate) use super::drawn_list::{
    hold,
    last_asked,
};
/// The lines of the list.
use super::flow::{
    Flow,
    Rows,
};
/// The rail's answer about the letters in view and a lying fold's strip.
use super::rail_answers::{
    rail_fold_insert,
    rail_offset,
};

/// The empty space under the last line of names.
const BOTTOM_INSET: f32 = 16.0;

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
