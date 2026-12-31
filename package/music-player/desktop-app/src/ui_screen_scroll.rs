//! Scroll requests for the track list:
//! which projection scrolls the list,
//! and to which row.
//!
//! What:
//! `decide_scroll_request` says which request,
//! if any,
//! one projection gets,
//! and `scroll_offset_for` turns a request into the y offset the list scrolls to.
//! Why:
//! the list scrolls only when asked.
//! A change of the playing track alone never scrolls,
//! so a click on a row leaves the scroll position where it is.

/// Imports the row type and the current row lookup.
use crate::ui_screen_rows::{
    ListRow,
    current_row_position,
};
/// Imports the state and the view that a scroll decision compares.
use crate::ui_screen_view::{
    ScreenState,
    ScreenView,
};

/// Least height of a track row without a second line at 100 percent,
/// in logical pixels.
/// Mirrors the 48 px touch target in `row-min-height` of `ui/tracks.slint`.
const ROW_MIN_HEIGHT_PX: f32 = 48.0;
/// Least height of a track row with a second line at 100 percent,
/// in logical pixels.
/// Mirrors `row-two-line-height` in `ui/tracks.slint`.
const ROW_TWO_LINE_HEIGHT_PX: f32 = 72.0;
/// Height of a subfolder header at 100 percent,
/// in logical pixels.
/// Mirrors `header-height` in `ui/tracks.slint`.
const HEADER_HEIGHT_PX: f32 = 58.0;

/// What:
/// `TrackTextMetrics` holds the three text sizes and the three line heights the track list draws with,
/// at the current system text scale and text size setting.
/// Why:
/// a row's height follows the lines its texts wrap onto,
/// so every row measurement needs the sizes and line heights the drawn texts use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackTextMetrics = { titleSize: number; smallSize: number; labelSize: number;
///   titleLine: number; smallLine: number; labelLine: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackTextMetrics {
    /// Font size of a track title in logical pixels.
    pub title_size: f32,
    /// Font size of the caption line and of a subfolder's count line.
    pub small_size: f32,
    /// Font size of a subfolder heading's name.
    pub label_size: f32,
    /// Height of one title line.
    pub title_line: f32,
    /// Height of one caption line.
    pub small_line: f32,
    /// Height of one subfolder heading name line.
    pub label_line: f32,
}

/// What:
/// `RowLines` holds how many lines a row's title and second line take,
/// capped at the two lines the row shows.
/// Why:
/// the row height is the sum of those line heights plus the row's padding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RowLines = { title: number; supporting: number };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowLines {
    /// Lines the title (or subfolder heading) takes,
    /// 1 or 2;
    /// 0 for an empty text.
    pub title: u8,
    /// Lines the supporting line (or count line) takes,
    /// 0 when empty,
    /// otherwise 1 or 2.
    pub supporting: u8,
    /// Whether the title needs more than two lines and so ends in an ellipsis on the second.
    pub title_cut: bool,
    /// Whether the supporting line needs more than two lines and so ends in an ellipsis on the second.
    pub supporting_cut: bool,
}

/// What:
/// `track_text_metrics` gives the track list's text sizes and line heights at the current scale and setting.
/// Why:
/// the Rust row measurement and `ui/tracks.slint` must start from one size table and one title size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackTextMetrics(): TrackTextMetrics { ... }
/// ```
pub fn track_text_metrics() -> TrackTextMetrics {
    let factor: f32 = crate::ui_text_scale::factor();
    let table: [f32; 9] = music_player::text_scale::table_for_factor(factor);
    let title_px: f32 = crate::ui_screen::read_state(|state| {
        return f32::from(
            state
                .text_sizes
                .get(music_player::text_size::TextElement::TrackTitle),
        );
    });
    // The title size after the system table, as `Sp.of(TextSize.track-title / 1px)` is in the markup.
    let title_size: f32 = music_player::text_scale::scaled_px(title_px, &table);
    // The caption and subfolder name sizes, the fixed 12 and 14 pixel base sizes of `Theme`.
    let small_size: f32 = music_player::text_scale::scaled_px(12.0, &table);
    let label_size: f32 = music_player::text_scale::scaled_px(14.0, &table);
    return TrackTextMetrics {
        title_size,
        small_size,
        label_size,
        title_line: (title_size * 1.3).max(24.0),
        small_line: small_size * 4.0 / 3.0,
        label_line: label_size * 10.0 / 7.0,
    };
}

