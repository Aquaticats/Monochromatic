//! Breaking a Search result's name and folder into two lines at most (D207).
//!
//! What:
//! `wrap_name` breaks one name into at most two lines at the current font size and width,
//! and `clear_cache` forgets the measurements when Search opens or closes.
//! The sibling files hold the measuring of names (`measured_name_clusters`),
//! the cutting of styled pieces (`split_result_pieces`),
//! and the line break decision (`break_into_two_lines`),
//! in that order.
//! Why:
//! `ui/search.slint` draws a result line as pieces side by side so the matched part can have its fill,
//! and pieces do not wrap,
//! so the line break must be decided here with the same font and size.
//! Widths are kept by name while Search is open,
//! because results change with every letter typed.

/// Decides where the first line ends and where a cut second line stops.
mod break_into_two_lines;
/// Shapes names with the window's fonts and keeps the measurements.
mod measured_name_clusters;
/// Cuts styled pieces to one line's byte range and appends the ellipsis,
/// and holds the laid-out name the Search page draws.
mod split_result_pieces;

/// One piece of a result line,
/// plain or emphasized.
use crate::ui_search_model::Segment;

/// One name laid out for the Search page,
/// with the pieces of its first line,
/// its second line and whether it was cut.
pub(crate) use self::split_result_pieces::WrappedName;

/// Forgets every measured name;
/// called when Search opens or closes.
pub(crate) fn clear_cache() {
    *measured_name_clusters::cache_cell().borrow_mut() = None;
}

/// What:
/// `wrap_name` breaks one Search name into at most two lines at the current font size and width.
/// Why:
/// the Search page draws pieces side by side and cannot wrap them;
/// this decides where each line ends and where an ellipsis cuts a name that needs more than two lines.
pub(crate) fn wrap_name(
    name: &str,
    pieces: &[Segment],
    size_px: f32,
    available_width: f32,
) -> WrappedName {
    let slot: &std::cell::RefCell<Option<measured_name_clusters::SearchWrapCache>> =
        measured_name_clusters::cache_cell();
    let mut borrow = slot.borrow_mut();
    let held: &mut measured_name_clusters::SearchWrapCache =
        borrow.get_or_insert_with(measured_name_clusters::new_cache);
    return break_into_two_lines::wrap_in_cache(held, name, pieces, size_px, available_width);
}
