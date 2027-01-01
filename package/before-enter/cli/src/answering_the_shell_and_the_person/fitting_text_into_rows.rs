//! What:
//! Fits texts into the rows of a terminal and says how many rows a text takes.
//! Why:
//! A terminal hides what goes over its edge or puts it into another row,
//! and the question has to know which.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function cutIntoRows(text: string, width: number): string[];
//! function rowsOfPieces(pieces: string[], gap: string, width: number): string[];
//! function rowsBehindCursor(typed: CursorInText, column: number | undefined, columns: number): number;
//! function visible(text: string): string;
//! ```

/// Import the width of characters.
/// What:
/// `unicode-width` is the library that terminal programs in Rust use for this.
/// It follows the tables of the Unicode standard:
/// a letter takes one column,
/// a Chinese character two,
/// and an accent that sits on the letter before it none.
/// `UnicodeWidthChar` adds that to single characters.
/// Why:
/// A text is cut where the next character would go over the edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthChar;

/// Import the width of texts.
/// What:
/// `UnicodeWidthStr` adds the same to whole texts.
/// Why:
/// How many words fit into a row depends on how wide they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthStr;

/// What:
/// The typed text and how many of its characters are in front of the cursor.
/// Why:
/// What is behind the cursor can take further rows on the screen,
/// and the question must not cover them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CursorInText {
    /// The typed text.
    pub text: String,
    /// The characters in front of the cursor.
    pub cursor: usize,
}

/// What:
/// A line at the prompt that the shell has taken off the screen.
/// Why:
/// Only the shell knows its prompt,
/// so the hook hands it over.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClearedLine {
    /// The last row of the prompt.
    /// What stands between the characters 1 and 2 takes no room,
    /// as bash marks colors in there.
    pub prompt: String,
    /// The typed text.
    pub text: String,
}

/// What:
/// Cuts a text into pieces of at most `width` columns.
/// An empty text gives one empty piece.
/// Why:
/// A command is cut wherever the row ends,
/// because a cut at a blank would hide how many blanks there are.
pub fn cut_into_rows(
    text: &str,
    width: usize,
) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut row: String = String::new();
    let mut used: usize = 0;
    for character in text.chars() {
        // An accent of its own has no width and stays with its letter.
        let columns: usize = character.width().unwrap_or(0);
        if used + columns > width && used > 0 {
            // What:
            // `std::mem::take` hands out the text and leaves an empty one in its place.
            // Why:
            // The next row starts from nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rows.push(row); row = '';
            // ```
            rows.push(std::mem::take(&mut row));
            used = 0;
        }
        row.push(character);
        used += columns;
    }
    rows.push(row);
    return rows;
}

/// What:
/// Puts pieces into rows of at most `width` columns,
/// with `gap` between two pieces in the same row.
/// Why:
/// A sentence is easier to read when its words stay whole.
pub fn rows_of_pieces(
    pieces: &[String],
    gap: &str,
    width: usize,
) -> Vec<String> {
    let at_least_one: usize = width.max(1);
    let mut rows: Vec<String> = Vec::new();
    for piece in pieces {
        if let Some(last) = rows.last_mut()
            && last.width() + gap.width() + piece.width() <= at_least_one
        {
            last.push_str(gap);
            last.push_str(piece);
            continue;
        }
        // A path can be longer than a row and is cut then.
        rows.extend(cut_into_rows(piece, at_least_one));
    }
    return rows;
}

/// What:
/// How many rows of the typed text are below the cursor.
/// `column` is where the cursor stands,
/// counted from 0,
/// or `None` when the terminal did not say.
/// Why:
/// fish draws the text itself and puts blanks under its prompt in front of every further line.
/// How wide these are follows from where the cursor stands.
pub fn rows_behind_cursor(
    typed: &CursorInText,
    column: Option<usize>,
    columns: usize,
) -> usize {
    let before: String = typed.text.chars().take(typed.cursor).collect();
    let behind: String = typed.text.chars().skip(typed.cursor).collect();
    let lines: Vec<&str> = behind.split('\n').collect();
    let Some(place) = column.filter(|_| return columns > 0) else {
        return lines.len() - 1;
    };
    let start_of_line: &str = before.rsplit('\n').next().unwrap_or("");
    // What:
    // `%` gives what is left after dividing.
    // Adding a multiple of `columns` first keeps the difference above 0.
    // Why:
    // The text in front of the cursor can have taken several rows already,
    // and only the rest says how far the prompt reaches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indent = (((column - width(startOfLine)) % columns) + columns) % columns;
    // ```
    let indent: usize = (place + columns - start_of_line.width() % columns) % columns;
    let mut rows: usize = (place + lines[0].width()) / columns;
    for line in &lines[1..] {
        rows += 1 + (indent + line.width()) / columns;
    }
    return rows;
}

/// What:
/// Replaces characters that a terminal would obey,
/// hide or draw like another one by a name for them,
/// such as `^[` for Escape.
/// Why:
/// A pasted line can hold codes that move the cursor or turn the direction of writing around,
/// and a blank that is none makes the shell look for another command.
/// The person would agree to something else than what they see.
pub fn visible(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    for character in text.chars() {
        let code: u32 = character as u32;
        match character {
            // What:
            // `'\u{0}'..='\u{1f}'` is every character from the first to the last one.
            // `char::from_u32` gives the character with a number.
            // Why:
            // The name of such a key is the letter 64 places further on:
            // Escape is 27,
            // and `[` is 91.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (code < 32) out += `^${String.fromCharCode(code + 64)}`;
            // ```
            '\u{0}'..='\u{1f}' => {
                out.push('^');
                out.extend(char::from_u32(code + 64));
            }
            '\u{7f}' => out.push_str("^?"),
            '\u{80}'..='\u{a0}'
            | '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{1680}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{2000}'..='\u{200f}'
            | '\u{2028}'..='\u{202f}'
            | '\u{205f}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3000}'
            | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fffc}'
            | '\u{e0000}'..='\u{e007f}'
            | '\u{e0100}'..='\u{e01ef}' => out.push_str(&format!("<U+{code:04X}>")),
            _ => out.push(character),
        }
    }
    return out;
}

/// What:
/// The text that draws a cleared line again,
/// and how many rows it takes on a screen this wide.
/// Why:
/// The cursor has to come back to the first of them afterwards.
pub fn rows_of_cleared_line(
    line: &ClearedLine,
    columns: usize,
) -> (String, usize) {
    let mut drawn: String = String::new();
    let mut width: usize = 0;
    let mut takes_room: bool = true;
    for character in line.prompt.chars() {
        match character {
            '\u{1}' => takes_room = false,
            '\u{2}' => takes_room = true,
            _ => {
                drawn.push(character);
                if takes_room {
                    width += character.width().unwrap_or(0);
                }
            }
        }
    }
    let lines: Vec<String> = line.text.split('\n').map(visible).collect();
    let rows: usize = lines
        .iter()
        .enumerate()
        .map(|(place, text)| {
            // Spaces stand in for the prompt, which is in front of the first line only.
            let front: String = " ".repeat(if place == 0 { width } else { 0 });
            return cut_into_rows(&format!("{front}{text}"), columns).len();
        })
        .sum();
    drawn.push_str(&lines.join("\r\n"));
    return (drawn, rows);
}
