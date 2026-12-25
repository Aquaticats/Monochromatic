//! Break a short headline into lines of about equal length (D150).
//! A greedy line breaker,
//! Slint's for one,
//! can leave one word alone under a full line.
//! The widths come from the caller,
//! so nothing here touches a font or a window.

/// Most letters a word may have and still count as too short to end a line with.
const SHORT_WORD_LETTERS: usize = 2;

/// What:
///      `pub trait LineMeasure` is anything that can measure a piece of text as one line;
///      `&mut self` lets it keep a shaping cache.
/// Why:
///      The break rule needs widths only,
///      so a player measures with its font and the tests count characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LineMeasure { widthWithTrailingSpaces(text: string): number }
/// ```
pub trait LineMeasure {
    /// Width of `text` drawn on one line,
    /// trailing spaces included,
    /// so a lone space has a width of its own.
    /// Same unit as the `room` given to the break.
    fn width_with_trailing_spaces(
        &mut self,
        text: &str,
    ) -> f32;
}

/// What:
///      `fn ends_short(word: &str) -> usize` answers 1 for a word of one or two letters,
///      else 0.
/// Why:
///      A line ending in "is" or "a" reads as cut off,
///      and the count is summed over the lines of a break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endsShort = (word: string): number => [1, 2].includes(letters(word).length) ? 1 : 0;
/// ```
fn ends_short(word: &str) -> usize {
    // Only letters count, so quotes and full stops do not lengthen a word.
    let mut letters = 0;
    for one in word.chars() {
        if one.is_alphabetic() {
            letters += 1;
        }
    }
    return usize::from(letters > 0 && letters <= SHORT_WORD_LETTERS);
}

/// What:
///      `fn greedy_lines` counts the lines that filling each line as far as it goes gives.
///      `&[f32]` borrows the word widths without copying them.
/// Why:
///      That is the fewest lines the words fit in,
///      and an even break must not use more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function greedyLines(widths: number[], space: number, room: number): number;
/// ```
fn greedy_lines(
    widths: &[f32],
    space: f32,
    room: f32,
) -> usize {
    let mut lines = 1;
    let mut used = -space;
    for &width in widths {
        if used + space + width > room {
            lines += 1;
            used = width;
        } else {
            used += space + width;
        }
    }
    return lines;
}

/// What:
///      `pub fn break_evenly_or_leave_unchanged` returns `paragraph`,
///      one written line without newlines,
///      with newlines between lines that are about equally long.
///      `&mut impl LineMeasure` borrows any measurer for the length of the call.
/// Why:
///      Among the breaks into the fewest lines that fit,
///      it takes the one with the fewest short words at a line's end,
///      then the one whose longest line is shortest.
///      A paragraph that fits one line,
///      or holds a word wider than the room,
///      comes back unchanged,
///      so the drawing side's own wrapping decides
///      (Slint then breaks inside the word).
///      Headlines are a sentence around one folder name,
///      so the work,
///      which grows with the square of the word count,
///      stays small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function breakEvenlyOrLeaveUnchanged(paragraph: string, room: number, measure: LineMeasure): string;
/// ```
pub fn break_evenly_or_leave_unchanged(
    paragraph: &str,
    room: f32,
    measure: &mut impl LineMeasure,
) -> String {
    // `.collect()` gathers the words into a list; `split(' ')` keeps runs of spaces as empty words, so none is lost.
    let words: Vec<&str> = paragraph.split(' ').collect();
    let mut widths: Vec<f32> = Vec::with_capacity(words.len());
    for word in &words {
        let width = measure.width_with_trailing_spaces(word);
        if width > room {
            return paragraph.to_owned();
        }
        widths.push(width);
    }
    let space = measure.width_with_trailing_spaces(" ");
    let lines = greedy_lines(&widths, space, room);
    if lines == 1 {
        return paragraph.to_owned();
    }
    let count = words.len();
    // `best[start]` is the best way to set the words from `start` on in the lines counted so far: short line ends, the
    // longest line, and the word the next line starts at. `None` means the words do not fit.
    let mut rows: Vec<Vec<Option<(usize, f32, usize)>>> = Vec::with_capacity(lines);
    for line in 0..lines {
        let mut best = vec![None; count];
        for (start, slot) in best.iter_mut().enumerate() {
            let mut width = -space;
            for end in start + 1..=count {
                width += space + widths[end - 1];
                if width > room {
                    break;
                }
                let candidate = if line == 0 {
                    // The last line takes all the words that are left.
                    if end != count {
                        continue;
                    }
                    Some((0, width, end))
                } else {
                    // `rows[line - 1]` holds the answers with one line fewer; a start with none has no candidate.
                    if let Some(&Some((short, longest, _))) = rows[line - 1].get(end) {
                        Some((short + ends_short(words[end - 1]), width.max(longest), end))
                    } else {
                        None
                    }
                };
                let Some(found) = candidate else {
                    continue;
                };
                let better = match *slot {
                    None => true,
                    Some((short, longest, _)) => {
                        found.0 < short || (found.0 == short && found.1 < longest)
                    }
                };
                if better {
                    *slot = Some(found);
                }
            }
        }
        rows.push(best);
    }
    let mut broken = String::with_capacity(paragraph.len());
    let mut start = 0;
    for line in (0..lines).rev() {
        let Some((_, _, end)) = rows[line][start] else {
            return paragraph.to_owned();
        };
        if start > 0 {
            broken.push('\n');
        }
        broken.push_str(&words[start..end].join(" "));
        start = end;
    }
    return broken;
}

/// Unit tests in `even_line_break_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "even_line_break_tests.rs"]
mod tests;
