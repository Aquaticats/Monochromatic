//! Scroll anchoring for Search results that are re-ranked while the user looks at them (D111).
//!
//! What:
//! `anchored_offset` computes the scroll offset that keeps the first visible row where it is on screen after the
//! result list is replaced by a refresh,
//! and `result_key` names a result so it can be found in the new list.
//! Why:
//! while a scan adds tracks the ranking changes under the user's eyes.
//! A tap lands on whatever row is under the finger,
//! so the row the user is about to tap must not move.
//! Rows above the viewport can change freely because they are out of sight;
//! rows below it follow the new ranking.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const offset = anchoredOffset(oldKeys, oldHeights, newKeys, newHeights, scrollTop); // like CSS overflow-anchor
//! ```

/// Imports the map type that maps each result key to its row position.
use std::collections::HashMap;

/// Imports the result types that are anchored.
use search_core::search_results::{
    SearchResult,
    SearchResultKind,
};

/// Least height of one result row at 100 percent,
/// in logical pixels.
/// Mirrors the 72 px floor in `search.slint`.
pub const SEARCH_MIN_ROW_HEIGHT_PX: f32 = 72.0;

/// What:
/// `search_row_height_px` gives one result row's height from its title and folder line counts at the current scale.
/// Why:
/// a row measures its own lines (`search.slint`),
/// so a two-line name or folder is taller and the scroll anchor must
/// use the same height the list draws for each row rather than one equal height for all.
pub fn search_row_height_px(
    title_lines: usize,
    parent_lines: usize,
) -> f32 {
    let factor: f32 = crate::ui_text_scale::factor();
    let table: [f32; 9] = music_player::text_scale::table_for_factor(factor);
    let body_large: f32 = music_player::text_scale::scaled_px(16.0, &table);
    let body_medium: f32 = music_player::text_scale::scaled_px(14.0, &table);
    let title_line: f32 = body_large * 3.0 / 2.0;
    let parent_line: f32 = body_medium * 10.0 / 7.0;
    return SEARCH_MIN_ROW_HEIGHT_PX
        .max(24.0 + title_lines as f32 * title_line + parent_lines as f32 * parent_line);
}

/// What:
///      `pub const SEARCH_VISIBLE_ROWS: usize = 12`.
///  How many result rows the anchor scan looks through.
/// Why:
///      the first visible row is tried first,
/// and a row further down is asked only when every row above it is gone from the new results.
/// Twelve rows of the least height fill the result pane of a window about 900 px tall.
pub const SEARCH_VISIBLE_ROWS: usize = 12;

/// What:
/// `result_key` names a result so that the same track or folder is recognized in a later list.
/// Why:
/// a track is identified by its position in the library,
/// a folder by its name.
pub fn result_key(result: &SearchResult) -> String {
    return match (result.kind, result.index_in_library) {
        (SearchResultKind::Track, Some(index)) => format!("t{index}"),
        _ => format!("f{}", result.name),
    };
}

/// What:
/// `anchored_offset` returns the scroll distance,
/// in pixels from the top,
/// that keeps the anchor row in place.
/// Why:
/// the anchor is the first old row at or after the first visible one that the new list still holds;
/// it keeps its distance from the top of the viewport.
/// When no visible row survives,
/// the old offset is kept,
/// limited to the new list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anchoredOffset(oldKeys: string[], oldHeights: number[], newKeys: string[], newHeights: number[], offset: number): number { ... }
/// ```
pub fn anchored_offset(
    old_keys: &[String],
    old_heights: &[f32],
    new_keys: &[String],
    new_heights: &[f32],
    offset_px: f32,
) -> f32 {
    let offset: f32 = offset_px.max(0.0);
    let old_tops: Vec<f32> = row_tops(old_keys.len(), old_heights);
    let new_tops: Vec<f32> = row_tops(new_keys.len(), new_heights);
    let limit: f32 = new_tops.last().copied().unwrap_or(0.0).max(0.0);
    if old_keys.is_empty() || new_keys.is_empty() {
        return offset.min(limit);
    }
    let mut first_visible: usize = 0;
    while first_visible + 1 < old_tops.len() && old_tops[first_visible + 1] <= offset {
        first_visible += 1;
    }
    let mut new_positions: HashMap<&str, usize> = HashMap::with_capacity(new_keys.len());
    for (position, key) in new_keys.iter().enumerate() {
        new_positions.insert(key.as_str(), position);
    }
    for (old_position, old_key) in old_keys
        .iter()
        .enumerate()
        .skip(first_visible)
        .take(SEARCH_VISIBLE_ROWS)
    {
        if let Some(new_position) = new_positions.get(old_key.as_str()) {
            let old_screen_top: f32 = old_tops[old_position] - offset;
            let anchored: f32 = new_tops[*new_position] - old_screen_top;
            return anchored.clamp(0.0, limit);
        }
    }
    return offset.min(limit);
}

/// Top of every row from that row's height,
/// with the end of the last row as the last entry.
fn row_tops(
    count: usize,
    heights: &[f32],
) -> Vec<f32> {
    let mut tops: Vec<f32> = Vec::with_capacity(count + 1);
    let mut top: f32 = 0.0;
    for at in 0..count {
        tops.push(top);
        top += heights.get(at).copied().unwrap_or(SEARCH_MIN_ROW_HEIGHT_PX);
    }
    tops.push(top);
    return tops;
}

/// Unit tests in `ui_search_anchor_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "ui_search_anchor_tests.rs"]
mod tests;