/// What:
/// `track_row_heights_px` gives the three row heights of one-line rows at the current scale and setting.
/// Why:
/// the pure unit tests and the unchanged single-line rows use the same least heights the markup gives them.
///
pub fn track_row_heights_px() -> (f32, f32, f32) {
    let metrics: TrackTextMetrics = track_text_metrics();
    let row_min: f32 = ROW_MIN_HEIGHT_PX.max(text_height_px(1, metrics.title_line));
    let row_two_line: f32 = ROW_TWO_LINE_HEIGHT_PX.max(
        12.0 + text_height_px(1, metrics.title_line) + 2.0 + text_height_px(1, metrics.small_line),
    );
    let header: f32 = HEADER_HEIGHT_PX.max(
        16.0 + text_height_px(1, metrics.label_line)
            + 2.0
            + text_height_px(1, metrics.small_line)
            + 4.0,
    );
    return (row_min, row_two_line, header);
}

/// What:
/// `text_height_px` gives the drawn height of `lines` lines of a text with line height `line`.
/// Why:
/// Slint rounds a text's preferred height up to a whole pixel,
/// so the row geometry does the same to agree with the drawn text box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textHeightPx = (lines: number, line: number): number =>
///   lines === 0 ? 0 : Math.ceil(lines * line);
/// ```
pub fn text_height_px(
    lines: u8,
    line: f32,
) -> f32 {
    if lines == 0 {
        return 0.0;
    }
    return (f32::from(lines) * line).ceil();
}

/// What:
/// `row_height_with_lines` gives the height of one list row from what its kind and its lines need.
/// Why:
/// a one-line name keeps the row height it always had,
/// a wrapped name grows the row by the line it added,
/// and the least heights stay the touch targets and spacing rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowHeightWithLines = (row: ListRow, lines: RowLines, m: TrackTextMetrics): number => { ... };
/// ```
pub fn row_height_with_lines(
    row: &ListRow,
    lines: RowLines,
    metrics: &TrackTextMetrics,
) -> f32 {
    if row.kind == 1 {
        let name_height: f32 = text_height_px(lines.title.max(1), metrics.label_line);
        let count_height: f32 = if row.supporting.is_empty() {
            0.0
        } else {
            text_height_px(lines.supporting.max(1), metrics.small_line)
        };
        return HEADER_HEIGHT_PX.max(16.0 + name_height + 2.0 + count_height + 4.0);
    }
    let title_height: f32 = text_height_px(lines.title.max(1), metrics.title_line);
    if row.supporting.is_empty() {
        // What:
        // `top_padding` is the 12 px a row takes before its title once the title starts a second line.
        // Why:
        // a single line stays centered in the 48 px target, while two title lines need the 12 px offset above them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const topPadding = lines.title > 1 ? 12 : 0;
        // ```
        let top_padding: f32 = if lines.title > 1 { 12.0 } else { 0.0 };
        return ROW_MIN_HEIGHT_PX.max(top_padding + title_height);
    }
    let supporting_height: f32 = text_height_px(lines.supporting.max(1), metrics.small_line);
    return ROW_TWO_LINE_HEIGHT_PX.max(12.0 + title_height + 2.0 + supporting_height);
}

