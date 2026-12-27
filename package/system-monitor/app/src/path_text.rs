//! What:
//!     Writes the outline of a line or of a filled band as text,
//!     in the language of the `d` attribute of an SVG `<path>`.
//! Why:
//!     Slint's `Path` takes an outline that changes only as such text.
//!     Every graph on the screen is written anew each second,
//!     so numbers are written by hand here with one digit after the point:
//!     a tenth of a dot is finer than the screen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const lineText = (points: Place[]): string => `M0 3.5L2 7.1...`;
//! export const bandText = ({ upper, lower }: { upper: Place[]; lower: Place[] }): string => ...;
//! ```

/// What:
///     A place in the graph in dots from its top left corner.
///     `down` is `NaN` where the line has a gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = { across: number; down: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Dots from the left.
    pub across: f32,
    /// Dots from the top.
    pub down: f32,
}

/// About how many letters one point takes,
/// like `L123.4 56.7`.
const LETTERS_OF_A_POINT: usize = 12;

/// How many tenths a whole has.
const TENTHS: i64 = 10;

/// What:
///     Writes a number with one digit after the point.
///     `&mut String` is text this function may add to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text += value.toFixed(1);
/// ```
fn write_number(
    text: &mut String,
    value: f32,
) {
    let tenths: i64 = (value * TENTHS as f32).round() as i64;
    if tenths < 0 {
        text.push('-');
    }
    let size: u64 = tenths.unsigned_abs();
    // Twenty digits hold the largest `u64`; they are written from the last to the first.
    let mut digits: [u8; 20] = [0; 20];
    let mut start: usize = digits.len();
    let mut rest: u64 = size / TENTHS as u64;
    loop {
        start -= 1;
        // `b'0'` is the letter 0 as a number; the digits follow it.
        digits[start] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    for digit in &digits[start..] {
        // `char::from` turns such a number back into a letter.
        text.push(char::from(*digit));
    }
    let tenth: u8 = (size % TENTHS as u64) as u8;
    if tenth > 0 {
        text.push('.');
        text.push(char::from(b'0' + tenth));
    }
}

/// One step of the outline:
/// its letter and where it goes.
pub fn write_step(
    text: &mut String,
    letter: char,
    place: Place,
) {
    text.push(letter);
    write_number(text, place.across);
    text.push(' ');
    write_number(text, place.down);
}

/// Whether two places are written the same.
fn is_same_place(
    one: Place,
    other: Place,
) -> bool {
    return in_tenths(one.across) == in_tenths(other.across)
        && in_tenths(one.down) == in_tenths(other.down);
}

/// A number of dots as it is written,
/// in whole tenths.
fn in_tenths(value: f32) -> f32 {
    return (value * TENTHS as f32).round();
}

/// What:
///     The outline of a line.
///     `M` puts the pen down at a place and `L` draws to the next one.
///     After a gap the pen is put down again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineText = (points: Place[]): string => ...;
/// ```
pub fn line_text(points: &[Place]) -> String {
    let mut text: String = String::with_capacity(points.len() * LETTERS_OF_A_POINT);
    let mut pen_is_down: bool = false;
    for point in points {
        if point.down.is_nan() {
            pen_is_down = false;
            continue;
        }
        write_step(&mut text, if pen_is_down { 'L' } else { 'M' }, *point);
        pen_is_down = true;
    }
    return text;
}

/// What:
///     The outline of the band between two lines with the same moments.
///     It runs along the upper one,
///     back along the lower one,
///     and `Z` closes it.
///     Each stretch without a gap is a band of its own.
/// Why:
///     The outline never returns to its first point before `Z`:
///     Slint's renderer draws such an outline wrongly
///     (`doc/troubleshooting/slint-femtovg-path-closing-line-before-z.md`).
///     A band that starts with no height would do so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bandText = ({ upper, lower }: { upper: Place[]; lower: Place[] }): string => ...;
/// ```
pub fn band_text(
    upper: &[Place],
    lower: &[Place],
) -> String {
    let mut text: String = String::with_capacity(2 * upper.len() * LETTERS_OF_A_POINT);
    let mut start: usize = 0;
    while start < upper.len() {
        if upper[start].down.is_nan() {
            start += 1;
            continue;
        }
        let mut end: usize = start;
        while end < upper.len() && !upper[end].down.is_nan() {
            end += 1;
        }
        for (step, place) in upper[start..end].iter().enumerate() {
            write_step(&mut text, if step == 0 { 'M' } else { 'L' }, *place);
        }
        // `rev` walks backwards.
        for (step, place) in lower[start..end].iter().enumerate().rev() {
            if step == 0 && is_same_place(*place, upper[start]) {
                break;
            }
            write_step(&mut text, 'L', *place);
        }
        text.push('Z');
        start = end;
    }
    return text;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "path_text_tests.rs"]
mod tests;
