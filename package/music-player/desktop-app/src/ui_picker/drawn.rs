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
    NAME_HEIGHT,
    Rows,
};

/// The empty space under the last line of names.
const BOTTOM_INSET: f32 = 16.0;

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
    static DRAWN: RefCell<Drawn> = RefCell::new(Drawn::default());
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
) -> (Arc<PickerData>, Arc<Flow>) {
    return DRAWN.with_borrow_mut(|drawn| {
        let held: Option<Arc<Flow>> = drawn
            .flow
            .as_ref()
            .filter(|flow| return flow.line_width == line_width && flow.heading_height == heading_height)
            .cloned();
        let flow: Arc<Flow> = held.unwrap_or_else(|| {
            let made = Arc::new(Flow::new(rows_of(&drawn.data), line_width, heading_height));
            drawn.flow = Some(Arc::clone(&made));
            return made;
        });
        return (Arc::clone(&drawn.data), flow);
    });
}

/// Replaces the list,
/// with its lines when they were broken ahead,
/// and hands back the old ones so the caller decides where they are freed.
pub(crate) fn hold(
    data: Arc<PickerData>,
    flow: Option<Arc<Flow>>,
) -> (Arc<PickerData>, Option<Arc<Flow>>) {
    return DRAWN.with_borrow_mut(|drawn| {
        let old_data = std::mem::replace(&mut drawn.data, data);
        let old_flow = std::mem::replace(&mut drawn.flow, flow);
        return (old_data, old_flow);
    });
}

/// The width and heading height the pane last asked at,
/// for breaking the next list's lines ahead.
pub(crate) fn last_asked() -> Option<(f32, f32)> {
    return DRAWN.with_borrow(|drawn| {
        return drawn.flow.as_ref().map(|flow| return (flow.line_width, flow.heading_height));
    });
}

/// Height of the whole content.
fn content_height(
    line_width: f32,
    heading_height: f32,
    _generation: i32,
) -> f32 {
    let (_data, flow) = lines(line_width, heading_height);
    return flow.height() + BOTTOM_INSET;
}

/// The rows the pane has to build:
/// those of the lines in view and one line's height around them,
/// and the row under the keyboard ring when it is elsewhere.
fn built_rows(
    data: &PickerData,
    flow: &Flow,
    scroll: f32,
    view: f32,
    ring: &str,
) -> (std::ops::Range<usize>, Option<usize>) {
    let seen = flow.rows_between(scroll - NAME_HEIGHT, scroll + view + NAME_HEIGHT, data.rows.len());
    let ringed: Option<usize> = data
        .ordinal_of(ring)
        .and_then(|ordinal| return data.row_of(ordinal))
        .filter(|row| return !seen.contains(row));
    return (seen, ringed);
}

/// How many rows the pane builds.
fn built_count(
    scroll: f32,
    view: f32,
    line_width: f32,
    heading_height: f32,
    ring: SharedString,
    _generation: i32,
) -> i32 {
    let (data, flow) = lines(line_width, heading_height);
    let (seen, ringed) = built_rows(&data, &flow, scroll, view, &ring);
    return i32::try_from(seen.len() + usize::from(ringed.is_some())).unwrap_or(i32::MAX);
}

/// The row the pane builds in slot `slot`.
/// The ringed row outside the view takes its place in the list order,
/// so a screen reader meets the names in order.
fn built(
    slot: i32,
    scroll: f32,
    view: f32,
    line_width: f32,
    heading_height: f32,
    ring: SharedString,
    _generation: i32,
) -> FolderName {
    let (data, flow) = lines(line_width, heading_height);
    let (seen, ringed) = built_rows(&data, &flow, scroll, view, &ring);
    let mut at: usize = usize::try_from(slot).unwrap_or(0);
    let row: usize = match ringed {
        Some(ringed) if ringed < seen.start => {
            if at == 0 {
                ringed
            } else {
                at -= 1;
                seen.start + at
            }
        }
        Some(ringed) if at >= seen.len() => ringed,
        _ => seen.start + at,
    };
    let Some(name) = data.rows.get(row) else {
        return FolderName::default();
    };
    let place = flow.place(rows_of(&data), row);
    return FolderName {
        name: name.name.as_str().into(),
        section_start: name.section_start,
        heading: name.heading.as_str().into(),
        x: place.x,
        y: place.y,
        width: place.width,
        height: place.height,
        place: data.ordinal_of_row(row).and_then(|ordinal| return i32::try_from(ordinal).ok()).unwrap_or(0),
    };
}

/// Top of a folder's name,
/// or -1 when the list has no such folder.
fn name_top(
    name: SharedString,
    line_width: f32,
    heading_height: f32,
    _generation: i32,
) -> f32 {
    let (data, flow) = lines(line_width, heading_height);
    let Some(row) = data.ordinal_of(&name).and_then(|ordinal| return data.row_of(ordinal)) else {
        return -1.0;
    };
    return flow.place(rows_of(&data), row).y;
}

/// Top of a cell's heading letter's line under its gap,
/// or -1 when the list has no such cell.
fn heading_top(
    key: SharedString,
    line_width: f32,
    heading_height: f32,
    _generation: i32,
) -> f32 {
    let (data, flow) = lines(line_width, heading_height);
    let Some(row) = data.heading_row(&key) else {
        return -1.0;
    };
    let place = flow.place(rows_of(&data), row);
    return place.y + place.height - heading_height;
}

/// How many folder names the list has,
/// which a screen reader is told beside each name's place.
fn name_count(_generation: i32) -> i32 {
    return DRAWN.with_borrow(|drawn| return i32::try_from(drawn.data.name_count()).unwrap_or(i32::MAX));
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
        layout.set_wired(true);
    }
    layout.set_generation(layout.get_generation().wrapping_add(1));
}