/// What:
/// `row_heights_with_lines` gives the height of every row from the lines each row measured.
/// Why:
/// the scroll offsets of the whole list are the running sums of these heights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowHeightsWithLines = (rows: ListRow[], lines: RowLines[], m: TrackTextMetrics): number[] =>
///   rows.map((row, i) => rowHeightWithLines(row, lines[i] ?? {title: 1, supporting: row.supporting === "" ? 0 : 1}, m));
/// ```
pub fn row_heights_with_lines(
    rows: &[ListRow],
    lines: &[RowLines],
    metrics: &TrackTextMetrics,
) -> Vec<f32> {
    let mut heights: Vec<f32> = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let row_lines: RowLines = lines.get(index).copied().unwrap_or(RowLines {
            title: 1,
            supporting: u8::from(!row.supporting.is_empty()),
            title_cut: false,
            supporting_cut: false,
        });
        heights.push(row_height_with_lines(row, row_lines, metrics));
    }
    return heights;
}

/// What:
/// `row_tops_with_lines` gives where every row starts from the lines each row measured.
/// Why:
/// the pane places its first built row at a top from this list,
/// and a binary search answers it for any scroll offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowTopsWithLines = (rows: ListRow[], lines: RowLines[], m: TrackTextMetrics): number[] => { ... };
/// ```
pub fn row_tops_with_lines(
    rows: &[ListRow],
    lines: &[RowLines],
    metrics: &TrackTextMetrics,
) -> Vec<f32> {
    let mut tops: Vec<f32> = Vec::with_capacity(rows.len() + 1);
    let mut top: f32 = 0.0;
    tops.push(top);
    for (row, row_lines) in rows.iter().zip(lines) {
        top += row_height_with_lines(row, *row_lines, metrics);
        tops.push(top);
    }
    if lines.len() < rows.len() {
        for row in rows.iter().skip(lines.len()) {
            top += row_height_with_lines(
                row,
                RowLines {
                    title: 1,
                    supporting: u8::from(!row.supporting.is_empty()),
                    title_cut: false,
                    supporting_cut: false,
                },
                metrics,
            );
            tops.push(top);
        }
    }
    return tops;
}

/// What:
/// `ScrollRequest` names why the track list scrolls on one projection.
/// Why:
/// each reason brings a different row to the top,
/// and a projection without a reason leaves the list alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScrollRequest = "top" | "playingRow" | "playingFolder";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollRequest {
    /// Scroll to the start of the folder.
    Top,
    /// Scroll so the playing row is at the top.
    PlayingRow,
    /// Scroll so the subfolder header above the playing row is at the top,
    /// or the start of the folder when the playing track sits directly in it.
    PlayingFolder,
}

/// What:
/// `ScrollInput` holds what one projection knows when it decides whether the list scrolls.
/// Why:
/// the decision reads only these values,
/// so the page and playing-track rules can be tested without a window.
pub struct ScrollInput<'a> {
    /// The explicit request set since the last projection,
    /// or None.
    pub pending: Option<ScrollRequest>,
    /// Identity of the page shown by the last projection that had rows,
    /// or None before any such projection.
    pub previous_page_key: Option<&'a str>,
    /// Identity of the page this projection shows.
    pub page_key: &'a str,
    /// Whether this projection has no rows to show.
    pub rows_empty: bool,
    /// Whether one of the rows shown is the playing track.
    pub playing_row_shown: bool,
    /// Whether the startup reveal has happened or the user has already acted.
    pub startup_done: bool,
}

/// What:
/// `row_height_px` gives the height of one list row,
/// from the same rules as the track list in `ui/tracks.slint`.
/// Why:
/// the scroll offset of a row is the sum of the heights above it,
/// and the list does not report its layout back.
pub fn row_height_px(row: &ListRow) -> f32 {
    let metrics: TrackTextMetrics = track_text_metrics();
    return row_height_with_lines(
        row,
        RowLines {
            title: 1,
            supporting: u8::from(!row.supporting.is_empty()),
            title_cut: false,
            supporting_cut: false,
        },
        &metrics,
    );
}

