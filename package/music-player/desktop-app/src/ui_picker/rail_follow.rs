//! Where the letter rail scrolls so the letters whose folders stand in view are whole on it (D206).
//!
//! What:
//! `rail_offset_showing_letters` decides the rail's new offset from the first and last letter in view,
//! the drawn places of the rail's letters,
//! and the rail's own offset and height.
//! Why:
//! the names list and the rail are separate scroll areas,
//! so the same pure rule lives beside Android's `core/RailLetterPlace.kt` with the same table of cases.

/// What:
/// `RailLetterPlace { top_px, bottom_px }` is a record of the two edges of one letter's rail cell in the rail's content.
/// Why:
/// section hairlines and the tabletop strip change the distance between cells,
/// so each cell carries its own drawn top and bottom instead of an index being multiplied by a cell height.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailLetterPlace = { topPx: number; bottomPx: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RailLetterPlace {
    /// Top edge of the cell in the rail content,
    /// hairlines and tabletop strip included.
    pub(crate) top_px: i32,
    /// Bottom edge of the cell in the rail content.
    pub(crate) bottom_px: i32,
}

/// Returns the rail offset that shows the letters from `first_in_view` to `last_in_view` by the shortest move.
///
/// What:
/// an offset already showing every letter in the range whole changes nothing;
/// otherwise the result is the closest offset that shows them whole.
/// Why:
/// when the range is taller than the rail itself the upper letters win:
/// the first letter in view comes to the top as far as the rail's end allows.
/// `first_in_view > last_in_view` or an index outside `places` means no letter is in view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function railOffsetShowingLetters(
///   firstInView: number,
///   lastInView: number,
///   places: RailLetterPlace[],
///   railOffsetPx: number,
///   railHeightPx: number,
/// ): number
/// ```
pub(crate) fn rail_offset_showing_letters(
    first_in_view: i32,
    last_in_view: i32,
    places: &[RailLetterPlace],
    rail_offset_px: i32,
    rail_height_px: i32,
) -> i32 {
    // What:
    // `rail_height_px <= 0 || places.is_empty() || ...` refuses every input that names no usable letter range.
    // Why:
    // a rail with no height, no cells, a negative or past-the-end index, or reversed ends keeps its current offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (railHeightPx <= 0 || places.length === 0 || firstInView < 0 || lastInView < 0
    //   || firstInView >= places.length || lastInView >= places.length || firstInView > lastInView) return railOffsetPx;
    // ```
    if rail_height_px <= 0
        || places.is_empty()
        || first_in_view < 0
        || last_in_view < 0
        || first_in_view >= i32::try_from(places.len()).unwrap_or(i32::MAX)
        || last_in_view >= i32::try_from(places.len()).unwrap_or(i32::MAX)
        || first_in_view > last_in_view
    {
        return rail_offset_px;
    }
    // What:
    // `content_height_px` is the greatest bottom edge among all the rail letters.
    // Why:
    // the rail cannot scroll past the end of its last cell, which is its content height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contentHeightPx = Math.max(...places.map((place) => place.bottomPx));
    // ```
    let mut content_height_px: i32 = 0;
    for place in places {
        content_height_px = content_height_px.max(place.bottom_px);
    }
    // What:
    // `max_offset_px` is the greatest offset the rail can scroll to, or zero when all its cells fit.
    // Why:
    // offsets are clamped to the rail's own range before the rule picks the closest one.
    let max_offset_px: i32 = (content_height_px - rail_height_px).max(0);
    // What:
    // `first` and `last` are the indices after the guards proved them inside `places`.
    // Why:
    // indexing needs a `usize`, and the guards above already refused every value outside the list.
    let first: usize = usize::try_from(first_in_view).unwrap_or(0);
    let last: usize = usize::try_from(last_in_view).unwrap_or(0);
    // What:
    // `top_of_first_px` and `bottom_of_last_px` are the drawn edges the rail must show whole.
    // Why:
    // the first letter's top bounds the offset from above and the last letter's bottom bounds it from below.
    let top_of_first_px: i32 = places[first].top_px;
    let bottom_of_last_px: i32 = places[last].bottom_px;
    // What:
    // `low` is the smallest allowed offset that shows the last letter whole.
    // Why:
    // every offset at or above it keeps the last letter's bottom inside the viewport.
    let low: i32 = (bottom_of_last_px - rail_height_px).max(0);
    // What:
    // `high` is the largest allowed offset that shows the first letter whole.
    // Why:
    // every offset at or below it keeps the first letter's top inside the viewport.
    let high: i32 = max_offset_px.min(top_of_first_px);
    if low <= high {
        // What:
        // `rail_offset_px.clamp(low, high)` is TS's `Math.min(high, Math.max(low, value))`.
        // Why:
        // keeping an offset already inside the allowed range is the shortest move of all: none.
        return rail_offset_px.clamp(low, high);
    }
    // What:
    // `max_offset_px.min(top_of_first_px.max(0))` puts the first visible letter at the top, or as near the top as the rail's end lets it go.
    // Why:
    // when even the shortest range cannot fit, the upper letters are the ones kept whole.
    return max_offset_px.min(top_of_first_px.max(0));
}

/// What:
/// `#[cfg(test)] #[path = "rail_follow_tests.rs"] mod tests;` declares the test-only sibling module.
/// Why:
/// the shared table of cases sits beside the rule without enlarging the production file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // railFollow.unit.test.ts
/// ```
#[cfg(test)]
#[path = "rail_follow_tests.rs"]
mod tests;
