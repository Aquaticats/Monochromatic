//! The list the folder picker draws on this thread,
//! its lines at the last width asked for,
//! and how a lying fold's band moves rows.
//!
//! What:
//! `hold` replaces the list and its lines,
//! `lines` breaks the list into lines again only when the width or a height changed,
//! `last_asked` gives the width and heading height a build ahead uses,
//! and `row_shift` gives how far a row moves below a lying fold's band.
//! Why:
//! the pane builds only the rows in view and asks for them while it draws,
//! so every answer must come from memory and cost a few comparisons,
//! except the one line breaking after the list or the width changed.

/// The held list.
use std::cell::RefCell;
/// The list and its lines,
/// shared with the screen state and between calls.
use std::sync::Arc;

/// The list and the line breaking.
use super::data::PickerData;
/// The lines of the list.
use super::flow::{
    Flow,
    Rows,
};

/// The lying fold band as a pair,
/// or None when no band crosses the list.
pub(super) fn band_of(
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
pub(super) fn row_shift(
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
pub(super) struct Drawn {
    /// The list.
    pub(super) data: Arc<PickerData>,
    /// Its lines,
    /// once a width has asked.
    flow: Option<Arc<Flow>>,
}

thread_local! {
    /// The list this thread's window draws.
        static DRAWN: &'static RefCell<Drawn> = Box::leak(Box::new(RefCell::new(Drawn::default())));
}

/// This thread's cell of the list it draws.
pub(super) fn drawn_cell() -> &'static RefCell<Drawn> {
    return DRAWN.with(Clone::clone);
}

/// What the lines are broken from.
pub(super) fn rows_of(data: &PickerData) -> Rows<'_> {
    return Rows {
        widths: &data.widths,
        rows: &data.rows,
    };
}

/// The list and its lines at this width,
/// broken again only when the width or the heading height changed.
pub(super) fn lines(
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