/// What:
/// `row_offset_px` gives the distance from the top of the list to the top of the row at `index`.
/// Why:
/// the list scrolls by offset,
/// and only the rows above `index` decide where that row starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowOffsetPx = (rows: ListRow[], index: number): number =>
///   rows.slice(0, index).reduce((sum, row) => sum + rowHeightPx(row), 0);
/// ```
pub fn row_offset_px(
    rows: &[ListRow],
    index: usize,
) -> f32 {
    return rows.iter().take(index).map(row_height_px).sum();
}

/// What:
/// `row_tops_px` gives the distance from the top of the list to the top of every row,
/// and one more entry for the end of the last row,
/// which is the height of the whole content.
/// Why:
/// the pane builds only the rows on screen,
/// so it asks for the row at a scroll offset and for where a row starts;
/// one pass over the rows answers both with a binary search however long the list is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowTopsPx = (rows: ListRow[]): number[] => {
///   const tops = [0];
///   for (const row of rows) tops.push(tops[tops.length - 1] + rowHeightPx(row));
///   return tops;
/// };
/// ```
pub fn row_tops_px(rows: &[ListRow]) -> Vec<f32> {
    let mut tops = Vec::with_capacity(rows.len() + 1);
    let mut top = 0.0_f32;
    tops.push(top);
    for row in rows {
        top += row_height_px(row);
        tops.push(top);
    }
    return tops;
}

