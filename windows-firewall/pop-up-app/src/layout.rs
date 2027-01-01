//! What:
//!     The window's logical geometry and the arithmetic that places its two
//!     choice list windows near their choice buttons.
//! Why:
//!     The Slint markup and the Win32 placement code must agree on the button
//!     positions at every Windows scaling level,
//!     and the placement arithmetic itself is testable without a Windows machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const WINDOW_WIDTH = 440;
//! function clampListPosition(...): { x: number; y: number };
//! ```

/// Import the two action button names.
/// What:
///     `crate::click_guard::ActionButton` names Allow and Block,
///     the two buttons whose painted rectangles the pointer hit test divides.
/// Why:
///     `action_button_hit_test` returns which action button contains a physical point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActionButton } from './click_guard';
/// ```
use crate::click_guard::ActionButton;

/// What:
///     `const WINDOW_WIDTH: i32` is the pop-up's logical width in device-independent pixels,
///     matching `width: 440px` in `ui/pop-up.slint`.
/// Why:
///     The bottom-right placement multiplies or reads real window sizes,
///     and the list anchor arithmetic scales these logical coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_WIDTH = 440;
/// ```
pub const WINDOW_WIDTH: i32 = 440;

/// What:
///     `const WINDOW_HEIGHT: i32` is the pop-up's logical height,
///     matching `height: 288px` in `ui/pop-up.slint`.
/// Why:
///     The fixed height keeps every hostile name and path from changing the layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_HEIGHT = 288;
/// ```
pub const WINDOW_HEIGHT: i32 = 288;

/// What:
///     `const SCREEN_MARGIN: i32` is the gap in logical pixels between the pop-up
///     and the work area's bottom and right edges.
/// Why:
///     The window sits in the bottom-right corner above the taskbar without touching the screen edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCREEN_MARGIN = 12;
/// ```
pub const SCREEN_MARGIN: i32 = 12;

/// What:
///     `const LIST_GAP: i32` is the logical gap between a choice button and its open list window.
/// Why:
///     A small gap makes the list read as attached to its button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_GAP = 4;
/// ```
pub const LIST_GAP: i32 = 4;

/// What:
///     `const CHOICE_ROW_Y: i32` is the logical top of the two choice buttons,
///     matching their `y: 166px` in `ui/pop-up.slint`.
/// Why:
///     The list anchor is computed from this point at the active scale factor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHOICE_ROW_Y = 166;
/// ```
pub const CHOICE_ROW_Y: i32 = 166;

/// What:
///     `const SCOPE_CHOICE_X: i32` is the logical left edge of the scope choice button,
///     matching `x: 16px` in `ui/pop-up.slint`.
/// Why:
///     The scope list aligns its left edge with this button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_CHOICE_X = 16;
/// ```
pub const SCOPE_CHOICE_X: i32 = 16;

/// What:
///     `const SCOPE_CHOICE_WIDTH: i32` is the logical width of the scope choice button,
///     matching `width: 206px` in `ui/pop-up.slint`.
/// Why:
///     The scope list window uses the same width so its rows fit the button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_CHOICE_WIDTH = 206;
/// ```
pub const SCOPE_CHOICE_WIDTH: i32 = 206;

/// What:
///     `const TIME_CHOICE_X: i32` is the logical left edge of the time choice button,
///     matching `x: 230px` in `ui/pop-up.slint`.
/// Why:
///     The time list aligns its left edge with this button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIME_CHOICE_X = 230;
/// ```
pub const TIME_CHOICE_X: i32 = 230;

/// What:
///     `const TIME_CHOICE_WIDTH: i32` is the logical width of the time choice button,
///     matching `width: 194px` in `ui/pop-up.slint`.
/// Why:
///     The time list window uses the same width so its rows fit the button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIME_CHOICE_WIDTH = 194;
/// ```
pub const TIME_CHOICE_WIDTH: i32 = 194;

/// What:
///     `const CHOICE_HEIGHT: i32` is the logical height shared by the choice and action buttons,
///     matching `48px` in `ui/pop-up.slint`.
/// Why:
///     The design review's touch-target floor is 48 logical pixels,
///     and the button rectangles are placed with this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHOICE_HEIGHT = 48;
/// ```
pub const CHOICE_HEIGHT: i32 = 48;

/// What:
///     `const ALLOW_BUTTON_X: i32` is the logical left edge of the Allow button,
///     matching `x: 16px` in `ui/pop-up.slint`.
/// Why:
///     The pointer hit test maps a physical point onto the same button geometry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALLOW_BUTTON_X = 16;
/// ```
pub const ALLOW_BUTTON_X: i32 = 16;

