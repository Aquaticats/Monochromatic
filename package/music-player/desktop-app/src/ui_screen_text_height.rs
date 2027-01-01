//! The pixel height of a drawn text's lines,
//! rounded the way Slint rounds a text's preferred height.
//!
//! What:
//! `text_height_px` gives the drawn height of `lines` lines of a text with line height `line`.
//! Why:
//! Slint rounds a text's preferred height up to a whole pixel,
//! so the row geometry does the same to agree with the drawn text box.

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