/// What:
/// `row_at_px` gives the index of the row that contains `offset` pixels from the top of the list,
/// clamped to the first and last row,
/// or 0 for an empty list.
/// Why:
/// the pane's first built row is the one at the top of its viewport;
/// an offset above the list (a bounce) is the first row and one below the end is the last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowAtPx = (tops: number[], offset: number): number =>
///   Math.max(0, Math.min(tops.length - 2, upperBound(tops, offset) - 1));
/// ```
pub fn row_at_px(
    tops: &[f32],
    offset: f32,
) -> usize {
    let rows = tops.len().saturating_sub(1);
    if rows == 0 {
        return 0;
    }
    let mut low: usize = 0;
    let mut high: usize = tops.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        if tops[middle] <= offset {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    let after = low;
    return after.saturating_sub(1).min(rows - 1);
}

/// What:
/// `top_of_px` gives where the row at `index` starts,
/// or the end of the content for an index past the last row.
/// Why:
/// the pane places its first built row at this distance from the top of the content.
pub fn top_of_px(
    tops: &[f32],
    index: usize,
) -> f32 {
    return match tops.get(index) {
        Some(top) => *top,
        None => match tops.last() {
            Some(last) => *last,
            None => 0.0,
        },
    };
}

/// What:
/// `playing_position` gives the list index of the playing row,
/// or None when no row on this page plays.
/// Why:
/// `current_row_position` reports -1 for no row,
/// and the scroll code needs an index it can use or skip.
fn playing_position(rows: &[ListRow]) -> Option<usize> {
    return usize::try_from(current_row_position(rows)).ok();
}

/// What:
/// `folder_position` gives the list index of the subfolder header above the playing row,
/// or 0 when the playing track sits directly in the folder or nothing plays.
/// Why:
/// a track directly in the folder has no header above it,
/// and the folder then begins at the top of the list.
fn folder_position(rows: &[ListRow]) -> usize {
    let Some(playing) = playing_position(rows) else {
        return 0;
    };
    let mut folder: usize = 0;
    for (at, row) in rows.iter().enumerate().take(playing + 1) {
        if row.kind == 1 {
            folder = at;
        }
    }
    return folder;
}

/// What:
/// `scroll_offset_for` gives the y offset the list scrolls to for one request.
/// Why:
/// Top is the start of the list,
/// and the other requests bring their row to the top;
/// a request whose row is missing scrolls to the start of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scrollOffsetFor = (request: ScrollRequest, rows: ListRow[]): number => { ... };
/// ```
pub fn scroll_offset_for(
    request: ScrollRequest,
    rows: &[ListRow],
) -> f32 {
    let heights: Vec<f32> = rows.iter().map(row_height_px).collect();
    return scroll_offset_for_heights(request, rows, &heights);
}

/// What:
/// `row_offset_px_from_heights` gives the distance from the top of the list to the top of the row at `index`,
/// summing the measured heights of the rows above it.
/// Why:
/// a wrapped name changes the heights of the rows below it,
/// so the offsets must follow the measured row heights the pane draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowOffsetPxFromHeights = (heights: number[], index: number): number =>
///   heights.slice(0, index).reduce((sum, h) => sum + h, 0);
/// ```
pub fn row_offset_px_from_heights(
    heights: &[f32],
    index: usize,
) -> f32 {
    return heights.iter().take(index).sum();
}

/// What:
/// `scroll_offset_for_heights` gives the y offset the list scrolls to for one request,
/// using the measured height of every row.
/// Why:
/// a request brings a row to the top,
/// and the distance to that row is the sum of the measured heights above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scrollOffsetForHeights = (request: ScrollRequest, rows: ListRow[], heights: number[]): number => { ... };
/// ```
pub fn scroll_offset_for_heights(
    request: ScrollRequest,
    rows: &[ListRow],
    heights: &[f32],
) -> f32 {
    let target = match request {
        ScrollRequest::Top => 0,
        ScrollRequest::PlayingRow => playing_position(rows).unwrap_or(0),
        ScrollRequest::PlayingFolder => folder_position(rows),
    };
    return row_offset_px_from_heights(heights, target);
}

/// What:
/// `decide_scroll_request` picks the request for one projection.
/// Why:
/// an explicit request always wins.
/// Otherwise the first projection that shows the restored playing row reveals
/// it (the restore reports the track after the rows,
/// so the reveal waits for a playing row),
/// the first projection that has rows otherwise starts at the top,
/// a projection on a different page starts at the top,
/// and every other projection leaves the scroll position alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decideScrollRequest = (input: ScrollInput): ScrollRequest | null => { ... };
/// ```
pub fn decide_scroll_request(input: ScrollInput<'_>) -> Option<ScrollRequest> {
    if let Some(request) = input.pending {
        return Some(request);
    }
    if input.rows_empty {
        return None;
    }
    if !input.startup_done && input.playing_row_shown {
        return Some(ScrollRequest::PlayingRow);
    }
    return match input.previous_page_key {
        None => Some(ScrollRequest::PlayingRow),
        Some(previous) if previous != input.page_key => Some(ScrollRequest::Top),
        Some(_) => None,
    };
}

/// What:
/// `next_scroll_request` consumes the pending request,
/// decides this projection's request,
/// and records the page.
/// Why:
/// the pending request is used by exactly one projection,
/// and the page is recorded only once rows are shown,
/// so a list that is still empty at startup does not count as an earlier page.
pub fn next_scroll_request(
    state: &mut ScreenState,
    screen: &ScreenView,
) -> Option<ScrollRequest> {
    let mut playing_row_shown: bool = false;
    for row in &screen.rows {
        if row.kind == 0 && row.current {
            playing_row_shown = true;
            break;
        }
    }
    let request = decide_scroll_request(ScrollInput {
        pending: state.scroll_request.take(),
        previous_page_key: state.last_page_key.as_deref(),
        page_key: screen.page_key.as_str(),
        rows_empty: screen.rows.is_empty(),
        playing_row_shown,
        startup_done: state.startup_reveal_done,
    });
    if request == Some(ScrollRequest::PlayingRow) && playing_row_shown {
        state.startup_reveal_done = true;
    }
    if !screen.rows.is_empty() {
        state.last_page_key = Some(screen.page_key.clone());
    }
    return request;
}

/// Unit tests of `ui_screen_scroll`,
/// in the sidecar file `ui_screen_scroll_tests.rs`.
/// Role of the module:
/// scroll requests for the track list:
/// which projection scrolls the list,
/// and to which row.
#[cfg(test)]
#[path = "ui_screen_scroll_tests.rs"]
mod tests;