/// What:
///     `const ALLOW_BUTTON_WIDTH: i32` is the logical width of the Allow button,
///     matching `width: 130px` in `ui/pop-up.slint`.
/// Why:
///     The hit test ends the Allow span before the gap to Block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALLOW_BUTTON_WIDTH = 130;
/// ```
pub const ALLOW_BUTTON_WIDTH: i32 = 130;

/// What:
///     `const BLOCK_BUTTON_X: i32` is the logical left edge of the Block button,
///     matching `x: 154px` in `ui/pop-up.slint`.
/// Why:
///     The hit test starts the Block span at its painted edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK_BUTTON_X = 154;
/// ```
pub const BLOCK_BUTTON_X: i32 = 154;

/// What:
///     `const BLOCK_BUTTON_WIDTH: i32` is the logical width of the Block button,
///     matching `width: 162px` in `ui/pop-up.slint`.
/// Why:
///     The hit test ends the Block span at its painted right edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK_BUTTON_WIDTH = 162;
/// ```
pub const BLOCK_BUTTON_WIDTH: i32 = 162;

/// What:
///     `const ACTION_ROW_Y: i32` is the logical top of the two action buttons,
///     matching `y: 224px` in `ui/pop-up.slint`.
/// Why:
///     The hit test needs the same vertical span the markup paints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACTION_ROW_Y = 224;
/// ```
pub const ACTION_ROW_Y: i32 = 224;

/// What:
///     `const LIST_ROW_HEIGHT: i32` is the logical height of one row in either choice list,
///     matching `48px` rows in `ui/pop-up.slint`.
/// Why:
///     The list window's height and the clamped scroll area depend on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_ROW_HEIGHT = 48;
/// ```
pub const LIST_ROW_HEIGHT: i32 = 48;

/// What:
///     `const LIST_BORDER: i32` is the combined logical thickness of the list window's one-pixel border on both sides.
/// Why:
///     The natural list height includes its two border pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_BORDER = 2;
/// ```
pub const LIST_BORDER: i32 = 2;

/// What:
///     `fn list_height_logical(item_count: usize, max_height: i32) -> i32` gives the
///     logical height of a choice list window:
///     all rows,
///     capped to the room on screen when the screen is short.
/// Why:
///     At 200 percent scaling eight rows are taller than the screen's work area,
///     so the list window must stop growing and let its Flickable scroll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listHeightLogical(itemCount: number, maxHeight: number): number
/// ```
pub fn list_height_logical(
    item_count: usize,
    max_height: i32,
) -> i32 {
    // What: Compute the natural height of all rows plus the border.
    // Why: At ordinary scaling every row of both lists must be visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const natural = itemCount * 48 + 2;
    // ```
    let natural = i32::try_from(item_count).unwrap_or(i32::MAX) * LIST_ROW_HEIGHT + LIST_BORDER;
    // What: Use the natural height when it fits within the allowed maximum.
    // Why: The cap only exists for short work areas at high scaling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (natural <= maxHeight) return natural;
    // ```
    if natural <= max_height {
        // What: Return the full list height.
        // Why: All rows stay visible without scrolling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return natural;
        // ```
        return natural;
    }
    // What: Keep at least one row plus the border when capping.
    // Why: A zero-height list would be unusable if a tiny work area were reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const minimum = LIST_ROW_HEIGHT + LIST_BORDER;
    // ```
    let minimum = LIST_ROW_HEIGHT + LIST_BORDER;
    // What: Return the capped height, never below one row.
    // Why: The Flickable then scrolls the remaining rows on the short screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(minimum, maxHeight);
    // ```
    if max_height < minimum {
        // What: Return the one-row floor for a screen too short even for one row.
        // Why: The window must still be usable and visible.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return minimum;
        // ```
        return minimum;
    }
    // What: Return the allowed maximum height.
    // Why: This is the tallest the work area can show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return maxHeight;
    // ```
    return max_height;
}

/// What:
///     `struct PixelRect` is a Win32-style rectangle in physical screen pixels.
/// Why:
///     The placement code reads work areas and window rectangles as left/top/
///     right/bottom integers without depending on Windows types for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PixelRect = { left: number; top: number; right: number; bottom: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRect {
    /// What:
    ///     `left: i32` is the leftmost enclosed physical pixel column.
    /// Why:
    ///     Placement compares a window's left edge against it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // left: number
    /// ```
    pub left: i32,
    /// The topmost enclosed physical pixel row.
    pub top: i32,
    /// The first physical pixel column past the rectangle's right edge.
    pub right: i32,
    /// The first physical pixel row past the rectangle's bottom edge.
    pub bottom: i32,
}

/// What:
///     `impl PixelRect` gives tests and placement helpers width and height reads.
/// Why:
///     Computing a window size should not be repeated at each call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace PixelRect { function width(r): number; function height(r): number; }
/// ```
impl PixelRect {
    /// What:
    ///     `fn width(&self) -> i32` returns right minus left.
    /// Why:
    ///     Placement needs the physical window width to put the right edge on the work area's right margin.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function width(): number
    /// ```
    pub fn width(&self) -> i32 {
        // What: Subtract the left edge from the right edge.
        // Why: Inclusive/exclusive rectangle convention makes this the width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.right - this.left;
        // ```
        return self.right - self.left;
    }

    /// What:
    ///     `fn height(&self) -> i32` returns bottom minus top.
    /// Why:
    ///     Placement needs the physical window height to put the bottom edge on
    ///     the work area's bottom margin above the taskbar.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function height(): number
    /// ```
    pub fn height(&self) -> i32 {
        // What: Subtract the top edge from the bottom edge.
        // Why: The rectangle stores physical edges, so the difference is height.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.bottom - this.top;
        // ```
        return self.bottom - self.top;
    }
}

/// What:
///     `fn action_button_at(x, y, main_rect) -> Option<ActionButton>` names the action button under a physical screen point.
/// Why:
///     Pointer reconciliation must know whether the pointer is really on Allow,
///     Block or neither at every scaling level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function actionButtonAt(x: number, y: number, mainRect: PixelRect): ActionButton | undefined
/// ```
pub fn action_button_at(
    x: i32,
    y: i32,
    main_rect: PixelRect,
) -> Option<ActionButton> {
    // What: Guard against a zero-sized window rectangle.
    // Why: Dividing by zero would make every point look like a button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mainRect.width() <= 0 || mainRect.height() <= 0) return undefined;
    // ```
    if main_rect.width() <= 0 || main_rect.height() <= 0 {
        // What: Return no button for an unusable window rectangle.
        // Why: There is no painted button to point at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Compute the horizontal scale from the placed window width.
    // Why: Physical pixels must become the logical coordinates the markup uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scaleX = mainRect.width() / WINDOW_WIDTH;
    // ```
    let scale_x = main_rect.width() as f32 / WINDOW_WIDTH as f32;
    // What: Compute the vertical scale from the placed window height.
    // Why: Rounding at high scaling can make the two scales differ by a tiny amount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scaleY = mainRect.height() / WINDOW_HEIGHT;
    // ```
    let scale_y = main_rect.height() as f32 / WINDOW_HEIGHT as f32;
    // What: Convert the physical point into logical window coordinates.
    // Why: The button spans below are logical pixels shared with the markup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logicalX = (x - mainRect.left) / scaleX;
    // const logicalY = (y - mainRect.top) / scaleY;
    // ```
    let logical_x = (x - main_rect.left) as f32 / scale_x;
    let logical_y = (y - main_rect.top) as f32 / scale_y;
    // What: Check whether the point lies in the action row.
    // Why: Points above or below the buttons map to neither action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (logicalY < ACTION_ROW_Y || logicalY >= ACTION_ROW_Y + CHOICE_HEIGHT) return undefined;
    // ```
    if logical_y < ACTION_ROW_Y as f32 || logical_y >= (ACTION_ROW_Y + CHOICE_HEIGHT) as f32 {
        // What: Return no button outside the action row.
        // Why: Only the painted action button rectangles count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Check whether the point lies inside Allow's span.
    // Why: Allow occupies the left action slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (logicalX >= ALLOW_BUTTON_X && logicalX < ALLOW_BUTTON_X + ALLOW_BUTTON_WIDTH) return 'allow';
    // ```
    if logical_x >= ALLOW_BUTTON_X as f32
        && logical_x < (ALLOW_BUTTON_X + ALLOW_BUTTON_WIDTH) as f32
    {
        // What: Report Allow under the point.
        // Why: Reconciliation stores or clears Allow's pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'allow';
        // ```
        return Some(ActionButton::Allow);
    }
    // What: Check whether the point lies inside Block's span.
    // Why: Block occupies the right action slot after the gap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (logicalX >= BLOCK_BUTTON_X && logicalX < BLOCK_BUTTON_X + BLOCK_BUTTON_WIDTH) return 'block';
    // ```
    if logical_x >= BLOCK_BUTTON_X as f32
        && logical_x < (BLOCK_BUTTON_X + BLOCK_BUTTON_WIDTH) as f32
    {
        // What: Report Block under the point.
        // Why: Reconciliation stores or clears Block's pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'block';
        // ```
        return Some(ActionButton::Block);
    }
    // What: Report no button for a point in the gap or margins.
    // Why: Only the two painted action spans hold a rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `struct ListAnchor` holds the physical edges of the button a list belongs to,
///     so placement can put the list above or below it.
/// Why:
///     The function stays a plain data calculation that Linux tests can call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListAnchor = { left: number; top: number; bottom: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListAnchor {
    /// What:
    ///     `left: i32` is the button's left physical pixel edge.
    /// Why:
    ///     The list window aligns to it and is clamped to the screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // left: number
    /// ```
    pub left: i32,
    /// The button's top physical pixel edge,
    /// above which the list prefers to open.
    pub top: i32,
    /// The button's bottom physical pixel edge,
    /// below which the list falls back.
    pub bottom: i32,
}

/// What:
///     `fn list_position` chooses the top-left physical position of a list window
///     relative to its button and the screen work area.
/// Why:
///     The pop-up lives in the bottom-right corner,
///     so the time list opens upward
///     where possible,
///     falls back below,
///     and clamps against every screen edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listPosition(anchor: ListAnchor, width: number, height: number, work: PixelRect, gap: number, margin: number): { x: number; y: number };
/// ```
pub fn list_position(
    anchor: ListAnchor,
    list_width: i32,
    list_height: i32,
    work: PixelRect,
    gap: i32,
    margin: i32,
) -> (i32, i32) {
    // What: Start with the list's left edge aligned to its button.
    // Why: The list reads as belonging to that button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = anchor.left;
    // ```
    let mut x = anchor.left;
    // What: Pull the list left when it would cross the right margin.
    // Why: The time choice sits near the screen's right edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (x + listWidth > work.right - margin) x = work.right - margin - listWidth;
    // ```
    if x + list_width > work.right - margin {
        // What: Move the list left so its right edge keeps the margin.
        // Why: The list must stay completely on screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = work.right - margin - listWidth;
        // ```
        x = work.right - margin - list_width;
    }
    // What: Keep the list's left edge inside the left margin.
    // Why: A narrow screen or a wide list must not push content off the left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (x < work.left + margin) x = work.left + margin;
    // ```
    if x < work.left + margin {
        // What: Clamp to the left margin.
        // Why: The list's labels stay readable from the start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = work.left + margin;
        // ```
        x = work.left + margin;
    }
    // What: Compute the preferred position above the button.
    // Why: A list in the bottom-right corner has more room above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aboveY = anchor.top - gap - listHeight;
    // ```
    let above_y = anchor.top - gap - list_height;
    // What: Use the above position when it stays below the top margin.
    // Why: Opening upward keeps the list clear of the taskbar and buttons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (aboveY >= work.top + margin) return { x, y: aboveY };
    // ```
    if above_y >= work.top + margin {
        // What: Return the position above the button.
        // Why: This is the normal placement on ordinary screens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { x, y: aboveY };
        // ```
        return (x, above_y);
    }
    // What: Compute the fallback position below the button.
    // Why: When the list is too tall to open upward, below is the next choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const belowY = anchor.bottom + gap;
    // ```
    let below_y = anchor.bottom + gap;
    // What: Use the below position when the whole list fits above the bottom margin.
    // Why: The list must not run off the bottom of the work area.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (belowY + listHeight <= work.bottom - margin) return { x, y: belowY };
    // ```
    if below_y + list_height <= work.bottom - margin {
        // What: Return the position below the button.
        // Why: It is fully visible on screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { x, y: belowY };
        // ```
        return (x, below_y);
    }
    // What: Otherwise clamp the list bottom to the work area's bottom margin.
    // Why: A tall list at high scaling overlaps its button but stays reachable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clamped = work.bottom - margin - listHeight;
    // const y = Math.max(work.top + margin, clamped);
    // ```
    let clamped = work.bottom - margin - list_height;
    // What: Keep the clamped top below the work area's top margin.
    // Why: The first row must not sit off screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const topLimit = work.top + margin;
    // ```
    let top_limit = work.top + margin;
    // What: Pick the greater of the clamped top and the top margin.
    // Why: The list then fits as much as the screen allows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const y = clamped < topLimit ? topLimit : clamped;
    // ```
    let y = if clamped < top_limit {
        top_limit
    } else {
        clamped
    };
    // What: Return the clamped position.
    // Why: The list is still fully within the work area if height was capped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { x, y };
    // ```
    return (x, y);
}

/// What:
///     `mod tests;` pulls in the sidecar test file `layout_tests.rs`,
///     which covers list height,
///     placement,
///     clamping and the action-button hit test.
/// Why:
///     The placement arithmetic must be pinned on Linux at every scale factor without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './layout.test';
/// ```
#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
